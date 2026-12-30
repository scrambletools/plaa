//! plaa on the AVB network: started on the interface Settings name, its
//! controller's view of the talkers and listeners kept for the windows to
//! show, what the media window plays handed to plaa's own talker, and
//! the talkers' video watched in windows of their own.

use std::sync::Arc;

use avb_media::{EntityId, Network, Snapshot};
use iced::{Task, window};
use scramble_media::Source;

use super::{Content, Message, Plaa};
use crate::External;
use crate::playlist::Playlist;
use crate::window::{Menu, Sheet};

/// An entity's stream: the entity, and its output's or input's index.
type End = (EntityId, u16);

#[cfg(target_os = "linux")]
const HELPER_FOLDERS: [&str; 2] = ["/usr/lib/avb-endpointd", "/usr/libexec/avb-endpointd"];

/// Whether avb-endpointd is installed, or its helper lies beside a development build.
#[cfg(target_os = "linux")]
fn helper_installed() -> bool {
    let program = std::env::current_exe().unwrap_or_default();
    let beside = program.ancestors().skip(1).take(2);
    has_helper(beside.chain(HELPER_FOLDERS.map(std::path::Path::new)))
}

#[cfg(target_os = "linux")]
fn has_helper<'a>(folders: impl IntoIterator<Item = &'a std::path::Path>) -> bool {
    folders
        .into_iter()
        .any(|folder| folder.join(avb_media::HELPER).is_file())
}

/// The middle of plaa's controller's ID, after the interface address's
/// first half; triib's controller has 0xfd there.
const CONTROLLER_INSTANCE: u8 = 0xfc;

impl Plaa {
    /// Starts plaa on the interface Settings name, or stops it where they
    /// name none, as at start and whenever they change.
    pub(crate) fn apply_avb(&mut self) {
        // The old one says goodbye before the new one says hello.
        self.stop_feeding();
        self.avb = None;
        self.avb_error = None;
        self.avb_snapshot = Arc::new(Snapshot::default());
        self.avb_watched = (false, Vec::new());
        // Windows has no AVB yet, nor the App Store's plaa, whatever the
        // settings file says.
        if cfg!(target_os = "windows") || plaa_store::paths::APP_STORE {
            return;
        }
        #[cfg(target_os = "linux")]
        {
            self.avb_missing = !helper_installed();
            if self.avb_missing {
                return;
            }
        }
        // On Linux, this computer's entity runs in avb-endpointd, which
        // sending starts and enables on the interface; it stays on when
        // sending goes off, as other apps may use it too.
        #[cfg(target_os = "linux")]
        if let Some(interface) = &self.settings.avb_interface
            && self.settings.avb_talker
        {
            avb_media::enable_daemon(interface);
        }
        self.offer_daemon(false);
        let Some(interface) = self.settings.avb_interface.clone() else {
            return;
        };
        let config = avb_media::Config {
            interface: interface.clone(),
            controller_instance: CONTROLLER_INSTANCE,
            talker: self.settings.avb_talker,
            video_input: self.settings.avb_video_input,
            video_output: false,
            call_name: None,
            holds_wake_name: crate::holds_bus_name(),
        };
        match Network::start(config, || crate::post(External::Avb)) {
            Ok(network) => self.avb = Some(network),
            Err(error) => {
                self.avb_error = Some(crate::fl!(
                    "avb-could-not-start",
                    interface = interface,
                    error = error.to_string()
                ));
            }
        }
        self.feed_avb();
    }

    /// Turns AVB on or off as avb-endpointd is installed or removed while plaa runs.
    #[cfg(target_os = "linux")]
    pub(crate) fn look_for_avb(&mut self) {
        if self.avb_missing == helper_installed() {
            self.apply_avb();
        }
    }

    /// Asks avb-endpointd, which runs this computer's entity, for what
    /// Settings turn on, on Linux: a video input, opening plaa when a
    /// controller connects a stream to the entity while plaa is closed,
    /// by plaa's name on the bus. The daemon starts too, as sending
    /// starts it. Its video output, which sends the camera, is the
    /// daemon's own. Turned off, the video input stays, as other apps may
    /// take video through it; the daemon stops opening plaa only as that
    /// switch turns off (`wake_changed`), as another app may have asked
    /// for its own. The call settings are left as they are, for foon.
    pub(crate) fn offer_daemon(&self, wake_changed: bool) {
        #[cfg(target_os = "linux")]
        if let Some(interface) = &self.settings.avb_interface {
            let wake = match (self.settings.avb_wake, wake_changed) {
                (true, _) => avb_media::Wake::Open(format!("dbus:{}", crate::activation::NAME)),
                (false, true) => avb_media::Wake::Off,
                (false, false) => avb_media::Wake::Keep,
            };
            if self.settings.avb_video_input || self.settings.avb_wake {
                avb_media::enable_daemon(interface);
            }
            avb_media::configure_daemon(
                interface,
                self.settings.avb_video_input,
                wake,
                avb_media::VideoOutput::Keep,
                avb_media::CallOffer::Keep,
            );
        }
        #[cfg(not(target_os = "linux"))]
        let _ = wake_changed;
    }

    /// The network changed: the windows show it anew.
    pub(crate) fn avb_changed(&mut self) {
        if let Some(network) = &self.avb {
            self.avb_snapshot = Arc::new(network.snapshot());
        }
    }

    pub(crate) fn avb_connect(
        &self,
        talker: (EntityId, u16),
        listener: (EntityId, u16),
        format: Option<avb_media::StreamFormat>,
    ) {
        if let Some(network) = &self.avb {
            network.connect(talker, listener, format);
        }
    }

    pub(crate) fn avb_disconnect(&self, listener: (EntityId, u16)) {
        if let Some(network) = &self.avb {
            network.disconnect(listener);
        }
    }

    /// Tells plaa's AVB side what the windows show of the network, which
    /// it keeps up to date: whether any lists the talkers and listeners,
    /// in the Network Audio sheet or a Connect menu, and the listeners
    /// chosen in the sheet.
    pub(crate) fn watch_avb(&mut self) {
        let Some(network) = &self.avb else {
            return;
        };
        let mut listed = self.start_connect.is_some_and(|id| {
            self.windows
                .get(&id)
                .is_some_and(|window| matches!(window.content, Content::Start))
        });
        let mut chosen = Vec::new();
        for window in self.windows.values() {
            if let Content::Recorder(recorder) = &window.content {
                listed |= recorder.network || recorder.menu == Some(Menu::Connect);
                if recorder.network {
                    chosen.extend(recorder.listener);
                }
            }
            let Some(player) = window.player() else {
                continue;
            };
            if player.sheet == Some(Sheet::Network) {
                listed = true;
                chosen.extend(player.listener);
            }
            listed |= player.menu == Some(Menu::Connect);
        }
        let watched = (listed, chosen);
        if self.avb_watched != watched {
            network.watch(watched.0, watched.1.clone());
            self.avb_watched = watched;
        }
    }

    /// Hands what the media window plays to plaa's talker, and no other
    /// window's: the window last played or used, as for the media keys.
    pub(crate) fn feed_avb(&mut self) {
        let sending = self.avb.is_some() && self.settings.avb_talker;
        let wanted = self
            .media_window()
            .filter(|_| sending)
            .and_then(|id| Some((id, self.windows.get(&id)?.player()?.surface)));
        if wanted == self.avb_feeding {
            return;
        }
        self.stop_feeding();
        let Some((id, _)) = wanted else {
            return;
        };
        let Some(sound) = self.avb.as_ref().map(Network::sound) else {
            return;
        };
        if let Some(player) = self.windows.get(&id).and_then(|window| window.player()) {
            player
                .player
                .set_copy(Some(Arc::new(move |frames: &[f32], rate| {
                    sound.take(frames, rate);
                })));
            self.avb_feeding = wanted;
        }
    }

    /// The window being sent stops handing its sound over.
    fn stop_feeding(&mut self) {
        if let Some((id, surface)) = self.avb_feeding.take()
            && let Some(window) = self.windows.get(&id)
            && let Content::Player(player) = &window.content
            && player.surface == surface
        {
            player.player.set_copy(None);
        }
    }

    /// The window `id` closed: it was perhaps the one being sent, the one
    /// with its Connect menu open, or one playing the stream plaa listens
    /// to, which stops.
    pub(crate) fn avb_window_closed(&mut self, id: window::Id) {
        if self.avb_feeding.is_some_and(|(feeding, _)| feeding == id) {
            self.avb_feeding = None;
        }
        if self.start_connect == Some(id) {
            self.start_connect = None;
        }
        if self.connect_window == Some(id) {
            self.connect_window = None;
        }
        self.listen_paused.remove(&id);
        if let (Some(talker), Some((ours, Some(bound)))) = (self.live_talker(id), self.own_input())
            && talker == bound
        {
            self.avb_disconnect(ours);
        }
        // Closing the video a controller connected this computer to
        // disconnects it, as closing a stream plaa listens to does.
        if let (Some(talker), Some((ours, Some(bound)))) =
            (self.watched_talker(id), self.own_video_input())
            && talker == bound
        {
            self.avb_disconnect(ours);
        }
    }

    /// plaa's own stream input of sound, and the talker it takes, where
    /// bound: while sending, as plaa plays what it takes only then.
    pub(crate) fn own_input(&self) -> Option<(End, Option<End>)> {
        if !self.settings.avb_talker {
            return None;
        }
        let own = self
            .avb_snapshot
            .entities
            .iter()
            .find(|entity| entity.own)?;
        let input = own.inputs.iter().find(|input| !takes_video(input))?;
        Some(((own.id, input.index), input.bound))
    }

    /// The entity this computer's Call input is bound to, where it is.
    fn call_input_talker(&self) -> Option<avb_media::EntityId> {
        let own = self
            .avb_snapshot
            .entities
            .iter()
            .find(|entity| entity.own)?;
        let input = own
            .inputs
            .iter()
            .find(|input| input.name == avb_media::CALL_STREAM)?;
        input.bound.map(|(talker, _)| talker)
    }

    /// This computer's stream input of video, as avb-endpointd's entity
    /// may have, and the talker a controller connected it to, where it
    /// has been read.
    fn own_video_input(&self) -> Option<(End, Option<End>)> {
        let own = self
            .avb_snapshot
            .entities
            .iter()
            .find(|entity| entity.own)?;
        let input = own.inputs.iter().find(|input| takes_video(input))?;
        Some(((own.id, input.index), input.bound))
    }

    /// The entities watching this computer's camera, by name.
    #[cfg(target_os = "linux")]
    pub(crate) fn camera_watchers(&self) -> Vec<String> {
        self.listeners_of(takes_video)
    }

    /// The entities listening to this computer's Mic output, by name.
    #[cfg(target_os = "linux")]
    pub(crate) fn mic_listeners(&self) -> Vec<String> {
        let Some(name) = self.sharing.mic_output.clone() else {
            return Vec::new();
        };
        self.listeners_of(|output| output.name == name && !takes_video(output))
    }

    /// The entities with an input bound to the first of this computer's
    /// outputs that is `wanted`, by name, this computer's own included.
    /// This computer's entity is the daemon's, as plaa needn't send.
    #[cfg(target_os = "linux")]
    fn listeners_of(&self, wanted: impl Fn(&avb_media::Stream) -> bool) -> Vec<String> {
        let snapshot = &self.avb_snapshot;
        let Some(own) = snapshot
            .entities
            .iter()
            .find(|entity| Some(entity.id) == self.sharing.entity)
        else {
            return Vec::new();
        };
        let Some(output) = own.outputs.iter().find(|output| wanted(output)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = snapshot
            .entities
            .iter()
            .filter(|entity| {
                entity
                    .inputs
                    .iter()
                    .any(|input| input.bound == Some((own.id, output.index)))
            })
            .map(|entity| entity.name.clone())
            .collect();
        names.dedup();
        names
    }

    /// Watches `talker`'s video in a window as a file plays: the one
    /// watching it already comes forward; else it plays in the start
    /// window it was asked from, or a new one.
    pub(crate) fn watch_video(&mut self, from: window::Id, talker: End) -> Task<Message> {
        if self.start_connect == Some(from) {
            self.start_connect = None;
        }
        let source = Source::Live {
            id: crate::network::video_id(talker),
            name: crate::network::talker_name(&self.avb_snapshot, talker),
        };
        self.open_sources(vec![source], Some(from))
    }

    /// Whether window `id` plays a stream plaa listens to: sound through
    /// plaa's input, not video it watches, which plays and pauses as a
    /// file does.
    pub(crate) fn plays_live(&self, id: window::Id) -> bool {
        self.windows
            .get(&id)
            .and_then(|window| window.player())
            .is_some_and(|player| player.source().is_live())
            && !self.watches_video(id)
    }

    /// Whether window `id` shows video plaa watches.
    fn watches_video(&self, id: window::Id) -> bool {
        self.watched_talker(id).is_some()
    }

    /// The talker whose video window `id` shows.
    fn watched_talker(&self, id: window::Id) -> Option<End> {
        let player = self.windows.get(&id)?.player()?;
        match player.source() {
            Source::Live { id, .. } => crate::network::video_talker_of(id),
            _ => None,
        }
    }

    /// The window showing `talker`'s video.
    fn window_watching(&self, talker: End) -> Option<window::Id> {
        self.windows
            .keys()
            .copied()
            .find(|id| self.watched_talker(*id) == Some(talker))
    }

    /// Shows the video a controller connected this computer's video input
    /// to, where Settings ask for it, as the Connect menu's Video heading
    /// does: in the window showing that talker already, in place of the
    /// talker it took before, or in the lone start window or a new one.
    /// Disconnected, the window showing it closes, so plaa stops taking
    /// the stream as well. An input not yet read, or gone for a while as
    /// the daemon restarts, changes nothing.
    pub(crate) fn follow_watching(&mut self) -> Task<Message> {
        if !self.settings.avb_video_input {
            self.video_followed = None;
            return Task::none();
        }
        let Some((_, bound)) = self.own_video_input() else {
            return Task::none();
        };
        // A call, which foon shows, binds the video input to the other
        // side as it binds the Call input, which only calls bind, to the
        // same side. The binding is kept as the call's until the video
        // input's own unbinding is seen, as the Call input may be let go
        // first. A window that followed such a binding first lets it go.
        if calls_own(bound, self.call_video_bound, self.call_input_talker()) {
            self.call_video_bound = bound;
            if self.video_followed == bound {
                self.video_followed = None;
                if let Some(id) = bound.and_then(|talker| self.window_watching(talker)) {
                    return self.let_go_of_video(id);
                }
            }
            return Task::none();
        }
        self.call_video_bound = None;
        if bound == self.video_followed {
            return Task::none();
        }
        let before = std::mem::replace(&mut self.video_followed, bound);
        let showing = before.and_then(|talker| self.window_watching(talker));
        let Some(talker) = bound else {
            return showing.map_or_else(Task::none, |id| self.close_window(id));
        };
        if self.window_watching(talker).is_some() {
            return Task::none();
        }
        let source = Source::Live {
            id: crate::network::video_id(talker),
            name: crate::network::talker_name(&self.avb_snapshot, talker),
        };
        if let Some(id) = showing
            && let Some(list) = Playlist::new(vec![source.clone()], 0)
        {
            self.play_in(id, list, true);
            return Task::none();
        }
        let into = self.lone_start();
        self.open_sources(vec![source], into)
    }

    /// Closes window `id`, whose video a call claims, with the start
    /// window opening in its place where it was plaa's only one, so plaa
    /// stays open.
    fn let_go_of_video(&mut self, id: window::Id) -> Task<Message> {
        let close = self.close_window(id);
        if self.windows.len() == 1 && !super::one_window() {
            return Task::batch([self.open_window(None), close]);
        }
        close
    }

    /// The talker whose stream window `id` plays.
    fn live_talker(&self, id: window::Id) -> Option<End> {
        let player = self.windows.get(&id)?.player()?;
        match player.source() {
            Source::Live { id, .. } => crate::network::talker_of(id),
            _ => None,
        }
    }

    /// Plays the stream plaa's input takes in a window, as a file plays:
    /// on in the window that plays it already, in place of another talker's
    /// in a window that played that, or in the start window it was
    /// connected from, the lone start window, or a new one. Once it takes
    /// none, the windows playing a stream pause.
    pub(crate) fn follow_listening(&mut self) -> Task<Message> {
        let Some((_, bound)) = self.own_input() else {
            return Task::none();
        };
        let playing: Vec<(window::Id, Option<End>)> = self
            .windows
            .keys()
            .copied()
            .filter(|id| self.plays_live(*id))
            .map(|id| (id, self.live_talker(id)))
            .collect();
        let Some(talker) = bound else {
            self.listen_paused.clear();
            for (id, _) in &playing {
                if let Some(player) = self.player_mut(*id) {
                    player.player.pause();
                }
            }
            return Task::none();
        };
        if let Some((id, _)) = playing.iter().find(|(_, plays)| *plays == Some(talker)) {
            // Paused, it stops listening, and plays when it hears again.
            if !self.listen_paused.contains(id)
                && let Some(player) = self.player_mut(*id)
                && player.player.paused()
            {
                player.player.play();
            }
            return Task::none();
        }
        let source = Source::Live {
            id: crate::network::live_id(talker),
            name: crate::network::talker_name(&self.avb_snapshot, talker),
        };
        if let Some((id, _)) = playing.first() {
            if let Some(list) = Playlist::new(vec![source], 0) {
                self.listen_paused.remove(id);
                self.play_in(*id, list, true);
            }
            return Task::none();
        }
        let into = self
            .connect_window
            .take()
            .filter(|id| {
                self.windows
                    .get(id)
                    .is_some_and(|window| matches!(window.content, Content::Start))
            })
            .or_else(|| self.lone_start());
        self.open_sources(vec![source], into)
    }

    /// Play or pause in window `id`, which plays a stream: listens to its
    /// talker again, or stops listening.
    pub(crate) fn toggle_listening(&mut self, id: window::Id) {
        let (Some(talker), Some((ours, bound))) = (self.live_talker(id), self.own_input()) else {
            return;
        };
        let paused = self
            .player_mut(id)
            .is_none_or(|player| player.player.paused());
        if paused {
            self.listen_paused.remove(&id);
            self.connect_window = Some(id);
            if bound == Some(talker) {
                if let Some(player) = self.player_mut(id) {
                    player.player.play();
                }
            } else {
                self.avb_connect(talker, ours, None);
            }
        } else {
            self.listen_paused.insert(id);
            if let Some(player) = self.player_mut(id) {
                player.player.pause();
            }
            if bound == Some(talker) {
                self.avb_disconnect(ours);
            }
        }
    }
}

/// The pictures of a talker's video plaa watches, for a player, calling
/// `seen` as each comes: watching stops as the player goes.
pub(super) fn live_pictures(
    watching: avb_media::Watching,
    seen: impl Fn() + Send + 'static,
) -> scramble_media::LiveVideo {
    let mut next = watching.open();
    scramble_media::LiveVideo::new(Box::new(move |timeout| {
        let watched = next(timeout)?;
        seen();
        Some(match watched {
            avb_media::Watched::Coded(coded) => {
                scramble_media::LiveItem::Coded(scramble_media::LivePicture {
                    codec: match coded.codec {
                        avb_media::Codec::H264 => scramble_media::LiveCodec::H264,
                        avb_media::Codec::Mjpeg => scramble_media::LiveCodec::Mjpeg,
                    },
                    data: coded.data,
                    key: coded.key,
                    at: coded.at,
                })
            }
            avb_media::Watched::Raw(picture) => scramble_media::LiveItem::Raw(live_raw(&picture)),
        })
    }))
}

/// A raw picture for a player: shown whole once its last line is due, in
/// the matrix its format names, else BT.601, at video range.
fn live_raw(picture: &avb_media::rvf::Picture) -> scramble_media::LiveRaw {
    let planes = picture.planes();
    scramble_media::LiveRaw {
        width: u32::from(picture.format.width),
        height: u32::from(picture.format.height),
        sampling: match picture.packing {
            avb_media::Packing::Uyvy => scramble_media::Sampling::Yuv422,
            avb_media::Packing::Yuv420Pairs => scramble_media::Sampling::Yuv420,
        },
        y: planes.y,
        cb: planes.cb,
        cr: planes.cr,
        matrix: crate::network::raw_matrix(picture.format.colorspace)
            .unwrap_or(scramble_media::Matrix::Bt601),
        full_range: false,
        at: picture.last_at,
    }
}

/// Whether a stream input takes video: its current format, or one it
/// lists, is video plaa shows.
fn takes_video(input: &avb_media::Stream) -> bool {
    std::iter::once(input.format)
        .chain(input.formats.iter().copied())
        .any(crate::network::shows_video)
}

/// Whether the talker this computer's video input is `bound` to is a
/// call's: one a call took, `kept` until its binding is undone, or that
/// of the side the Call input is bound to, `call_input`, as only calls
/// bind that.
fn calls_own(
    bound: Option<End>,
    kept: Option<End>,
    call_input: Option<avb_media::EntityId>,
) -> bool {
    bound.is_some_and(|bound| kept == Some(bound) || call_input == Some(bound.0))
}

#[cfg(test)]
mod tests {
    use avb_media::{EntityId, Stream, StreamFormat};

    use super::{calls_own, live_raw, takes_video};

    #[cfg(target_os = "linux")]
    #[test]
    fn the_helper_is_found_once_installed() {
        let folder = std::env::temp_dir().join(format!("plaa-helper-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let folders = [std::path::Path::new("/nonexistent"), folder.as_path()];
        assert!(!super::has_helper(folders));
        std::fs::write(folder.join(avb_media::HELPER), "").unwrap();
        assert!(super::has_helper(folders));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    const STEREO: StreamFormat = StreamFormat(0x0205_0220_0080_6000);
    const H264: StreamFormat = StreamFormat(0x0302_0100_0000_0000);
    const MJPEG_1080: StreamFormat = StreamFormat(0x0302_0080_0001_f087);

    fn input(format: StreamFormat, formats: &[StreamFormat]) -> Stream {
        Stream {
            index: 0,
            name: String::new(),
            format,
            formats: formats.to_vec(),
            bound: None,
            info: None,
            counters: None,
        }
    }

    /// Listen and the pools take sound; the daemon's Video input takes
    /// video by its current format or any it lists.
    #[test]
    fn video_inputs_are_told_by_format() {
        assert!(!takes_video(&input(STEREO, &[STEREO])));
        assert!(takes_video(&input(H264, &[H264, MJPEG_1080])));
        assert!(takes_video(&input(STEREO, &[STEREO, MJPEG_1080])));
        let raw = avb_media::rvf::basic_format(320, 240, avb_media::rvf::rate_code(30).unwrap());
        assert!(takes_video(&input(raw, &[raw])));
    }

    /// A raw picture shows whole once its last line is due, its samples in
    /// planes, BT.709 where its format says so and BT.601 otherwise, at
    /// video range.
    #[test]
    fn a_raw_picture_shows_at_its_last_line() {
        let format = avb_media::raw_format(avb_media::rvf::basic_format(
            2,
            2,
            avb_media::rvf::rate_code(30).unwrap(),
        ))
        .unwrap();
        let first = std::time::Instant::now();
        let last = first + std::time::Duration::from_millis(33);
        let mut picture = avb_media::rvf::Picture {
            format,
            packing: avb_media::Packing::Uyvy,
            data: vec![90, 16, 240, 235, 100, 50, 150, 60],
            at: Some(first),
            last_at: Some(last),
            missing: 0,
        };
        let raw = live_raw(&picture);
        assert_eq!((raw.width, raw.height), (2, 2));
        assert_eq!(raw.sampling, scramble_media::Sampling::Yuv422);
        assert_eq!(raw.y, [16, 235, 50, 60]);
        assert_eq!((raw.cb, raw.cr), (vec![90, 100], vec![240, 150]));
        assert_eq!(raw.matrix, scramble_media::Matrix::Bt709);
        assert!(!raw.full_range);
        assert_eq!(raw.at, Some(last));
        picture.format.colorspace = 0x1;
        assert_eq!(live_raw(&picture).matrix, scramble_media::Matrix::Bt601);
        picture.format.colorspace = 0x9;
        assert_eq!(live_raw(&picture).matrix, scramble_media::Matrix::Bt2020);
    }

    /// The video a call binds stays out of plaa's windows: while the Call
    /// input is bound to the same side, and after until undone. Connect's
    /// to others is shown.
    #[test]
    fn a_calls_video_is_told_apart() {
        let mac = EntityId(0xd011_e5ff_7097_f544);
        let esp = EntityId(0x8c1f_6436_c170_0000);
        let video = Some((mac, 0));
        assert!(calls_own(video, video, None));
        assert!(calls_own(video, None, Some(mac)));
        assert!(!calls_own(video, None, None));
        assert!(!calls_own(Some((esp, 0)), None, Some(mac)));
        assert!(!calls_own(None, None, Some(mac)));
    }
}

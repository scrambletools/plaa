//! Calls with the other plaa computers on the AVB network. The Call menu
//! lists those that take calls and rings one; a call's own window opens
//! as a call starts, from either side, and shows how it stands; the ring
//! sounds while one rings here. avb-endpointd wakes plaa for a ring over
//! D-Bus, plaa open or not, which plaa-avb then answers. Once answered,
//! the window shows the other side's camera filling it and this side's
//! own small and mirrored in a corner it can be dragged to, with Mute,
//! Camera and Hang up; avb-endpointd carries the sound.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use iced::{Point, Size, Task, window};
use plaa_avb::{Ended, EntityId, Phase, Rung};
use plaa_media::{LiveItem, LiveVideo, Options, Player, Source};

use super::{Content, Message, Plaa};
use crate::External;
use crate::window::Activity;

/// How long a call's window shows how the call ended before it closes.
const ENDED_SHOWN: Duration = Duration::from_secs(4);

/// The size a call's window opens at.
const CALL_WINDOW: Size = Size::new(720.0, 480.0);

/// How long the other side's pictures may stop before the window takes
/// its camera to be off and shows its name rather than its last picture.
const PICTURES_STOPPED: Duration = Duration::from_secs(1);

/// What the call's window asks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallAction {
    Accept,
    Decline,
    /// Cancels the ring, or hangs up.
    Leave,
    /// Closes the window of a call that ended.
    Close,
    /// Mutes this side, or lets it be heard again.
    ToggleMute,
    /// Turns this side's camera off, or on again.
    ToggleCamera,
    /// This side's picture is grabbed, moved to a point in the window, or
    /// let go, to settle in the corner nearest.
    DragStart,
    DragMove(Point),
    DragEnd,
    /// Nothing to do.
    Nothing,
}

/// Where this side's own picture sits in the call's window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    /// The corner nearest `point` in a window `size` big.
    fn nearest(point: Point, size: Size) -> Corner {
        match (point.x < size.width / 2.0, point.y < size.height / 2.0) {
            (true, true) => Corner::TopLeft,
            (false, true) => Corner::TopRight,
            (true, false) => Corner::BottomLeft,
            (false, false) => Corner::BottomRight,
        }
    }
}

/// A picture the call's window shows: the other side's camera, or this
/// side's own.
pub(crate) struct Shown {
    pub(crate) player: Player,
    pub(crate) surface: u64,
    pub(crate) activity: Arc<Activity>,
    /// The other side's video output it shows, for the other side's.
    talker: Option<(EntityId, u16)>,
    /// When the last of the other side's pictures came, for the other
    /// side's.
    seen: Option<Arc<Mutex<Option<Instant>>>>,
}

/// How the other side's camera stands, as the call's window shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pictures {
    /// None has come yet.
    Awaited,
    /// They come, the last within `PICTURES_STOPPED`.
    Coming,
    /// They came and stopped, as its camera went off.
    Stopped,
}

impl Pictures {
    /// How they stand at `now`, the last having come at `last`.
    fn at(last: Option<Instant>, now: Instant) -> Pictures {
        match last {
            None => Pictures::Awaited,
            Some(last) if now.saturating_duration_since(last) < PICTURES_STOPPED => {
                Pictures::Coming
            }
            Some(_) => Pictures::Stopped,
        }
    }
}

impl Shown {
    /// How the other side's pictures stand, for the other side's.
    pub(crate) fn pictures(&self) -> Pictures {
        let last = self
            .seen
            .as_ref()
            .and_then(|seen| *seen.lock().unwrap_or_else(PoisonError::into_inner));
        Pictures::at(last, Instant::now())
    }
}

/// The pictures of the call's window, and where this side's sits.
#[derive(Default)]
pub(crate) struct CallMedia {
    pub(crate) remote: Option<Shown>,
    pub(crate) own: Option<Shown>,
    pub(crate) corner: Corner,
    /// While this side's picture is dragged, where the pointer last was.
    pub(crate) dragging: Option<Option<Point>>,
}

impl CallMedia {
    pub(crate) fn shows_pictures(&self) -> bool {
        self.remote.is_some() || self.own.is_some()
    }
}

impl Plaa {
    /// The window showing the call, where one does.
    pub(crate) fn call_window(&self) -> Option<window::Id> {
        self.windows
            .iter()
            .find(|(_, window)| matches!(window.content, Content::Call(_)))
            .map(|(id, _)| *id)
    }

    /// The name calls show this computer by.
    pub(crate) fn call_name(&self) -> String {
        plaa_avb::call::name_shown(&self.settings.avb_call_name)
    }

    /// Rings the computer of `entity`, as the Call menu lists it.
    pub(crate) fn ring_computer(&mut self, entity: EntityId) {
        if let Some(network) = &self.avb {
            network.ring(entity);
        }
    }

    /// avb-endpointd woke plaa for a ring, saying who rings as the bus's
    /// parameter does.
    pub(crate) fn rung(&mut self, parameter: &str) {
        if !self.settings.avb_calls {
            return;
        }
        let Some(rung) = Rung::parse(parameter) else {
            eprintln!("plaa: a ring plaa could not read: {parameter:?}");
            return;
        };
        if let Some(network) = &self.avb {
            network.rung(rung);
        }
    }

    pub(crate) fn call_action(&mut self, action: CallAction) -> Task<Message> {
        if let Some(media) = self.call_media_mut() {
            match action {
                CallAction::DragStart => media.dragging = Some(None),
                CallAction::DragMove(point) if media.dragging.is_some() => {
                    media.dragging = Some(Some(point));
                }
                _ => {}
            }
        }
        if action == CallAction::DragEnd {
            let size = self
                .call_window()
                .and_then(|id| self.windows.get(&id))
                .map(|window| window.size);
            if let (Some(size), Some(media)) = (size, self.call_media_mut())
                && let Some(dragged) = media.dragging.take()
                && let Some(point) = dragged
            {
                media.corner = Corner::nearest(point, size);
            }
        }
        let Some(network) = &self.avb else {
            return Task::none();
        };
        match action {
            CallAction::Accept => network.answer(true),
            CallAction::Decline => network.answer(false),
            CallAction::Leave => network.leave_call(),
            CallAction::Close => {
                if let Some(id) = self.call_window() {
                    return window::close(id);
                }
            }
            CallAction::ToggleMute => {
                self.call_muted = !self.call_muted;
                network.mute_call(self.call_muted);
            }
            CallAction::ToggleCamera => {
                self.call_camera_off = !self.call_camera_off;
                if let Some(media) = self.call_media_mut() {
                    media.own = None;
                }
                self.follow_sending();
                self.follow_call_media();
            }
            CallAction::DragStart
            | CallAction::DragMove(_)
            | CallAction::DragEnd
            | CallAction::Nothing => {}
        }
        Task::none()
    }

    /// The pictures of the call's window, where one shows.
    fn call_media_mut(&mut self) -> Option<&mut CallMedia> {
        let id = self.call_window()?;
        match &mut self.windows.get_mut(&id)?.content {
            Content::Call(media) => Some(media),
            _ => None,
        }
    }

    /// What the call's window says of this computer's call sound.
    pub(crate) fn call_sound_notices(&self) -> Vec<String> {
        sound_notices(&self.avb_snapshot)
    }

    /// Whether a call is answered and under way.
    pub(crate) fn in_call(&self) -> bool {
        self.avb_snapshot
            .call
            .as_ref()
            .is_some_and(|call| call.phase == Phase::InCall)
    }

    /// The other side's video output, where the call is under way and it
    /// sends one.
    pub(crate) fn call_peer_video(&self) -> Option<(EntityId, u16)> {
        let call = self
            .avb_snapshot
            .call
            .as_ref()
            .filter(|call| call.phase == Phase::InCall)?;
        let peer = call.peer?;
        Some((peer.entity, peer.video?.0))
    }

    /// A player for the call's window of live pictures, named `name`.
    fn call_player(&mut self, id: String, name: String, pictures: LiveVideo) -> Shown {
        let options = Options {
            hardware: self.settings.hardware_decoding,
            live_video: Some(pictures),
            // Each picture is drawn as it is ready, not at the next look.
            live_wake: Some(plaa_media::LiveWake(Arc::new(crate::redraw))),
            ..Options::default()
        };
        let player = Player::open(Source::Live { id, name }, options, move |event| {
            crate::post(External::CallPlayer(event));
        });
        let surface = self.next_surface;
        self.next_surface += 1;
        Shown {
            player,
            surface,
            activity: Arc::new(Activity::new()),
            talker: None,
            seen: None,
        }
    }

    /// Shows the other side's camera and this side's own in the call's
    /// window while the call is under way, and lets them go as it ends,
    /// when this side's mute and camera come back for the next call.
    pub(crate) fn follow_call_media(&mut self) {
        if self.call_window().is_none() {
            return;
        }
        if !self.in_call() {
            if self.call_muted
                && let Some(network) = &self.avb
            {
                network.mute_call(false);
            }
            self.call_muted = false;
            self.call_camera_off = false;
            if let Some(media) = self.call_media_mut() {
                media.remote = None;
                media.own = None;
            }
            return;
        }
        let talker = self.call_peer_video();
        let shown = self
            .call_media_mut()
            .and_then(|media| media.remote.as_ref().map(|remote| remote.talker));
        if shown != Some(talker) {
            let remote = match (talker, &self.avb) {
                (Some(talker), Some(network)) => {
                    let seen = Arc::new(Mutex::new(None));
                    let noted = seen.clone();
                    let pictures =
                        super::avb::live_pictures(network.watch_call_video(talker), move || {
                            *noted.lock().unwrap_or_else(PoisonError::into_inner) =
                                Some(Instant::now());
                        });
                    let name = self
                        .avb_snapshot
                        .call
                        .as_ref()
                        .map(|call| call.name.clone())
                        .unwrap_or_default();
                    let mut shown =
                        self.call_player(crate::network::video_id(talker), name, pictures);
                    shown.talker = Some(talker);
                    shown.seen = Some(seen);
                    Some(shown)
                }
                _ => None,
            };
            if let Some(media) = self.call_media_mut() {
                media.remote = remote;
            }
        }
        let wants_own = !self.call_camera_off
            && self
                .call_media_mut()
                .is_some_and(|media| media.own.is_none());
        if wants_own && let Some(previews) = self.call_preview.take() {
            let pictures =
                LiveVideo::new(Box::new(move |timeout| previews.recv_timeout(timeout).ok()));
            let own = self.call_player("call-own".into(), self.call_name(), pictures);
            if let Some(media) = self.call_media_mut() {
                media.own = Some(own);
            }
        }
    }

    /// The call's window closed: a call under way ends, and an ended one
    /// is let go.
    pub(crate) fn call_window_closed(&mut self) {
        self.ringer = None;
        if let Some(network) = &self.avb {
            network.leave_call();
            network.dismiss_call();
        }
    }

    /// The ended call `id` has shown long enough: its window closes, if it
    /// still shows it.
    pub(crate) fn call_ended_shown(&mut self, id: u64) -> Task<Message> {
        let ended = self
            .avb_snapshot
            .call
            .as_ref()
            .is_some_and(|call| call.id == id && matches!(call.phase, Phase::Ended(_)));
        match self.call_window() {
            Some(window) if ended => window::close(window),
            _ => Task::none(),
        }
    }

    /// Follows the call as plaa-avb says it stands: its window opens as
    /// a call starts and closes a while after it ends, and the ring
    /// sounds while it rings here.
    pub(crate) fn follow_call(&mut self) -> Task<Message> {
        let call = self.avb_snapshot.call.clone();
        let ringing = call
            .as_ref()
            .is_some_and(|call| call.phase == Phase::Incoming);
        if !ringing {
            self.ringer = None;
        } else if self.ringer.is_none() {
            self.ringer = Some(plaa_media::ring::Ringer::start(
                self.settings.audio_device.clone(),
                self.settings.volume,
            ));
        }
        let shown = self.call_window();
        let Some(call) = call else {
            return match shown {
                Some(id) => window::close(id),
                None => Task::none(),
            };
        };
        let ended = matches!(call.phase, Phase::Ended(_));
        match shown {
            None if ended => {
                // Over before it showed, or after its window closed.
                if let Some(network) = &self.avb {
                    network.dismiss_call();
                }
                Task::none()
            }
            None => {
                let (id, opened) = self.new_window(CALL_WINDOW);
                if let Some(window) = self.windows.get_mut(&id) {
                    window.content = Content::Call(Box::default());
                }
                Task::batch([opened, window::gain_focus(id)])
            }
            Some(_) if ended && self.call_ended != Some(call.id) => {
                self.call_ended = Some(call.id);
                // A lost call stays saying so until closed, as it may
                // have gone while nobody looked.
                if call.phase != Phase::Ended(Ended::Lost) {
                    let id = call.id;
                    std::thread::spawn(move || {
                        std::thread::sleep(ENDED_SHOWN);
                        crate::post(External::CallEndedShown(id));
                    });
                }
                self.follow_call_media();
                Task::none()
            }
            Some(_) => {
                self.follow_call_media();
                Task::none()
            }
        }
    }

    /// The pictures the camera sends, or takes, for this side's own
    /// picture in the call's window: a channel the sending fills, as it
    /// starts anew. Few wait in it, as those the camera takes hold its
    /// buffers.
    pub(crate) fn call_previews(&mut self) -> std::sync::mpsc::SyncSender<LiveItem> {
        let (previews, taken) = std::sync::mpsc::sync_channel(2);
        self.call_preview = Some(taken);
        // The window shows the new one from now on.
        if let Some(media) = self.call_media_mut() {
            media.own = None;
        }
        previews
    }

    /// Tells plaa-avb whether a Call menu shows, for it to ask which
    /// computers take calls meanwhile.
    pub(crate) fn list_callable(&mut self) {
        let Some(network) = &self.avb else {
            return;
        };
        let start = self.start_call.is_some_and(|id| {
            self.windows
                .get(&id)
                .is_some_and(|window| matches!(window.content, Content::Start))
        });
        let listing = start
            || self.windows.values().any(|window| {
                window
                    .player()
                    .is_some_and(|player| player.menu == Some(crate::window::Menu::Call))
            });
        if listing != self.call_listing {
            network.list_callable(listing);
            self.call_listing = listing;
        }
    }
}

/// What the call's window says of this computer's call sound that can't
/// reach its devices, as `snapshot` has it: the microphone, whose silence
/// the other side hears, and the speakers, which play nothing of the
/// call; and to install pipewire-alsa, where that is why. Then a
/// microphone that sends only silence, though not muted here.
fn sound_notices(snapshot: &plaa_avb::Snapshot) -> Vec<String> {
    let mut notices: Vec<String> = snapshot
        .audio_errors
        .iter()
        .filter(|kept| kept.call)
        .map(|kept| {
            let error = kept.error.clone();
            if kept.output {
                crate::fl!("call-microphone-error", error = error)
            } else {
                crate::fl!("call-speakers-error", error = error)
            }
        })
        .collect();
    if !notices.is_empty() && snapshot.pipewire_alsa_missing {
        notices.push(crate::fl!("avb-pipewire-alsa"));
    }
    if snapshot.call_mic_silent {
        notices.push(crate::fl!("call-microphone-silent"));
    }
    notices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_sound_kept_from_its_devices_is_told_with_pipewire_alsa() {
        let kept = |output: bool, call: bool| plaa_avb::AudioError {
            stream: if call { "Call" } else { "Listen" }.into(),
            output,
            call,
            error: "gone".into(),
        };
        let mut snapshot = plaa_avb::Snapshot {
            audio_errors: vec![kept(true, true), kept(false, true), kept(false, false)],
            ..plaa_avb::Snapshot::default()
        };
        let notices = sound_notices(&snapshot);
        assert_eq!(notices.len(), 2, "the call's streams alone: {notices:?}");
        assert!(notices.iter().all(|notice| notice.contains("gone")));
        snapshot.pipewire_alsa_missing = true;
        let notices = sound_notices(&snapshot);
        assert_eq!(notices.len(), 3);
        assert!(notices[2].contains("pipewire-alsa"));
        assert!(sound_notices(&plaa_avb::Snapshot::default()).is_empty());
    }

    #[test]
    fn pictures_that_stop_show_the_camera_off() {
        let now = Instant::now() + Duration::from_secs(10);
        assert_eq!(Pictures::at(None, now), Pictures::Awaited);
        let recent = now - Duration::from_millis(100);
        assert_eq!(Pictures::at(Some(recent), now), Pictures::Coming);
        let stopped = now - PICTURES_STOPPED;
        assert_eq!(Pictures::at(Some(stopped), now), Pictures::Stopped);
    }
}

//! plaa on the AVB network: started on the interface Settings name, its
//! controller's view of the talkers and listeners kept for the windows to
//! show, what the media window plays handed to plaa's own talker, and
//! the talkers' video watched in windows of their own.

use std::sync::Arc;

use iced::{Task, window};
use plaa_avb::{EntityId, Network, Snapshot};
use plaa_media::Source;

use super::{Content, Message, Plaa};
use crate::External;
use crate::playlist::Playlist;
use crate::window::{Menu, Sheet};

/// An entity's stream: the entity, and its output's or input's index.
type End = (EntityId, u16);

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
        // Windows has no AVB yet, whatever the settings file says.
        if cfg!(target_os = "windows") {
            return;
        }
        // On Linux, this computer's entity runs in avb-endpointd, which
        // sending starts and enables on the interface; it stays on when
        // sending goes off, as other apps may use it too.
        #[cfg(target_os = "linux")]
        if let (Some(interface), true) = (&self.settings.avb_interface, self.settings.avb_talker) {
            plaa_avb::enable_daemon(interface);
        }
        let Some(interface) = self.settings.avb_interface.clone() else {
            return;
        };
        let config = plaa_avb::Config {
            interface: interface.clone(),
            talker: self.settings.avb_talker,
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
        format: Option<plaa_avb::StreamFormat>,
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
    }

    /// plaa's own stream input, and the talker it takes, where bound.
    pub(crate) fn own_input(&self) -> Option<(End, Option<End>)> {
        let own = self
            .avb_snapshot
            .entities
            .iter()
            .find(|entity| entity.own)?;
        let input = own.inputs.first()?;
        Some(((own.id, input.index), input.bound))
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
        self.windows
            .get(&id)
            .and_then(|window| window.player())
            .is_some_and(|player| match player.source() {
                Source::Live { id, .. } => crate::network::video_talker_of(id).is_some(),
                _ => false,
            })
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

/// The pictures of a talker's video plaa watches, for a player: watching
/// stops as the player goes.
pub(super) fn live_pictures(watching: plaa_avb::Watching) -> plaa_media::LiveVideo {
    let mut next = watching.open();
    plaa_media::LiveVideo::new(Box::new(move |timeout| {
        let coded = next(timeout)?;
        Some(plaa_media::LivePicture {
            codec: match coded.codec {
                plaa_avb::Codec::H264 => plaa_media::LiveCodec::H264,
                plaa_avb::Codec::Mjpeg => plaa_media::LiveCodec::Mjpeg,
            },
            data: coded.data,
            key: coded.key,
            at: coded.at,
        })
    }))
}

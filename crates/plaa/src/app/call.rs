//! Calls with the other plaa computers on the AVB network. The Call menu
//! lists those that take calls and rings one; a call's own window opens
//! as a call starts, from either side, and shows how it stands; the ring
//! sounds while one rings here. avb-endpointd wakes plaa for a ring over
//! D-Bus, plaa open or not, which plaa-avb then answers.

use std::time::Duration;

use iced::{Size, Task, window};
use plaa_avb::{EntityId, Phase, Rung};

use super::{Content, Message, Plaa};
use crate::External;

/// How long a call's window shows how the call ended before it closes.
const ENDED_SHOWN: Duration = Duration::from_secs(4);

/// The size a call's window opens at.
const CALL_WINDOW: Size = Size::new(420.0, 360.0);

/// What the call's window asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallAction {
    Accept,
    Decline,
    /// Cancels the ring, or hangs up.
    Leave,
    /// Closes the window of a call that ended.
    Close,
}

impl Plaa {
    /// The window showing the call, where one does.
    pub(crate) fn call_window(&self) -> Option<window::Id> {
        self.windows
            .iter()
            .find(|(_, window)| matches!(window.content, Content::Call))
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
        }
        Task::none()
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
                    window.content = Content::Call;
                }
                Task::batch([opened, window::gain_focus(id)])
            }
            Some(_) if ended && self.call_ended != Some(call.id) => {
                self.call_ended = Some(call.id);
                let id = call.id;
                std::thread::spawn(move || {
                    std::thread::sleep(ENDED_SHOWN);
                    crate::post(External::CallEndedShown(id));
                });
                Task::none()
            }
            Some(_) => Task::none(),
        }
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

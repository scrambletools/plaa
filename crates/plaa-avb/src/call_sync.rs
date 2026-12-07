//! A call's sound and pictures lined up at this end, once each call, as
//! the sound's playout has settled. Both sides stamp each at capture, due
//! its transit after: the sound SR class B's, the pictures plaa's video
//! transit. Here the sound plays its playout after it is due, and a
//! picture shows about a frame of the display after. Whichever comes
//! sooner waits for the other: the pictures are held back, or the sound
//! plays later, at least the delay that matches them. The sound is given
//! that least from the call's start, so its device settles on it at once
//! rather than moving to it after.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::video::send::Talker;

/// How long after capture a call's sound is due: SR class B's transit,
/// as avb-endpointd's Call output and plaa's on a Mac declare.
pub(crate) const SOUND_TRANSIT: Duration = Duration::from_millis(12);

/// How long after capture a call's pictures are due, as plaa sends them:
/// avb-endpointd's video transit, and plaa's own on a Mac.
pub(crate) const PICTURE_TRANSIT: Duration = Duration::from_millis(50);

/// How long after it is due a picture shows: about a frame of a 60 Hz
/// display, as it waits for the next.
pub(crate) const SHOWING: Duration = Duration::from_micros(16_667);

/// How long into a call its sound's playout has settled, as avb-stream
/// chooses it in its first two seconds.
const SETTLING: Duration = Duration::from_secs(3);

/// The least the sound plays after it is due from a call's start: as
/// late as the pictures show, so a device quicker than that settles there
/// at once. One slower holds the pictures back once it has settled.
const EARLY_LEAST: Duration = PICTURE_TRANSIT
    .saturating_add(SHOWING)
    .saturating_sub(SOUND_TRANSIT);

/// How the call's sound and pictures line up here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Lined {
    /// How much later than due the pictures show.
    pub(crate) pictures_held: Duration,
    /// The least the sound plays after it is due, where it must wait for
    /// the pictures; none where they wait for it.
    pub(crate) sound_least: Option<Duration>,
}

/// Lines a call's sound, which plays `playout` after it is due, up with
/// its pictures.
pub(crate) fn line_up(playout: Duration) -> Lined {
    let sound = SOUND_TRANSIT + playout;
    let pictures = PICTURE_TRANSIT + SHOWING;
    match sound.checked_sub(pictures) {
        Some(held) => Lined {
            pictures_held: held,
            sound_least: None,
        },
        None => Lined {
            pictures_held: Duration::ZERO,
            sound_least: Some(pictures - SOUND_TRANSIT),
        },
    }
}

/// A call followed at this end: the lag of this side's sound that its
/// stamps leave out, which this side's pictures are sent due that much
/// later for, so both are stamped alike; and, once the sound here has
/// settled, how the pictures and sound here wait for each other.
#[derive(Debug, Default)]
pub(crate) struct Lining {
    /// How much later than due the call's pictures show here, in
    /// nanoseconds, shared with what watches them.
    hold: Arc<AtomicU64>,
    /// This side's unstamped sound lag, once known in the call.
    sent_lag: Option<Duration>,
    /// When the call came under way.
    since: Option<Duration>,
    /// How it lined up, once.
    lined: Option<Lined>,
    /// The sound was given the least that matches the pictures, as the
    /// call started.
    early: bool,
}

impl Lining {
    /// A call to follow, its pictures held back through `hold`.
    pub(crate) fn new(hold: Arc<AtomicU64>) -> Self {
        Lining {
            hold,
            ..Lining::default()
        }
    }

    /// `talker`, this side's video output, with its pictures due as much
    /// later as this side's sound is.
    pub(crate) fn sent(&self, mut talker: Talker) -> Talker {
        talker.transit += self.sent_lag.unwrap_or_default();
        talker
    }

    /// Follows the call at `since`: whether one is `in_call`, the lag
    /// this side's sound stamps leave out, and how long after it is due
    /// the call's sound plays here. The least delay to give the sound
    /// here, where it changes: to set, or none to clear.
    pub(crate) fn turn(
        &mut self,
        since: Duration,
        in_call: bool,
        unstamped: Option<Duration>,
        playout: Option<Duration>,
    ) -> Option<Option<Duration>> {
        if !in_call {
            self.since = None;
            self.sent_lag = None;
            self.hold.store(0, Ordering::Relaxed);
            let early = std::mem::take(&mut self.early);
            let least = self.lined.take().and_then(|lined| lined.sound_least);
            return (early || least.is_some()).then_some(None);
        }
        let started = *self.since.get_or_insert(since);
        if self.sent_lag.is_none() {
            self.sent_lag = unstamped;
        }
        if !self.early {
            self.early = true;
            return Some(Some(EARLY_LEAST));
        }
        if self.lined.is_some() || since < started + SETTLING {
            return None;
        }
        let lined = line_up(playout?);
        let held = u64::try_from(lined.pictures_held.as_nanos()).unwrap_or(u64::MAX);
        self.hold.store(held, Ordering::Relaxed);
        self.lined = Some(lined);
        eprintln!(
            "plaa: call lined up: its sound plays {:.1} ms after it is due here, its pictures \
             held {:.1} ms, its sound at least {:.1} ms after it is due, this side's own \
             pictures sent {:.1} ms later",
            playout.unwrap_or_default().as_secs_f64() * 1e3,
            lined.pictures_held.as_secs_f64() * 1e3,
            lined.sound_least.unwrap_or_default().as_secs_f64() * 1e3,
            self.sent_lag.unwrap_or_default().as_secs_f64() * 1e3,
        );
        lined.sound_least.map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_sooner_than_the_pictures_waits_for_them() {
        // A Mac's 28 ms: due at 12 ms and played at 40 ms after capture,
        // where the pictures show at 50 ms and a frame.
        let lined = line_up(Duration::from_millis(28));
        assert_eq!(lined.pictures_held, Duration::ZERO);
        let least = lined.sound_least.expect("the sound waits");
        assert_eq!(SOUND_TRANSIT + least, PICTURE_TRANSIT + SHOWING);
    }

    #[test]
    fn pictures_sooner_than_the_sound_are_held_back() {
        let lined = line_up(Duration::from_millis(80));
        assert_eq!(lined.sound_least, None);
        assert_eq!(
            PICTURE_TRANSIT + SHOWING + lined.pictures_held,
            SOUND_TRANSIT + Duration::from_millis(80)
        );
    }

    #[test]
    fn the_sound_waits_for_the_pictures_from_the_start_until_the_call_ends() {
        let hold = Arc::new(AtomicU64::new(0));
        let mut lining = Lining::new(hold.clone());
        let at = Duration::from_secs;
        let mac = Some(Duration::from_millis(28));
        // At once, the least that matches the pictures.
        assert_eq!(
            lining.turn(at(1), true, None, None),
            Some(Some(EARLY_LEAST))
        );
        assert_eq!(lining.turn(at(2), true, None, mac), None);
        // Settled at that least, it changes nothing more.
        assert_eq!(lining.turn(at(5), true, None, Some(EARLY_LEAST)), None);
        assert_eq!(hold.load(Ordering::Relaxed), 0);
        // A device slower than the pictures holds them back.
        let mut slow = Lining::new(hold.clone());
        assert_eq!(slow.turn(at(1), true, None, None), Some(Some(EARLY_LEAST)));
        let later = EARLY_LEAST + Duration::from_millis(10);
        assert_eq!(slow.turn(at(5), true, None, Some(later)), None);
        assert_eq!(hold.load(Ordering::Relaxed), 10_000_000);
        // Over, the least goes.
        assert_eq!(lining.turn(at(9), false, None, None), Some(None));
        assert_eq!(lining.turn(at(10), false, None, None), None);
    }

    #[test]
    fn sound_and_pictures_together_change_nothing() {
        let playout = PICTURE_TRANSIT + SHOWING - SOUND_TRANSIT;
        assert_eq!(
            line_up(playout),
            Lined {
                pictures_held: Duration::ZERO,
                sound_least: None,
            }
        );
    }
}

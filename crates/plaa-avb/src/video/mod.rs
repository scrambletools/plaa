//! Video from a talker on the network, IEEE 1722's Compressed Video
//! Format: H.264 and MJPEG put back together picture by picture, each
//! with the moment it is due, for a player to decode and show. On Linux
//! plaa listens to the stream itself: it reserves it on the port and
//! takes its frames from a socket of its own, with no entity of its own
//! to bind (`receive`, `crate::reservation`).

pub mod cvf;
pub mod h264;
pub mod jpeg;
#[cfg(target_os = "linux")]
pub(crate) mod receive;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

pub use cvf::{Codec, VideoFormat, video_format};

use crate::runtime::Input;

/// A picture as it came, coded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coded {
    pub codec: Codec,
    /// H.264's access unit in Annex B, or a whole JPEG.
    pub data: Vec<u8>,
    /// It needs no picture before it to decode.
    pub key: bool,
    /// When it is due on this computer's clock, by its presentation time
    /// on gPTP's; none where gPTP time is not kept here, when it shows as
    /// it comes.
    pub at: Option<Instant>,
}

/// How a stream plaa watches comes, counted from when it started.
#[derive(Debug, Default)]
pub struct Counts {
    /// Frames of the stream received.
    pub frames: AtomicU64,
    /// Frames missing, by their sequence numbers.
    pub lost: AtomicU64,
    /// Pictures put back together and handed on.
    pub pictures: AtomicU64,
    /// Pictures left out: they lost a frame, or followed one that did.
    pub dropped: AtomicU64,
    /// Pictures that came whole after they were due.
    pub late: AtomicU64,
    /// Pictures the player had no room for.
    pub skipped: AtomicU64,
}

impl Counts {
    pub fn read(&self) -> [u64; 6] {
        [
            &self.frames,
            &self.lost,
            &self.pictures,
            &self.dropped,
            &self.late,
            &self.skipped,
        ]
        .map(|count| count.load(Ordering::Relaxed))
    }
}

/// How plaa's watching of a talker's video stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchState {
    /// Looking for the stream's ID and address.
    Finding,
    /// Reserving the stream on the port, its talker yet to declare it.
    Reserving,
    /// Its frames come, as the talker declared it or not, and are taken
    /// as they come.
    Receiving,
    /// The stream cannot be reserved, as MSRP says why, with its failure
    /// code: plaa takes what comes to the port anyway.
    Failed(u8),
    /// It cannot be watched: why not.
    Blocked(String),
}

/// A talker's video stream plaa watches. Dropping it, or what [`open`]
/// gave, stops watching.
///
/// [`open`]: Watching::open
pub struct Watching {
    pub(crate) id: u64,
    pub(crate) pictures: Receiver<Coded>,
    pub(crate) counts: Arc<Counts>,
    pub(crate) inputs: Sender<Input>,
}

impl Watching {
    /// How the stream comes.
    pub fn counts(&self) -> Arc<Counts> {
        self.counts.clone()
    }

    /// Waits up to `timeout` for the next picture.
    pub fn next(&self, timeout: Duration) -> Option<Coded> {
        self.pictures.recv_timeout(timeout).ok()
    }

    /// The pictures one at a time, as a player pulls them: the next, or
    /// none in `timeout`.
    pub fn open(self) -> Box<dyn FnMut(Duration) -> Option<Coded> + Send> {
        Box::new(move |timeout| self.next(timeout))
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        let _ = self.inputs.send(Input::Unwatch(self.id));
    }
}

/// Where a 32-bit gPTP timestamp falls: the 64-bit time nearest `now`
/// whose low 32 bits are `timestamp`, as AVTP's timestamps wrap every 4.3
/// seconds.
pub fn unwrap_timestamp(timestamp: u32, now: i64) -> i64 {
    let low = now as u32;
    let ahead = i64::from(timestamp.wrapping_sub(low) as i32);
    now + ahead
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_unwrap_to_the_nearest_time() {
        let now = 0x0000_0012_ffff_ff00;
        // Just after the wrap, and just before now.
        assert_eq!(unwrap_timestamp(0x0000_0100, now), 0x0000_0013_0000_0100);
        assert_eq!(unwrap_timestamp(0xffff_fe00, now), 0x0000_0012_ffff_fe00);
        let now = 0x0000_0013_0000_0010;
        assert_eq!(unwrap_timestamp(0xffff_fff0, now), 0x0000_0012_ffff_fff0);
    }
}

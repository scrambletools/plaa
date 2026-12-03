//! plaa sending a camera on the network, on Linux. avb-endpointd's video
//! output on this computer's entity offers the formats the camera codes
//! its pictures in, as found when the setting turns on or the camera
//! changes: H.264, and MJPEG where its JPEGs can go out as they are.
//! While a controller connects the output to a listener, plaa opens the
//! camera in the format the output sends and hands each picture,
//! untouched, to plaa-avb to send.

use std::sync::mpsc;
use std::time::Duration;

use iced::Task;
use plaa_avb::video::send::{Picture, Sending, mjpeg_format_of};
use plaa_avb::video::{Codec, cvf};
use plaa_avb::{StreamFormat, VideoOutput};
use plaa_media::capture::Camera;
use plaa_media::coded::{self, CodedCamera, Coding, Mode};

use super::assistant::on_thread;
use super::{Message, Plaa};
use crate::settings_view::SettingsMessage;

/// The size H.264 goes out at where the camera codes it so, its format
/// naming none: the size closest below it otherwise.
const H264_SIZE: (u32, u32) = (1920, 1080);
/// The most pictures a second sent.
const MOST_RATE: u32 = 30;
/// The JPEGs looked at to find whether the camera's MJPEG can go out as
/// it is, and how long each may take to come.
const LOOKED_AT: usize = 5;
const JPEG_WAIT: Duration = Duration::from_secs(2);

/// A camera being sent. The camera closes before the sending stops.
pub(crate) struct VideoSending {
    format: StreamFormat,
    camera: CodedCamera,
    sending: Sending,
}

impl Drop for VideoSending {
    fn drop(&mut self) {
        let [pictures, frames, dropped, late, failed] = self.sending.counts().read();
        let why = self
            .camera
            .ended_because()
            .map(|why| format!(", {why}"))
            .unwrap_or_default();
        eprintln!(
            "plaa: sent {pictures} pictures in {frames} frames, \
             {dropped} dropped, {late} late, {failed} frames failed{why}"
        );
    }
}

impl Plaa {
    /// The camera plaa sends: the one Settings name, or the first there
    /// is.
    fn sent_camera(&self) -> Option<Camera> {
        let cameras = plaa_media::capture::cameras();
        let named = self
            .settings
            .avb_camera
            .as_ref()
            .and_then(|id| cameras.iter().find(|camera| &camera.id == id));
        named.or(cameras.first()).cloned()
    }

    /// Finds the formats the camera sends as it codes them, for the
    /// daemon's video output to offer, as sending a camera turns on or
    /// the camera changes; turned off, the output goes.
    pub(crate) fn offer_camera(&mut self) -> Task<Message> {
        self.video_sending = None;
        if !self.settings.avb_video_output {
            self.offer_daemon(false, VideoOutput::Off);
            return Task::none();
        }
        let Some(camera) = self.sent_camera() else {
            return Task::none();
        };
        Task::perform(on_thread(move || camera_formats(&camera)), |found| {
            Message::Settings(SettingsMessage::CameraFormats(found.unwrap_or_default()))
        })
    }

    /// The formats the camera was found to send: the output offers them.
    pub(crate) fn camera_formats_found(&mut self, formats: Vec<StreamFormat>) {
        if !self.settings.avb_video_output {
            return;
        }
        if formats.is_empty() {
            eprintln!("plaa: the camera codes no pictures that can be sent as they are");
            return;
        }
        self.offer_daemon(false, VideoOutput::Offer(formats));
    }

    /// Sends the camera while a controller connects this computer's
    /// video output to a listener, in the format it chose, and stops as
    /// the last listener goes.
    pub(crate) fn follow_sending(&mut self) {
        let wanted = self
            .settings
            .avb_video_output
            .then_some(self.avb_snapshot.video_output.as_ref())
            .flatten()
            .filter(|talker| talker.listeners > 0)
            .map(|talker| talker.format);
        let Some(format) = wanted else {
            self.video_sending = None;
            return;
        };
        if self
            .video_sending
            .as_ref()
            .is_some_and(|sending| sending.format == format)
        {
            return;
        }
        self.video_sending = None;
        let (Some(network), Some(camera)) = (&self.avb, self.sent_camera()) else {
            return;
        };
        let Some(mode) = mode_for(format, &coded::modes(&camera)) else {
            eprintln!("plaa: {} does not code {format:?}", camera.name);
            return;
        };
        let sending = match network.send_video() {
            Ok(sending) => sending,
            Err(error) => {
                eprintln!("plaa: could not send video: {error}");
                return;
            }
        };
        let sink = sending.sink();
        let opened = CodedCamera::open(&camera, mode, move |data, at| {
            sink.send(Picture::new(data, at));
        });
        match opened {
            Ok(opened) => {
                eprintln!(
                    "plaa: sending {} as {:?} at {}x{}, {} a second",
                    camera.name, mode.coding, mode.width, mode.height, mode.rate
                );
                self.video_sending = Some(VideoSending {
                    format,
                    camera: opened,
                    sending,
                });
            }
            Err(error) => eprintln!("plaa: could not open {} to send it: {error}", camera.name),
        }
    }
}

/// Whether RFC 2435 can name a size of this many pixels.
fn fits(pixels: u32) -> bool {
    pixels > 0 && pixels.is_multiple_of(8) && pixels <= 2040
}

/// The formats `camera` sends as it codes them: H.264 first, where it
/// codes it, then MJPEG at each size RFC 2435 carries, largest first,
/// where its JPEGs can go out as they are.
fn camera_formats(camera: &Camera) -> Vec<StreamFormat> {
    let modes = coded::modes(camera);
    let mut formats = Vec::new();
    if modes.iter().any(|mode| mode.coding == Coding::H264) {
        formats.push(cvf::h264_format());
    }
    let mut mjpeg: Vec<Mode> = modes
        .iter()
        .filter(|mode| mode.coding == Coding::Mjpeg && fits(mode.width) && fits(mode.height))
        .copied()
        .collect();
    mjpeg.sort_by_key(|mode| std::cmp::Reverse(mode.width * mode.height));
    mjpeg.dedup_by_key(|mode| (mode.width, mode.height));
    if let Some(kind) = mjpeg.first().and_then(|mode| jpeg_kind(camera, *mode)) {
        formats.extend(
            mjpeg
                .iter()
                .map(|mode| cvf::mjpeg_format(kind, mode.width, mode.height)),
        );
    }
    formats
}

/// RFC 2435's type of the JPEGs `camera` codes in `mode`, 0 for 4:2:2 or
/// 1 for 4:2:0, where each of the first few can go out as it is.
fn jpeg_kind(camera: &Camera, mode: Mode) -> Option<u8> {
    let (sender, taken) = mpsc::sync_channel(LOOKED_AT);
    let mode = Mode {
        rate: mode.rate.min(MOST_RATE),
        ..mode
    };
    let _opened = CodedCamera::open(camera, mode, move |jpeg, _| {
        let _ = sender.try_send(jpeg);
    })
    .ok()?;
    let mut kind = None;
    for _ in 0..LOOKED_AT {
        let jpeg = taken.recv_timeout(JPEG_WAIT).ok()?;
        let format = mjpeg_format_of(&jpeg)?;
        if format != cvf::mjpeg_format(mjpeg_kind(format), mode.width, mode.height) {
            return None;
        }
        if kind.is_some_and(|kind| kind != mjpeg_kind(format)) {
            return None;
        }
        kind = Some(mjpeg_kind(format));
    }
    kind
}

/// An MJPEG format's RFC 2435 type, its sixth octet.
fn mjpeg_kind(format: StreamFormat) -> u8 {
    format.0.to_be_bytes()[5]
}

/// The mode the camera codes `format` in: MJPEG at its size, or H.264 at
/// [`H264_SIZE`] or the largest below it, or else the smallest; at most
/// [`MOST_RATE`] pictures a second.
fn mode_for(format: StreamFormat, modes: &[Mode]) -> Option<Mode> {
    let video = plaa_avb::video_format(format)?;
    let chosen = match (video.codec, video.size) {
        (Codec::Mjpeg, Some(size)) => modes
            .iter()
            .find(|mode| mode.coding == Coding::Mjpeg && (mode.width, mode.height) == size)
            .copied(),
        (Codec::H264, _) => {
            let h264 = || modes.iter().filter(|mode| mode.coding == Coding::H264);
            let area = |mode: &Mode| mode.width * mode.height;
            let most = H264_SIZE.0 * H264_SIZE.1;
            h264()
                .find(|mode| (mode.width, mode.height) == H264_SIZE)
                .or_else(|| {
                    h264()
                        .filter(|mode| area(mode) <= most)
                        .max_by_key(|mode| area(mode))
                })
                .or_else(|| h264().min_by_key(|mode| area(mode)))
                .copied()
        }
        _ => None,
    }?;
    Some(Mode {
        rate: chosen.rate.min(MOST_RATE),
        ..chosen
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(coding: Coding, width: u32, height: u32, rate: u32) -> Mode {
        Mode {
            coding,
            width,
            height,
            rate,
        }
    }

    #[test]
    fn h264_goes_at_1080p_or_the_largest_below() {
        let modes = [
            mode(Coding::H264, 2560, 1440, 30),
            mode(Coding::H264, 1920, 1080, 60),
            mode(Coding::H264, 1280, 720, 30),
            mode(Coding::Mjpeg, 1920, 1080, 30),
        ];
        assert_eq!(
            mode_for(cvf::h264_format(), &modes),
            Some(mode(Coding::H264, 1920, 1080, 30))
        );
        assert_eq!(
            mode_for(cvf::h264_format(), &[modes[0], modes[2]]),
            Some(mode(Coding::H264, 1280, 720, 30))
        );
        assert_eq!(
            mode_for(cvf::h264_format(), &[modes[0]]),
            Some(mode(Coding::H264, 2560, 1440, 30))
        );
    }

    #[test]
    fn mjpeg_goes_at_its_formats_size() {
        let modes = [
            mode(Coding::Mjpeg, 1920, 1080, 30),
            mode(Coding::Mjpeg, 1280, 720, 30),
        ];
        assert_eq!(
            mode_for(cvf::mjpeg_format(1, 1280, 720), &modes),
            Some(modes[1])
        );
        assert_eq!(mode_for(cvf::mjpeg_format(1, 640, 480), &modes), None);
        assert_eq!(mjpeg_kind(cvf::mjpeg_format(1, 1280, 720)), 1);
        assert_eq!(mjpeg_kind(cvf::mjpeg_format(0, 1280, 720)), 0);
    }

    #[test]
    fn sizes_rfc_2435_names() {
        assert!(fits(1920));
        assert!(fits(1080));
        assert!(fits(2040));
        assert!(!fits(2560));
        assert!(!fits(1084));
    }
}

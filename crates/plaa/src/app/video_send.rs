//! plaa sending a camera on the network, on Linux. avb-endpointd's video
//! output on this computer's entity offers the formats the camera codes
//! its pictures in, as found when the setting turns on or the camera
//! changes: H.264, and MJPEG where its JPEGs can go out as they are.
//! While a controller connects the output to a listener, plaa opens the
//! camera in the format the output sends and hands each picture,
//! untouched, to plaa-avb to send. A call sends the camera the same way,
//! while the other side takes it and the camera is on, and shows each
//! picture in the call's window too. In a call, the camera's own H.264
//! goes out as it is only where it meets the Basic Video Profile,
//! Constrained Baseline at level 4.0 or lower: else plaa codes H.264
//! itself in its place. Outside a call it goes out as it is.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use iced::Task;
use plaa_avb::video::send::{Picture, Sending, mjpeg_format_of};
use plaa_avb::video::{Codec, cvf};
use plaa_avb::{StreamFormat, VideoOutput};
use plaa_media::coded::{self, CodedCamera, Coding, EncodedCamera, Mode};
use plaa_media::h264;
use plaa_media::{LiveCodec, LiveItem, LivePicture};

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
/// How long the camera's H.264 may take to bring its sequence parameter
/// set, which comes with each key picture.
const SPS_WAIT: Duration = Duration::from_secs(3);

/// The size, rate and bits a second of the H.264 plaa codes itself, for a
/// camera that codes none that can go out as it is.
const CODED_HERE: ((u32, u32), u32, usize) = ((1280, 720), 30, 4_000_000);

/// Where the pictures sent come from: the camera's own coding, or plaa's.
enum Camera {
    Coded(CodedCamera),
    Encoded(EncodedCamera),
}

impl Camera {
    fn ended_because(&self) -> Option<String> {
        match self {
            Camera::Coded(camera) => camera.ended_because(),
            Camera::Encoded(camera) => camera.ended_because(),
        }
    }
}

/// A camera being sent. The camera closes before the sending stops.
pub(crate) struct VideoSending {
    format: StreamFormat,
    /// Whether the camera's own H.264 may go out as it is.
    own_h264: bool,
    camera: Camera,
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
    /// The camera plaa sends: the one General names, or the first there
    /// is.
    fn sent_camera(&self) -> Option<plaa_media::capture::Camera> {
        let cameras = plaa_media::capture::cameras();
        let named = self
            .settings
            .camera
            .as_ref()
            .and_then(|id| cameras.iter().find(|camera| &camera.id == id));
        named.or(cameras.first()).cloned()
    }

    /// Finds the formats the camera sends as it codes them, for the
    /// daemon's video output to offer, as sending a camera turns on or
    /// the camera changes; turned off, the output goes.
    pub(crate) fn offer_camera(&mut self) -> Task<Message> {
        self.video_sending = None;
        if !self.settings.avb_video_output && !self.settings.avb_calls {
            self.offer_daemon(false, VideoOutput::Off);
            return Task::none();
        }
        let Some(camera) = self.sent_camera() else {
            return Task::none();
        };
        Task::perform(on_thread(move || camera_formats(&camera)), |found| {
            let (formats, own_h264) = found.unwrap_or_default();
            Message::Settings(SettingsMessage::CameraFormats(formats, own_h264))
        })
    }

    /// With calls on, offers the camera on this computer's video output
    /// where avb-endpointd's settings have none yet, as at the first start
    /// with calls on, so a call can send it.
    pub(crate) fn offer_call_camera(&mut self) -> Task<Message> {
        #[cfg(target_os = "linux")]
        if self.settings.avb_calls
            && !self.settings.avb_video_output
            && let Some(interface) = &self.settings.avb_interface
            && !plaa_avb::daemon_has_video_output(interface)
        {
            return self.offer_camera();
        }
        Task::none()
    }

    /// The formats the camera was found to send, which the output offers,
    /// and whether its own H.264 meets the Basic Video Profile.
    pub(crate) fn camera_formats_found(&mut self, formats: Vec<StreamFormat>, own_h264: bool) {
        self.camera_h264_conforms = own_h264;
        if !self.settings.avb_video_output && !self.settings.avb_calls {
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
        // In a call, the camera's own switch; else Settings'.
        let camera_on = if self.in_call() {
            !self.call_camera_off
        } else {
            self.settings.avb_video_output
        };
        let wanted = camera_on
            .then_some(self.avb_snapshot.video_output.as_ref())
            .flatten()
            .filter(|talker| talker.listeners > 0)
            .map(|talker| talker.format);
        let Some(format) = wanted else {
            self.video_sending = None;
            return;
        };
        let own_h264 = own_h264_goes(format, self.camera_h264_conforms, self.in_call());
        if self
            .video_sending
            .as_ref()
            .is_some_and(|sending| sending.format == format && sending.own_h264 == own_h264)
        {
            return;
        }
        self.video_sending = None;
        let (Some(network), Some(camera)) = (&self.avb, self.sent_camera()) else {
            return;
        };
        // The camera's own coding where it has the format and it may go
        // out, else plaa's H.264.
        let modes: Vec<Mode> = coded::modes(&camera)
            .into_iter()
            .filter(|mode| mode.coding != Coding::H264 || own_h264)
            .collect();
        let mode = mode_for(format, &modes);
        if mode.is_none() && format != cvf::h264_format() {
            eprintln!("plaa: {} does not code {format:?}", camera.name);
            return;
        }
        let sending = match network.send_video() {
            Ok(sending) => sending,
            Err(error) => {
                eprintln!("plaa: could not send video: {error}");
                return;
            }
        };
        let sink = sending.sink();
        let previews = self.call_previews();
        let codec = match mode.map(|mode| mode.coding) {
            Some(Coding::Mjpeg) => LiveCodec::Mjpeg,
            Some(Coding::H264) | None => LiveCodec::H264,
        };
        // The camera shows its own pictures as it takes them, where it
        // can, in place of those it sends.
        let shows = Arc::new(AtomicBool::new(false));
        let picture = {
            let (previews, shows) = (previews.clone(), shows.clone());
            move |data: Vec<u8>, at| {
                // This side's own picture, where a call's window shows it;
                // one that falls behind misses some.
                if !shows.load(Ordering::Relaxed) {
                    let key = codec == LiveCodec::Mjpeg || h264_key(&data);
                    let _ = previews.try_send(LiveItem::Coded(LivePicture {
                        codec,
                        data: data.clone(),
                        key,
                        at: None,
                    }));
                }
                sink.send(Picture::new(data, at));
            }
        };
        let shown = move |frame| {
            shows.store(true, Ordering::Relaxed);
            let _ = previews.try_send(LiveItem::Ready(frame));
        };
        let opened = match mode {
            Some(mode) => CodedCamera::open(&camera, mode, picture).map(|opened| {
                eprintln!(
                    "plaa: sending {} as {:?} at {}x{}, {} a second",
                    camera.name, mode.coding, mode.width, mode.height, mode.rate
                );
                Camera::Coded(opened)
            }),
            None => {
                let (size, rate, bits) = CODED_HERE;
                EncodedCamera::open_showing(&camera, size, rate, bits, picture, shown).map(
                    |opened| {
                        eprintln!(
                            "plaa: sending {} coded here as H.264 at {}x{}, {rate} a second",
                            camera.name, size.0, size.1
                        );
                        Camera::Encoded(opened)
                    },
                )
            }
        };
        match opened {
            Ok(camera) => {
                self.video_sending = Some(VideoSending {
                    format,
                    own_h264,
                    camera,
                    sending,
                });
            }
            Err(error) => eprintln!("plaa: could not open {} to send it: {error}", camera.name),
        }
    }
}

/// Whether the camera's own H.264 goes out as it is in `format`: outside a
/// call, or in one where it meets the Basic Video Profile, as `conforms`
/// says.
fn own_h264_goes(format: StreamFormat, conforms: bool, in_call: bool) -> bool {
    format == cvf::h264_format() && (conforms || !in_call)
}

/// Whether an H.264 access unit in Annex B holds an IDR picture, or the
/// parameter sets that come before one.
fn h264_key(data: &[u8]) -> bool {
    data.windows(4)
        .any(|window| window[..3] == [0, 0, 1] && matches!(window[3] & 0x1f, 5 | 7))
}

/// Whether RFC 2435 can name a size of this many pixels.
fn fits(pixels: u32) -> bool {
    pixels > 0 && pixels.is_multiple_of(8) && pixels <= 2040
}

/// The formats `camera` sends: H.264 first, where it codes it, then MJPEG
/// at each size RFC 2435 carries, largest first, where its JPEGs can go
/// out as they are; with whether its own H.264 meets the Basic Video
/// Profile, to go out as it is. Where it does not, plaa codes H.264 itself
/// in its place.
fn camera_formats(camera: &plaa_media::capture::Camera) -> (Vec<StreamFormat>, bool) {
    let modes = coded::modes(camera);
    let mut formats = Vec::new();
    let h264 = mode_for(cvf::h264_format(), &modes);
    if h264.is_some() {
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
    // Nothing goes out as the camera codes it: plaa codes H.264 itself.
    if formats.is_empty() {
        formats.push(cvf::h264_format());
    }
    let own_h264 = h264.is_some_and(|mode| match camera_sps(camera, mode) {
        Some(sps) if sps.basic_video() => true,
        Some(sps) => {
            eprintln!(
                "plaa: {} codes H.264 in profile {} at level {}, not the Basic \
                 Video Profile's Constrained Baseline at 4.0 or lower: plaa codes \
                 H.264 itself in its place",
                camera.name, sps.profile, sps.level
            );
            false
        }
        None => {
            eprintln!("plaa: {} sent no H.264 parameters to check", camera.name);
            false
        }
    });
    (formats, own_h264)
}

/// The profile and level of the H.264 `camera` codes in `mode`, as the
/// first sequence parameter set it sends gives them.
fn camera_sps(camera: &plaa_media::capture::Camera, mode: Mode) -> Option<h264::Sps> {
    let (sender, taken) = mpsc::sync_channel(LOOKED_AT);
    let mode = Mode {
        rate: mode.rate.min(MOST_RATE),
        ..mode
    };
    let _opened = CodedCamera::open(camera, mode, move |unit, _| {
        let _ = sender.try_send(unit);
    })
    .ok()?;
    let until = Instant::now() + SPS_WAIT;
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        let unit = taken.recv_timeout(left).ok()?;
        if let Some(sps) = h264::sps(&unit) {
            return Some(sps);
        }
    }
    None
}

/// RFC 2435's type of the JPEGs `camera` codes in `mode`, 0 for 4:2:2 or
/// 1 for 4:2:0, where each of the first few can go out as it is.
fn jpeg_kind(camera: &plaa_media::capture::Camera, mode: Mode) -> Option<u8> {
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

    #[test]
    fn idr_pictures_and_parameter_sets_are_keys() {
        assert!(h264_key(&[0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3]));
        assert!(h264_key(&[0, 0, 1, 0x65, 9, 9]));
        assert!(!h264_key(&[0, 0, 0, 1, 0x41, 9, 9, 9]));
    }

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
    fn the_cameras_h264_goes_as_it_is_where_it_meets_the_profile() {
        let h264 = cvf::h264_format();
        assert!(own_h264_goes(h264, true, true));
        assert!(own_h264_goes(h264, true, false));
        assert!(!own_h264_goes(h264, false, true));
        assert!(own_h264_goes(h264, false, false));
        let mjpeg = cvf::mjpeg_format(1, 1280, 720);
        assert!(!own_h264_goes(mjpeg, true, true));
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

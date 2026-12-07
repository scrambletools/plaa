//! plaa sending a camera on the network, on Linux. avb-endpointd's video
//! output on this computer's entity offers the formats the camera codes
//! its pictures in, as found when the setting turns on or the camera
//! changes: H.264, and MJPEG where its JPEGs can go out as they are,
//! with MJPEG at 720p that plaa codes itself where the camera's own does
//! not go out at that size, as every call endpoint takes it.
//! While a controller connects the output to a listener, plaa opens the
//! camera in the format the output sends and hands each picture,
//! untouched, to plaa-avb to send. A call sends the camera the same way,
//! while the other side takes it and the camera is on, and shows each
//! picture in the call's window too. In a call, the camera's own H.264
//! goes out as it is only where it meets the Basic Video Profile,
//! Constrained Baseline at level 4.0 or lower: else plaa codes H.264
//! itself in its place. Outside a call it goes out as it is. Where the
//! camera does not code the format chosen, plaa codes it.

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

/// The size and bits a second of the H.264 plaa codes itself, at
/// [`MOST_RATE`] pictures a second.
const H264_HERE: ((u32, u32), usize) = ((1280, 720), 4_000_000);
/// The MJPEG plaa offers to code itself where the camera's own does not
/// go out at its size: 720p, which every call endpoint takes (Basic Video
/// Profile), with its bits a second at [`MOST_RATE`] pictures a second,
/// about 83 kB a picture; another size has bits for its area.
const MJPEG_HERE: ((u32, u32), usize) = ((1280, 720), 20_000_000);
/// The RFC 2435 type of the JPEGs plaa codes: 1, 4:2:0.
const MJPEG_HERE_KIND: u8 = 1;

/// What of the camera's own coding may go out as it is, as found when it
/// was offered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CameraOwn {
    /// Whether its H.264 meets the Basic Video Profile.
    pub(crate) h264: bool,
    /// The RFC 2435 type of its JPEGs, where they go out as they are.
    pub(crate) mjpeg: Option<u8>,
}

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
            let (formats, own) = found.unwrap_or_default();
            Message::Settings(SettingsMessage::CameraFormats(formats, own))
        })
    }

    /// With calls or sending a camera on, offers the camera on this
    /// computer's video output where avb-endpointd's settings have none,
    /// as at the first start with either on, or once the daemon's settings
    /// were put back without it, so the camera can go out.
    pub(crate) fn offer_missing_camera(&mut self) -> Task<Message> {
        #[cfg(target_os = "linux")]
        if (self.settings.avb_calls || self.settings.avb_video_output)
            && let Some(interface) = &self.settings.avb_interface
            && !plaa_avb::daemon_has_video_output(interface)
        {
            return self.offer_camera();
        }
        Task::none()
    }

    /// The formats the camera was found to send, which the output offers,
    /// and what of its own coding may go out as it is.
    pub(crate) fn camera_formats_found(&mut self, formats: Vec<StreamFormat>, own: CameraOwn) {
        self.camera_own = own;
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
        let own = self.camera_own;
        let own_h264 = own_h264_goes(format, own.h264, self.in_call());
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
        // out, else plaa's.
        let modes: Vec<Mode> = coded::modes(&camera)
            .into_iter()
            .filter(|mode| match mode.coding {
                Coding::H264 => own_h264,
                Coding::Mjpeg => own.mjpeg == Some(mjpeg_kind(format)),
            })
            .collect();
        let mode = mode_for(format, &modes);
        let here = coded_here(format);
        let coding = match (mode, here) {
            (Some(mode), _) => mode.coding,
            (None, Some((coding, ..))) => coding,
            (None, None) => {
                eprintln!("plaa: {} does not code {format:?}", camera.name);
                return;
            }
        };
        let sending = match network.send_video() {
            Ok(sending) => sending,
            Err(error) => {
                eprintln!("plaa: could not send video: {error}");
                return;
            }
        };
        let sink = sending.sink();
        let previews = self.call_previews();
        let codec = match coding {
            Coding::Mjpeg => LiveCodec::Mjpeg,
            Coding::H264 => LiveCodec::H264,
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
        let opened = match (mode, here) {
            (Some(mode), _) => CodedCamera::open(&camera, mode, picture).map(|opened| {
                eprintln!(
                    "plaa: sending {} as {:?} at {}x{}, {} a second",
                    camera.name, mode.coding, mode.width, mode.height, mode.rate
                );
                Camera::Coded(opened)
            }),
            (None, Some((coding, size, bits))) => {
                let rate = MOST_RATE;
                EncodedCamera::open_showing(&camera, coding, size, rate, bits, picture, shown).map(
                    |opened| {
                        eprintln!(
                            "plaa: sending {} coded here as {coding:?} at {}x{}, {rate} a second",
                            camera.name, size.0, size.1
                        );
                        Camera::Encoded(opened)
                    },
                )
            }
            (None, None) => return,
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

/// How plaa codes `format` itself where the camera does not: H.264 at
/// [`H264_HERE`], or MJPEG of its type at its size, with bits a second for
/// its area; none for another type.
fn coded_here(format: StreamFormat) -> Option<(Coding, (u32, u32), usize)> {
    let video = plaa_avb::video_format(format)?;
    match (video.codec, video.size) {
        (Codec::H264, _) => Some((Coding::H264, H264_HERE.0, H264_HERE.1)),
        (Codec::Mjpeg, Some(size)) if mjpeg_kind(format) == MJPEG_HERE_KIND => {
            let ((width, height), bits) = MJPEG_HERE;
            let area = |(width, height): (u32, u32)| u64::from(width) * u64::from(height);
            let bits = u64::try_from(bits).ok()? * area(size) / area((width, height));
            Some((Coding::Mjpeg, size, usize::try_from(bits).ok()?))
        }
        _ => None,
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

/// The formats `camera` sends, as [`offered`] has them, with what of its
/// own coding may go out as it is: its JPEGs where each of the first few
/// can, and its H.264 where it meets the Basic Video Profile. Where its
/// H.264 does not, plaa codes H.264 itself in its place in a call.
fn camera_formats(camera: &plaa_media::capture::Camera) -> (Vec<StreamFormat>, CameraOwn) {
    let modes = coded::modes(camera);
    let h264 = mode_for(cvf::h264_format(), &modes);
    let mut mjpeg: Vec<Mode> = modes
        .iter()
        .filter(|mode| mode.coding == Coding::Mjpeg && fits(mode.width) && fits(mode.height))
        .copied()
        .collect();
    mjpeg.sort_by_key(|mode| std::cmp::Reverse(mode.width * mode.height));
    mjpeg.dedup_by_key(|mode| (mode.width, mode.height));
    let kind = mjpeg.first().and_then(|mode| jpeg_kind(camera, *mode));
    let sizes: Vec<(u32, u32)> = mjpeg.iter().map(|mode| (mode.width, mode.height)).collect();
    let formats = offered(h264.is_some(), kind, &sizes);
    let own_h264 = h264.is_some_and(|mode| match camera_sps(camera, mode) {
        Some(sps) if sps.basic_video() => true,
        Some(sps) => {
            eprintln!(
                "plaa: {} codes H.264 in profile {} at level {}, not the Basic \
                 Video Profile's Constrained Baseline at 4.0 or lower: in a call, \
                 plaa codes H.264 itself in its place",
                camera.name, sps.profile, sps.level
            );
            false
        }
        None => {
            eprintln!("plaa: {} sent no H.264 parameters to check", camera.name);
            false
        }
    });
    (
        formats,
        CameraOwn {
            h264: own_h264,
            mjpeg: kind,
        },
    )
}

/// The formats offered for a camera that codes H.264 or not, and MJPEG at
/// `sizes`, largest first, whose JPEGs go out as they are in RFC 2435's
/// type `kind`, if they do: H.264 first, the camera's own, or else plaa's
/// where nothing goes out as the camera codes it; then MJPEG at each size,
/// with [`MJPEG_HERE`]'s 720p that plaa codes where the camera's own does
/// not go out at it.
fn offered(h264: bool, kind: Option<u8>, sizes: &[(u32, u32)]) -> Vec<StreamFormat> {
    let mut mjpeg: Vec<(u8, (u32, u32))> = kind
        .map(|kind| sizes.iter().map(|&size| (kind, size)).collect())
        .unwrap_or_default();
    if !mjpeg.iter().any(|&(_, size)| size == MJPEG_HERE.0) {
        mjpeg.push((MJPEG_HERE_KIND, MJPEG_HERE.0));
        mjpeg.sort_by_key(|&(_, (width, height))| std::cmp::Reverse(width * height));
    }
    let mut formats = Vec::new();
    if h264 || kind.is_none() {
        formats.push(cvf::h264_format());
    }
    formats.extend(
        mjpeg
            .into_iter()
            .map(|(kind, (width, height))| cvf::mjpeg_format(kind, width, height)),
    );
    formats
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
    fn mjpeg_at_720p_is_always_offered() {
        let h264 = cvf::h264_format();
        let mjpeg = cvf::mjpeg_format;
        // A camera coding both, as the Anker C200.
        assert_eq!(
            offered(true, Some(1), &[(1920, 1080), (1280, 720)]),
            [h264, mjpeg(1, 1920, 1080), mjpeg(1, 1280, 720)]
        );
        // One giving raw pictures alone: plaa codes both.
        assert_eq!(offered(false, None, &[]), [h264, mjpeg(1, 1280, 720)]);
        // MJPEG with no 720p: plaa's in its place among the sizes.
        assert_eq!(
            offered(false, Some(0), &[(1920, 1080), (640, 480)]),
            [
                mjpeg(0, 1920, 1080),
                mjpeg(1, 1280, 720),
                mjpeg(0, 640, 480)
            ]
        );
        // MJPEG that cannot go out as it is.
        assert_eq!(
            offered(false, None, &[(1280, 720)]),
            [h264, mjpeg(1, 1280, 720)]
        );
    }

    #[test]
    fn plaa_codes_h264_and_its_own_type_of_mjpeg() {
        assert_eq!(
            coded_here(cvf::h264_format()),
            Some((Coding::H264, (1280, 720), 4_000_000))
        );
        assert_eq!(
            coded_here(cvf::mjpeg_format(1, 1280, 720)),
            Some((Coding::Mjpeg, (1280, 720), 20_000_000))
        );
        assert_eq!(
            coded_here(cvf::mjpeg_format(1, 1920, 1080)),
            Some((Coding::Mjpeg, (1920, 1080), 45_000_000))
        );
        assert_eq!(coded_here(cvf::mjpeg_format(0, 1280, 720)), None);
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

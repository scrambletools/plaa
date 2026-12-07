//! plaa on an AVB network: a controller that finds the talkers and
//! listeners there and connects them, and a talker sending what plaa
//! plays once a listener is ready for it, from an entity another program
//! runs, which plaa plays into as any app can: on Linux this computer's
//! default entity, which avb-endpointd runs with every other entity on
//! the computer (`daemon`), whose first stream output sends what plays
//! into its playback device and whose first stream input plays what a
//! controller binds it to from its recording device; on a Mac the Mac's
//! own entity, which macOS runs (`host`). On Linux plaa also watches the
//! talkers' video, IEEE 1722's compressed video, H.264 and MJPEG, which
//! it reserves and takes itself (`video`, `watch`), through avb-stream's
//! `cvf` and `reservation`. With calls on, plaa also finds the other plaa
//! computers that take calls and rings them, or is rung (`call`).
//!
//! One thread runs the controller on the interface: frames from a raw
//! socket, and the controller's state machine from atdecc.

pub mod call;
#[cfg(target_os = "macos")]
mod call_sound;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod call_sync;
#[cfg(target_os = "linux")]
mod daemon;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod feed;
#[cfg(target_os = "macos")]
mod host;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod mic_check;
// The entity is a Mac's; its tests run on Linux too, which has avb-mrp.
#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
mod own;
mod runtime;
mod sound;
#[cfg(target_os = "macos")]
pub mod timesync;
pub mod video;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod watch;

#[cfg(target_os = "linux")]
pub use daemon::{
    Wake, configure as configure_daemon, enable as enable_daemon,
    has_video_output as daemon_has_video_output,
};

use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

pub use atdecc::aem::{StreamInfo, StreamInfoFlags, StreamInputCounters};
pub use atdecc::stream_format::StreamFormat;
pub use atdecc::{EntityId, MacAddress};
pub use call::{Call, Callable, Ended, Media, Phase, Rung};
pub use sound::Sound;
pub use video::{Codec, Coded, Counts, VideoFormat, WatchState, Watching, video_format};

use runtime::Input;

/// What to run on which interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub interface: String,
    /// Send what plaa plays, from this computer's entity.
    pub talker: bool,
    /// On Linux, count this computer's entity in avb-endpointd as plaa's
    /// own while not sending, so the video a controller connects its video
    /// input to can be shown.
    pub video_input: bool,
    /// On Linux, follow avb-endpointd's video output on this computer's
    /// entity, which plaa sends a camera on, and count the entity as
    /// plaa's own while not sending.
    pub video_output: bool,
    /// Take and make calls, as this name: other plaa computers list this
    /// one by it, and see it when it rings them.
    pub call_name: Option<String>,
    /// On Linux, whether plaa holds the name on the session bus that
    /// avb-endpointd wakes it by for calls. The daemon silences a call's
    /// sound once nobody holds the name, or the bus does not say; plaa has
    /// it heard again only while it holds the name.
    pub holds_wake_name: bool,
}

/// The video output plaa asks avb-endpointd to give this computer's
/// entity, on Linux, for plaa to send a camera on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoOutput {
    /// What the daemon's settings say already.
    Keep,
    /// One offering these formats, the first current: those the camera
    /// sends as it codes them.
    Offer(Vec<StreamFormat>),
    /// None.
    Off,
}

/// Whether plaa asks avb-endpointd to take calls for it on this
/// computer's entity, on Linux: to say it takes them, and to wake plaa,
/// by its name on the session bus, as one rings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallOffer {
    /// What the daemon's settings say already.
    Keep,
    /// Calls taken as `name`, a ring waking `wake` (`dbus:` and a name).
    Offer { name: String, wake: String },
    /// None.
    Off,
}

/// A stream output or input of an entity on the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream {
    pub index: u16,
    pub name: String,
    pub format: StreamFormat,
    /// The formats it can take.
    pub formats: Vec<StreamFormat>,
    /// For an input, the talker's output it is bound to.
    pub bound: Option<(EntityId, u16)>,
    /// What the entity last said the stream is doing, once read.
    pub info: Option<StreamInfo>,
    /// For an input, how it has taken its streams, once read.
    pub counters: Option<StreamInputCounters>,
}

/// An entity on the network, as the controller read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub id: EntityId,
    pub name: String,
    /// plaa's own.
    pub own: bool,
    /// On this computer, as triib's entities are.
    pub here: bool,
    /// Sends video only in a call, as plaa's own entity on a Mac does:
    /// outside one, it has none to watch.
    pub video_in_calls: bool,
    /// Under another gPTP grandmaster than plaa's entity, so keeping
    /// another time: no stream passes between them.
    pub apart: bool,
    /// Its stream outputs and inputs, audio and video, media clocks left
    /// out.
    pub outputs: Vec<Stream>,
    pub inputs: Vec<Stream>,
}

/// How plaa's own talker stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum TalkerState {
    #[default]
    Off,
    /// The entity cannot run on this interface, for this reason.
    Blocked(String),
    /// Advertised, and waiting for its stream's address or a listener.
    Waiting,
    /// Sending, a listener being ready.
    Streaming,
}

/// Why plaa's stream input cannot reserve the stream it listens to, and
/// takes only what comes to the port anyway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenBlocked {
    /// The port runs AVB Lite, which reserves no streams.
    AvbLite,
}

/// How gptpd, which keeps the time plaa's stream is sent by, stands on
/// the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Ptp {
    /// Not known yet, or not plaa's to keep: it sends no stream of its
    /// own, or the Mac keeps the time.
    #[default]
    Unknown,
    /// gptpd answers for the interface, with this computer's clock.
    Running(Clock),
    /// gptpd's service started, and gptpd has yet to answer.
    Starting,
    /// gptpd does not run on the interface: it is not installed, or
    /// refused to run there, or could not start, and why.
    Missing(Option<String>),
}

/// This computer's clock on the network, as gptpd ranks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    /// Its priority1: 255 never makes it the grandmaster, and lower
    /// ranks it higher.
    pub priority1: u8,
    /// It is the network's grandmaster now.
    pub grandmaster: bool,
    /// gptpd's configuration for the interface, which sets priority1.
    pub config: String,
}

/// A stream of this computer's entity that avb-endpointd keeps from its
/// sound device, as when the device was unplugged or has no microphone:
/// an output sends silence meanwhile, and an input plays nowhere, until
/// the stream starts again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioError {
    /// The stream's name, as "Call".
    pub stream: String,
    /// It sends what this computer records, rather than playing what
    /// comes.
    pub output: bool,
    /// One of the computer's call streams.
    pub call: bool,
    /// The device's own words.
    pub error: String,
}

/// What the network looks like now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// The entities found, by name, plaa's own among them.
    pub entities: Vec<Found>,
    pub talker: TalkerState,
    /// The last command that failed, and why.
    pub failure: Option<String>,
    pub ptp: Ptp,
    pub listen_blocked: Option<ListenBlocked>,
    /// The talkers' video streams plaa watches, and how each stands.
    pub watching: Vec<((EntityId, u16), WatchState)>,
    /// This computer's video output, as avb-endpointd advertises it,
    /// where plaa follows it: what plaa sends a camera on.
    pub video_output: Option<video::send::Talker>,
    /// The computers that take calls, while a list of them shows.
    pub callable: Vec<Callable>,
    /// The call under way, or the last until it is let go.
    pub call: Option<Call>,
    /// The streams of this computer's entity kept from their sound
    /// devices, on Linux.
    pub audio_errors: Vec<AudioError>,
    /// With streams kept from their devices: PipeWire runs, but ALSA's
    /// default devices, which avb-endpointd opens, don't reach it, as
    /// pipewire-alsa isn't installed.
    pub pipewire_alsa_missing: bool,
    /// In a call, not muted, the microphone has sent only silence a
    /// while, as one turned all the way down or muted by the system does.
    pub call_mic_silent: bool,
}

/// plaa on one interface. Dropping it says goodbye to the network: the
/// entity departs and its stream is withdrawn.
pub struct Network {
    interface: String,
    inputs: Sender<Input>,
    snapshot: Arc<Mutex<Snapshot>>,
    sound: Arc<Sound>,
    stop: Arc<AtomicBool>,
    /// How much later than due a call's pictures show, in nanoseconds,
    /// as the call lines up with its sound.
    call_hold: Arc<AtomicU64>,
    thread: Option<JoinHandle<()>>,
}

impl Network {
    /// Starts on `config`'s interface, calling `changed` from its thread
    /// whenever the snapshot changes. Fails when raw Ethernet is out of
    /// reach, as when the helper lacks CAP_NET_RAW, saying how to grant
    /// it.
    pub fn start(config: Config, changed: impl Fn() + Send + 'static) -> io::Result<Self> {
        #[cfg(target_os = "linux")]
        use_helper()?;
        let snapshot = Arc::new(Mutex::new(Snapshot::default()));
        let sound = Arc::new(Sound::new());
        let stop = Arc::new(AtomicBool::new(false));
        let interface = config.interface.clone();
        let call_hold = Arc::new(AtomicU64::new(0));
        let (inputs, thread) = runtime::start(
            config,
            snapshot.clone(),
            sound.clone(),
            stop.clone(),
            call_hold.clone(),
            Box::new(changed),
        )?;
        Ok(Self {
            interface,
            inputs,
            snapshot,
            sound,
            stop,
            call_hold,
            thread: Some(thread),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Sends the pictures handed to what it returns on this computer's
    /// video output, as the snapshot says it, while a listener is ready
    /// for it. Fails where raw Ethernet is out of reach.
    pub fn send_video(&self) -> io::Result<video::send::Sending> {
        let snapshot = self.snapshot.clone();
        video::send::Sending::start(&self.interface, move || {
            snapshot
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .video_output
                .clone()
        })
    }

    /// Binds a listener's input to a talker's output, in `format` or the
    /// talker's: each is set to it first where it is in another and can
    /// take it.
    pub fn connect(
        &self,
        talker: (EntityId, u16),
        listener: (EntityId, u16),
        format: Option<StreamFormat>,
    ) {
        let _ = self.inputs.send(Input::Connect(talker, listener, format));
    }

    /// Sets `talker`'s output to `format`, one it offers, where it sends
    /// in another: those it sends to let go first, as a talker changes
    /// format only while it streams to none.
    pub fn set_talker_format(&self, talker: (EntityId, u16), format: StreamFormat) {
        let _ = self.inputs.send(Input::TalkerFormat(talker, format));
    }

    pub fn disconnect(&self, listener: (EntityId, u16)) {
        let _ = self.inputs.send(Input::Disconnect(listener));
    }

    /// Asks which computers take calls while `listing`, for the snapshot
    /// to list them.
    pub fn list_callable(&self, listing: bool) {
        let _ = self.inputs.send(Input::CallList(listing));
    }

    /// Rings the computer of this entity, as the snapshot lists it.
    pub fn ring(&self, entity: EntityId) {
        let _ = self.inputs.send(Input::Ring(entity));
    }

    /// avb-endpointd woke plaa for a ring: it rings here, where it came on
    /// this interface.
    pub fn rung(&self, rung: Rung) {
        if rung.interface == self.interface {
            let _ = self.inputs.send(Input::Rung(rung));
        }
    }

    /// Accepts or declines the call ringing here.
    pub fn answer(&self, accept: bool) {
        let _ = self.inputs.send(Input::Answer(accept));
    }

    /// Ends the call from this side.
    pub fn leave_call(&self) {
        let _ = self.inputs.send(Input::LeaveCall);
    }

    /// Lets the ended call go.
    pub fn dismiss_call(&self) {
        let _ = self.inputs.send(Input::DismissCall);
    }

    /// Mutes this computer's side of the call, or lets it be heard again:
    /// the Call output sends silence meanwhile, avb-endpointd's on Linux
    /// and plaa's own entity's on a Mac. Outside a call it is silent all
    /// the same.
    pub fn mute_call(&self, muted: bool) {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let _ = self.inputs.send(Input::MuteCall(muted));
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let _ = muted;
    }

    /// Keeps what the windows show of the network up to date by asking
    /// again, as entities that send no notifications need: while `listed`,
    /// each entity's name and the formats of its streams in turn, and
    /// every second how the `chosen` inputs take their streams.
    pub fn watch(&self, listed: bool, chosen: Vec<(EntityId, u16)>) {
        let _ = self.inputs.send(Input::Watch { listed, chosen });
    }

    /// Where what plays goes, to be sent.
    pub fn sound(&self) -> Arc<Sound> {
        self.sound.clone()
    }

    /// What a player takes the stream plaa listens to from.
    pub fn listened(&self) -> Listened {
        Listened {
            inputs: self.inputs.clone(),
        }
    }

    /// The stream plaa listens to plays on the sound output again, as
    /// no player takes it.
    pub fn listen_on_output(&self) {
        let _ = self.inputs.send(Input::ListenInto(None));
    }

    /// Watches the video stream `talker`'s output sends, IEEE 1722's
    /// compressed video: on Linux plaa reserves it and takes its frames
    /// itself, with no entity to bind. Its pictures come through what it
    /// gives until that is dropped.
    pub fn watch_video(&self, talker: (EntityId, u16)) -> Watching {
        self.watch_held(talker, None)
    }

    /// Watches the video of a call, as [`Network::watch_video`], its
    /// pictures held back as the call lines them up with its sound.
    pub fn watch_call_video(&self, talker: (EntityId, u16)) -> Watching {
        self.watch_held(talker, Some(self.call_hold.clone()))
    }

    fn watch_held(&self, talker: (EntityId, u16), hold: Option<Arc<AtomicU64>>) -> Watching {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        // A few pictures' room: a player behind by more skips them.
        let (sink, pictures) = std::sync::mpsc::sync_channel(8);
        let counts = Arc::new(Counts::default());
        let _ = self.inputs.send(Input::See {
            id,
            talker,
            sink,
            counts: counts.clone(),
        });
        Watching {
            id,
            pictures,
            counts,
            inputs: self.inputs.clone(),
            hold,
        }
    }
}

/// What drains the stream plaa listens to: two channels a chunk at a
/// time, silence where none came.
pub type Pull = Box<dyn FnMut(&mut [f32]) + Send>;

/// The stream plaa's input takes, for a player to play.
#[derive(Clone)]
pub struct Listened {
    inputs: std::sync::mpsc::Sender<Input>,
}

impl Listened {
    /// Has the stream play into a buffer at `rate` from now on, and gives
    /// what drains it, two channels a chunk at a time, as a sound device
    /// does, so the stream keeps to the device's clock.
    pub fn open(&self, rate: u32) -> Pull {
        let buffer = Arc::new(avb_stream::audio::FrameBuffer::new(
            sound::CHANNELS,
            rate as usize / 100,
        ));
        let _ = self
            .inputs
            .send(Input::ListenInto(Some(avb_stream::audio::SharedBuffer {
                buffer: buffer.clone(),
                channels: sound::CHANNELS,
                rate,
            })));
        Box::new(move |out: &mut [f32]| buffer.device_pull(out, None))
    }
}

impl Drop for Network {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.inputs.send(Input::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The helper that opens raw sockets for plaa's controller, the one file
/// granted CAP_NET_RAW: avb-endpointd's, which opens the daemon's too.
#[cfg(target_os = "linux")]
pub const HELPER: &str = "avb-netraw";

/// The name avb-endpointd gives the Call sound streams of an entity that
/// takes calls.
pub const CALL_STREAM: &str = "Call";

/// Has every raw socket come from the helper, started once: plaa itself
/// holds no capability, so the desktop's portals keep answering it.
#[cfg(target_os = "linux")]
fn use_helper() -> io::Result<()> {
    let folders =
        ["/usr/lib/avb-endpointd", "/usr/libexec/avb-endpointd"].map(std::path::Path::new);
    avb_net::broker::use_helper(HELPER, &folders)
}

/// Whether plaa may send and receive raw Ethernet here, through its
/// helper on Linux: an error saying why not.
pub fn check_access() -> io::Result<()> {
    #[cfg(target_os = "linux")]
    use_helper()?;
    avb_net::check_access()
}

/// An interface AVB can run on: wired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub up: bool,
    /// Whether plaa can send a stream on it: on Linux it has a PTP
    /// hardware clock for the stream's times, on a Mac AVB is on for it.
    pub can_send: bool,
}

/// The computer's wired interfaces, those plaa can send on first.
pub fn interfaces() -> Vec<Interface> {
    let mut found: Vec<Interface> = avb_net::interfaces()
        .into_iter()
        .filter(|interface| interface.physical && !interface.wireless)
        .map(|interface| Interface {
            can_send: can_send(&interface),
            name: interface.name,
            up: interface.up,
        })
        .collect();
    found.sort_by_key(|interface| (!interface.can_send, interface.name.clone()));
    found
}

#[cfg(not(target_os = "macos"))]
fn can_send(interface: &avb_net::Interface) -> bool {
    cfg!(target_os = "linux") && interface.hardware_clock.is_some()
}

/// On a Mac, the Mac's own entity sends, once AVB is on for the interface.
#[cfg(target_os = "macos")]
fn can_send(interface: &avb_net::Interface) -> bool {
    atdecc::blocking::avb_enabled(&interface.name) == Some(true)
}

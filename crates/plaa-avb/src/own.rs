//! plaa's own entity on a Mac, whose own entity carries sound only: a
//! Milan entity with one video output, which sends the camera as H.264
//! during a call, and one video input, which takes the other side's. With
//! calls on, it answers Probe and Ring for the computer.
//!
//! atdecc's `Entity` runs ADP, AEM and ACMP, its input probing the talker
//! a controller binds it to, and its `Maap` claims the output's multicast
//! address. Like them this does no I/O: the runtime hands it the AVTP
//! control frames heard on the port and the time, and sends what it
//! gives back. Its streams' reservations and frames come from the program
//! running it, once avb-net and avb-mrp run them on a Mac.
//!
//! Until November 2026 plaa ran an entity of its own on Linux too, with
//! audio streams; it moved into avb-endpointd, which runs it there now.

use std::collections::VecDeque;
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "macos")]
use std::sync::{Arc, mpsc::Sender};
#[cfg(target_os = "macos")]
use std::thread::JoinHandle;
use std::time::Duration;

use atdecc::avtp::subtype;
use atdecc::entity::{
    CallEvent, CallSettings, ClockQuality, EndpointModel, Entity, EntityEvent, Gptp, ProbedStream,
    StreamModel, UNADDRESSED,
};
use atdecc::maap::{Maap, MaapEvent};
use atdecc::stream_format::StreamFormat;
use atdecc::{ClockIdentity, EntityId, EntityModelId, Instant, MacAddress, StreamId};
use avb_mrp::msrp::{Domain, TalkerDeclaration};
use avb_stream::cvf;

#[cfg(target_os = "macos")]
use crate::runtime::Input;
#[cfg(target_os = "macos")]
use crate::timesync::TimeSync;

/// The middle of plaa's entity ID, after the interface address's first
/// half, as avb-endpointd's default entity has it on Linux: macOS's own
/// entity takes another.
const INSTANCE: u8 = 0x70;

/// plaa's entity model, under Scramble Tools' MA-S block. Its revision,
/// the last octet, goes up as the model changes, so controllers that keep
/// models by their ID read it again: 2 to 5 were the Linux entity's
/// audio, 6 the Mac's video.
const ENTITY_MODEL: EntityModelId = EntityModelId(0x8c1f_6436_c020_0006);

/// plaa's app icon, which controllers show the entity with.
const LOGO: &[u8] = include_bytes!("../../../data/icons/hicolor/128x128/apps/run.plaa.png");

/// Scramble Tools' logo, its vendor's.
const VENDOR_LOGO: &[u8] = include_bytes!("../../../data/icons/scramble-vendor.png");

/// The streams' names, as avb-endpointd names a computer's video streams.
const VIDEO: &str = "Video";

/// MJPEG's picture sizes the video input offers, in pixels, as
/// avb-endpointd's video inputs offer them: the common ones, and those
/// Scramble's ESP camera sends.
const SIZES: [(u32, u32); 7] = [
    (640, 480),
    (800, 640),
    (800, 800),
    (800, 1280),
    (1280, 720),
    (1280, 960),
    (1920, 1080),
];

/// plaa's entity ID on an interface with address `mac`.
pub(crate) fn entity_id(mac: MacAddress) -> EntityId {
    let [a, b, c, d, e, f] = mac.0;
    EntityId(u64::from_be_bytes([a, b, c, 0xff, INSTANCE, d, e, f]))
}

/// The video output's stream ID: the interface's address and the
/// output's unique ID, 0.
fn output_stream_id(mac: MacAddress) -> StreamId {
    let [a, b, c, d, e, f] = mac.0;
    StreamId(u64::from_be_bytes([a, b, c, d, e, f, 0, 0]))
}

/// The formats the video input takes: H.264, then progressive MJPEG at
/// each size, 4:2:0 then 4:2:2. A controller binds it in the very format
/// its talker sends.
fn input_formats() -> Vec<StreamFormat> {
    let mut formats = vec![cvf::h264_format()];
    for kind in [1, 0] {
        formats.extend(
            SIZES
                .iter()
                .map(|&(width, height)| cvf::mjpeg_format(kind, width, height)),
        );
    }
    formats
}

/// What happened that the program running the entity acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OwnEvent {
    /// The video input's talker, as its probe found it, to listen to; or
    /// none, as it was unbound or its talker went.
    VideoInput(Option<ProbedStream>),
    /// A controller asked whether this computer takes calls.
    Probed,
    /// A new call rings, from the controller `controller`, whose frames
    /// come from `source`.
    Ring {
        controller: EntityId,
        source: MacAddress,
        call_id: u64,
        name: String,
    },
    /// The video output as a call sends on it, or none while MAAP has
    /// given it no address.
    Output(Option<OwnOutput>),
}

/// The entity's video output: its stream, the address MAAP gave it, how
/// long after a picture is taken it is due at the listeners, and its
/// format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OwnOutput {
    pub(crate) stream_id: u64,
    pub(crate) destination: MacAddress,
    pub(crate) transit: Duration,
    pub(crate) format: StreamFormat,
}

impl OwnOutput {
    /// How long after a picture is taken it is due at the listeners, as
    /// avb-endpointd's video outputs have it (class B's way, with room for
    /// the coding): VideoToolbox gives each picture back some pictures
    /// after it is taken, longer than class B's default 12 ms.
    pub(crate) const TRANSIT: Duration = Duration::from_millis(50);

    /// Its stream's frames: whole Ethernet payloads, one in each class
    /// measurement interval, as avb-endpointd's video outputs reserve.
    pub(crate) const FRAME_SIZE: u16 = 1500;
    pub(crate) const INTERVAL_FRAMES: u16 = 1;
    /// The latency the talker declares for itself, as avb-endpointd's.
    pub(crate) const LATENCY: u32 = 125_000;

    /// Its MSRP Talker Advertise in `domain`, class B's as the bridge
    /// declares it.
    pub(crate) fn declaration(&self, domain: Domain) -> TalkerDeclaration {
        TalkerDeclaration {
            stream_id: self.stream_id,
            destination: self.destination,
            vlan_id: domain.vlan_id,
            max_frame_size: Self::FRAME_SIZE,
            max_interval_frames: Self::INTERVAL_FRAMES,
            priority: domain.priority,
            rank: true,
            accumulated_latency: Self::LATENCY,
            failure: None,
            event: avb_mrp::Event::New,
        }
    }
}

/// plaa's entity on the interface.
pub(crate) struct Own {
    entity: Entity,
    maap: Maap,
    events: VecDeque<OwnEvent>,
    /// The output as last told.
    output_told: Option<OwnOutput>,
}

impl Own {
    /// The entity of the interface `interface`, of address `mac`, named
    /// `name` as controllers show it.
    pub(crate) fn new(interface: &str, mac: MacAddress, name: &str) -> Own {
        let model = EndpointModel {
            entity_id: entity_id(mac),
            entity_model_id: ENTITY_MODEL,
            entity_name: name.into(),
            group_name: String::new(),
            vendor_name: "Scramble Tools".into(),
            model_name: "plaa".into(),
            firmware_version: env!("CARGO_PKG_VERSION").into(),
            serial_number: String::new(),
            mac,
            interface_name: interface.into(),
            clock_identity: ClockIdentity(0),
            clock_quality: ClockQuality::NOT_GRANDMASTER_CAPABLE,
            sampling_rates: vec![48_000],
            current_sampling_rate: 48_000,
            outputs: vec![StreamModel {
                name: VIDEO.into(),
                formats: vec![cvf::h264_format()],
                current_format: cvf::h264_format(),
                channels: 0,
            }],
            inputs: vec![StreamModel {
                name: VIDEO.into(),
                formats: input_formats(),
                current_format: cvf::h264_format(),
                channels: 0,
            }],
            clock_source: 0,
            clock_source_inputs: Vec::new(),
            logo: Some(LOGO.to_vec()),
            vendor_logo: Some(VENDOR_LOGO.to_vec()),
        };
        let mut entity = Entity::new(model, &[(output_stream_id(mac), UNADDRESSED)]);
        let transit = u32::try_from(OwnOutput::TRANSIT.as_nanos()).unwrap_or(u32::MAX);
        entity.restore_max_transit_time(0, transit);
        Own {
            entity,
            maap: Maap::new(mac, 1),
            events: VecDeque::new(),
            output_told: None,
        }
    }

    pub(crate) fn entity_id(&self) -> EntityId {
        self.entity.entity_id()
    }

    /// Advertises the entity and claims the output's address.
    pub(crate) fn start(&mut self, now: Instant) {
        self.entity.start(now);
        self.maap.start(now);
    }

    /// Takes calls as `settings` say, or none.
    pub(crate) fn set_call(&mut self, settings: Option<CallSettings>) {
        self.entity.set_call(settings);
    }

    /// The grandmaster the port's gPTP follows, as macOS's gPTP says, or
    /// none while it follows none.
    pub(crate) fn set_grandmaster(&mut self, now: Instant, grandmaster: Option<u64>) {
        self.entity.set_gptp(
            now,
            Gptp {
                grandmaster: ClockIdentity(grandmaster.unwrap_or(0)),
                as_capable: grandmaster.is_some(),
                ..Gptp::default()
            },
        );
    }

    /// An ATDECC or MAAP frame from the network, or from plaa's own
    /// controller.
    pub(crate) fn handle_frame(&mut self, now: Instant, source: MacAddress, bytes: &[u8]) {
        if bytes.first() == Some(&subtype::MAAP) {
            self.maap.handle_frame(now, source, bytes);
        } else {
            self.entity.handle_frame(now, source, bytes);
        }
        self.take_events();
    }

    /// Runs the timers, then acts on what MAAP and the entity say.
    pub(crate) fn handle_timeout(&mut self, now: Instant) {
        self.entity.handle_timeout(now);
        self.maap.handle_timeout(now);
        while let Some(event) = self.maap.poll_event() {
            let address = match event {
                MaapEvent::Acquired(_) => self.maap.address(0).unwrap_or(UNADDRESSED),
                // Another device holds the block: the stream stops until
                // MAAP claims another.
                MaapEvent::Lost => UNADDRESSED,
            };
            self.entity.set_output_destination(0, address);
        }
        self.take_events();
    }

    /// When the entity or MAAP next need their timers run.
    pub(crate) fn poll_timeout(&self) -> Option<Instant> {
        [self.entity.poll_timeout(), self.maap.poll_timeout()]
            .into_iter()
            .flatten()
            .min()
    }

    /// The next ATDECC or MAAP frame to send, and where.
    pub(crate) fn poll_transmit(&mut self) -> Option<(MacAddress, Vec<u8>)> {
        self.entity.poll_transmit().or_else(|| {
            self.maap
                .poll_transmit()
                .map(|(destination, pdu)| (destination, pdu.to_vec()))
        })
    }

    pub(crate) fn poll_event(&mut self) -> Option<OwnEvent> {
        self.events.pop_front()
    }

    /// The video output as a call sends on it, once MAAP has given it an
    /// address.
    pub(crate) fn output(&self) -> Option<OwnOutput> {
        let (stream_id, destination) = self.entity.output_stream(0)?;
        if destination == UNADDRESSED {
            return None;
        }
        Some(OwnOutput {
            stream_id: stream_id.0,
            destination,
            transit: Duration::from_nanos(u64::from(self.entity.max_transit_time(0)?)),
            format: self.entity.model().outputs.first()?.current_format,
        })
    }

    /// Says the entity goes, as plaa quits or calls go off.
    pub(crate) fn depart(&mut self) {
        self.entity.depart();
    }

    fn take_events(&mut self) {
        while let Some(event) = self.entity.poll_event() {
            match event {
                EntityEvent::InputSettled { index: 0, stream } => {
                    self.events.push_back(OwnEvent::VideoInput(Some(stream)));
                }
                EntityEvent::InputUnsettled { index: 0 }
                | EntityEvent::InputUnbound { index: 0 } => {
                    self.events.push_back(OwnEvent::VideoInput(None));
                }
                _ => {}
            }
        }
        while let Some(event) = self.entity.poll_call_event() {
            match event {
                CallEvent::Probed => self.events.push_back(OwnEvent::Probed),
                CallEvent::Ring {
                    controller,
                    source,
                    call_id,
                    name,
                } => self.events.push_back(OwnEvent::Ring {
                    controller,
                    source,
                    call_id,
                    name,
                }),
                _ => {}
            }
        }
        let output = self.output();
        if output != self.output_told {
            self.output_told = output;
            self.events.push_back(OwnEvent::Output(output));
        }
    }
}

/// The entity on a thread of its own, with a socket of its own: plaa's
/// controller hears it, and it hears the controller, as any other entity
/// on the network, since a socket leaves out only its own frames.
#[cfg(target_os = "macos")]
pub(crate) struct Running {
    entity_id: EntityId,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

#[cfg(target_os = "macos")]
impl Running {
    /// The longest the thread waits for a frame, so it sees it should stop
    /// and reads the grandmaster again.
    const MOST_WAIT: Duration = Duration::from_millis(100);
    /// How often macOS's gPTP is asked which grandmaster it follows.
    const GRANDMASTER_EVERY: Duration = Duration::from_secs(1);

    /// The entity on `interface`, named `name`, taking calls by
    /// `call_name`; what it says goes to `sender`.
    pub(crate) fn start(
        interface: &str,
        name: &str,
        call_name: &str,
        sender: Sender<Input>,
    ) -> std::io::Result<Running> {
        let socket = avb_net::Socket::open(interface, atdecc::ETHERTYPE_AVTP)?;
        socket.join_multicast(atdecc::ADP_ACMP_MULTICAST)?;
        socket.join_multicast(atdecc::maap::DESTINATION)?;
        let mut own = Own::new(interface, socket.mac(), name);
        own.set_call(Some(CallSettings {
            name: call_name.into(),
            // It runs in plaa, so a ring shows at once.
            app_open: true,
        }));
        let entity_id = own.entity_id();
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let stop = stop.clone();
            std::thread::Builder::new()
                .name("plaa-entity".into())
                .spawn(move || run(&socket, own, &sender, &stop))?
        };
        Ok(Running {
            entity_id,
            stop,
            thread: Some(thread),
        })
    }

    pub(crate) fn entity_id(&self) -> EntityId {
        self.entity_id
    }
}

#[cfg(target_os = "macos")]
impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The entity's loop: frames in, timers, frames out, and its events to
/// the runtime, until told to stop; then it departs.
#[cfg(target_os = "macos")]
fn run(socket: &avb_net::Socket, mut own: Own, sender: &Sender<Input>, stop: &AtomicBool) {
    // The program's gPTP clock is asked for here, as the entity starts,
    // before any stream needs it.
    let clock = TimeSync::shared();
    let start = std::time::Instant::now();
    let now = || Instant::from_nanos(start.elapsed().as_nanos() as u64);
    let send = |own: &mut Own| {
        while let Some((to, bytes)) = own.poll_transmit() {
            let _ = socket.send(to, &bytes);
        }
    };
    own.start(now());
    let mut buffer = vec![0u8; 1522];
    let mut grandmaster_at: Option<std::time::Instant> = None;
    while !stop.load(Ordering::Relaxed) {
        let wait = own
            .poll_timeout()
            .map_or(Running::MOST_WAIT, |at| at.saturating_duration_since(now()))
            .min(Running::MOST_WAIT);
        if let Ok(Some(received)) = socket.receive(&mut buffer, Some(wait)) {
            own.handle_frame(now(), received.source, &buffer[..received.length]);
        }
        if grandmaster_at.is_none_or(|at| at.elapsed() >= Running::GRANDMASTER_EVERY) {
            grandmaster_at = Some(std::time::Instant::now());
            let grandmaster = clock
                .filter(|clock| clock.locked())
                .and_then(TimeSync::grandmaster);
            own.set_grandmaster(now(), grandmaster);
        }
        own.handle_timeout(now());
        send(&mut own);
        while let Some(event) = own.poll_event() {
            if sender.send(Input::Own(event)).is_err() {
                return;
            }
        }
    }
    own.depart();
    send(&mut own);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use atdecc::call::{CallMessage, CallMessageType, Ring, encode_command};

    use super::*;

    const CALLER: MacAddress = MacAddress([0xa0, 0x10, 0xa3, 0xa8, 0x11, 0x40]);

    const MAC: MacAddress = MacAddress([0xd0, 0x11, 0xe5, 0x97, 0xf5, 0x44]);

    fn run(own: &mut Own, from: Instant, seconds: u64) -> (Instant, Vec<(MacAddress, Vec<u8>)>) {
        let mut now = from;
        let until = from + Duration::from_secs(seconds);
        let mut sent = Vec::new();
        while let Some(at) = own.poll_timeout() {
            if at > until {
                break;
            }
            now = now.max(at);
            own.handle_timeout(now);
            while let Some(frame) = own.poll_transmit() {
                sent.push(frame);
            }
        }
        (now, sent)
    }

    /// A call command from the controller 0x1234 to `own`, as plaa's
    /// controller sends one.
    fn call_command(own: &Own, message: CallMessageType, call: u64, data: &[u8]) -> Vec<u8> {
        let mut out = [0u8; 256];
        let length = encode_command(
            own.entity_id(),
            EntityId(0x1234),
            1,
            &CallMessage {
                data,
                ..CallMessage::new(message, call)
            },
            &mut out,
        )
        .expect("the command encodes");
        out[..length].to_vec()
    }

    #[test]
    fn the_entity_id_is_the_addresss_with_plaas_instance() {
        assert_eq!(entity_id(MAC), EntityId(0xd011_e5ff_7097_f544));
        assert_eq!(output_stream_id(MAC), StreamId(0xd011_e597_f544_0000));
    }

    #[test]
    fn other_plaas_list_it_as_taking_calls() {
        assert!(crate::call::may_take_calls(ENTITY_MODEL));
        assert!(
            !crate::call::may_take_calls(EntityModelId(0x8c1f_6436_c020_0005)),
            "not the Linux entity's audio model of before"
        );
    }

    #[test]
    fn the_input_takes_h264_first_then_mjpeg() {
        let formats = input_formats();
        assert_eq!(formats.first(), Some(&cvf::h264_format()));
        assert_eq!(formats.len(), 1 + 2 * SIZES.len());
        assert!(formats.contains(&cvf::mjpeg_format(1, 1280, 720)));
    }

    #[test]
    fn it_advertises_and_its_output_is_addressed_once_maap_claims() {
        let mut own = Own::new("en0", MAC, "Mac mini");
        let start = Instant::from_nanos(0);
        own.start(start);
        assert_eq!(own.output(), None, "no address before MAAP claims one");
        let (_, sent) = run(&mut own, start, 5);
        assert!(
            sent.iter()
                .any(|(_, bytes)| bytes.first() == Some(&subtype::ADP)),
            "it advertises"
        );
        assert!(
            sent.iter()
                .any(|(_, bytes)| bytes.first() == Some(&subtype::MAAP)),
            "MAAP probes"
        );
        let output = own.output().expect("MAAP claimed an address");
        assert_eq!(StreamId(output.stream_id), output_stream_id(MAC));
        assert_eq!(&output.destination.0[..3], &[0x91, 0xe0, 0xf0]);
        assert_eq!(output.format, cvf::h264_format());
        assert_eq!(
            output.transit,
            Duration::from_millis(50),
            "as avb-endpointd's video outputs"
        );
        let told: Vec<OwnEvent> = std::iter::from_fn(|| own.poll_event()).collect();
        assert_eq!(
            told,
            vec![OwnEvent::Output(Some(output))],
            "the output is told once, as MAAP addresses it"
        );
    }

    #[test]
    fn the_output_is_declared_as_avb_endpointds_video_in_the_bridges_class_b() {
        let output = OwnOutput {
            stream_id: 0xd011_e597_f544_0000,
            destination: MacAddress([0x91, 0xe0, 0xf0, 0x00, 0x12, 0x34]),
            transit: Duration::from_millis(2),
            format: cvf::h264_format(),
        };
        let domain = Domain {
            class_id: 5,
            priority: 4,
            vlan_id: 3,
        };
        let declaration = output.declaration(domain);
        assert_eq!(declaration.stream_id, output.stream_id);
        assert_eq!(declaration.destination, output.destination);
        assert_eq!((declaration.vlan_id, declaration.priority), (3, 4));
        assert_eq!(
            (declaration.max_frame_size, declaration.max_interval_frames),
            (1500, 1)
        );
        assert!(declaration.rank, "not an emergency stream");
        assert_eq!(declaration.accumulated_latency, 125_000);
        assert_eq!(declaration.failure, None);
    }

    #[test]
    fn a_ring_is_answered_and_told_once_with_the_callers_name() {
        let mut own = Own::new("en0", MAC, "Mac mini");
        own.set_call(Some(CallSettings {
            name: "Mac mini".into(),
            app_open: true,
        }));
        let start = Instant::from_nanos(0);
        own.start(start);
        let (now, _) = run(&mut own, start, 1);
        let probe = call_command(&own, CallMessageType::PROBE, 0, &[]);
        own.handle_frame(now, CALLER, &probe);
        assert_eq!(own.poll_event(), Some(OwnEvent::Probed));
        let mut name = [0u8; Ring::MAX_LEN];
        let length = Ring { name: "Desk" }
            .encode(&mut name)
            .expect("the name encodes");
        let ring = call_command(&own, CallMessageType::RING, 7, &name[..length]);
        own.handle_frame(now, CALLER, &ring);
        let answered: Vec<_> = std::iter::from_fn(|| own.poll_transmit())
            .filter(|(to, bytes)| *to == CALLER && bytes.first() == Some(&subtype::AECP))
            .collect();
        assert_eq!(answered.len(), 2, "Probe and Ring are answered");
        assert_eq!(
            own.poll_event(),
            Some(OwnEvent::Ring {
                controller: EntityId(0x1234),
                source: CALLER,
                call_id: 7,
                name: "Desk".into(),
            })
        );
        // The same Ring sent again, its answer lost, rings once.
        own.handle_frame(now, CALLER, &ring);
        assert_eq!(own.poll_event(), None);
    }

    #[test]
    fn its_advertisement_names_the_grandmaster_and_it_says_it_goes() {
        const GRANDMASTER: u64 = 0x8c1f_64ff_fe36_c110;
        let mut own = Own::new("en0", MAC, "Mac mini");
        let start = Instant::from_nanos(0);
        own.start(start);
        let (now, _) = run(&mut own, start, 1);
        own.set_grandmaster(now, Some(GRANDMASTER));
        let (_, sent) = run(&mut own, now, 1);
        let named = sent.iter().any(|(_, bytes)| {
            bytes.first() == Some(&subtype::ADP)
                && bytes
                    .windows(8)
                    .any(|octets| octets == GRANDMASTER.to_be_bytes())
        });
        assert!(named, "ADP carries the grandmaster");
        own.depart();
        let departing = std::iter::from_fn(|| own.poll_transmit())
            .any(|(_, bytes)| bytes.first() == Some(&subtype::ADP));
        assert!(departing, "it says it departs");
    }
}

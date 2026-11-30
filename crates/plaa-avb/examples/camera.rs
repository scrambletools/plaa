//! A stand-in camera for tests: an ATDECC entity whose one stream output
//! is H.264 video of the stream ID and address given, as esp-cam's will
//! be, for plaa's controller to find. It sends no video itself, as
//! GStreamer's avtpsink sends the stream:
//!
//! `cargo run -p plaa-avb --example camera -- <interface> <stream ID>
//! <destination> [seconds]`
//!
//! It opens its raw socket itself, so it needs CAP_NET_RAW, as in a
//! network namespace of its own (`unshare -rnm`).

use std::time::{Duration, Instant};

use atdecc::entity::{ClockQuality, EndpointModel, Entity, StreamModel};
use atdecc::{ADP_ACMP_MULTICAST, ClockIdentity, EntityId, EntityModelId, MacAddress, StreamId};
use avb_net::Socket;
use plaa_avb::video::cvf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [interface, stream, destination, rest @ ..] = args.as_slice() else {
        eprintln!("usage: camera <interface> <stream ID> <destination> [seconds]");
        std::process::exit(2);
    };
    let stream_id =
        u64::from_str_radix(stream.trim_start_matches("0x"), 16).expect("a stream ID in hex");
    let destination: MacAddress = destination.parse().expect("a MAC address");
    let seconds: u64 = rest
        .first()
        .map_or(30, |seconds| seconds.parse().expect("seconds"));
    let socket = Socket::open(interface, atdecc::ETHERTYPE_AVTP).expect("the socket opens");
    socket
        .join_multicast(ADP_ACMP_MULTICAST)
        .expect("the socket joins ADP's group");
    let mac = socket.mac();
    let [a, b, c, d, e, f] = mac.0;
    let h264 = cvf::h264_format();
    let model = EndpointModel {
        entity_id: EntityId(u64::from_be_bytes([a, b, c, 0xff, 0xfe, d, e, f])),
        entity_model_id: EntityModelId(0x8c1f_6436_c1ff_0001),
        entity_name: "test-cam".into(),
        group_name: String::new(),
        vendor_name: "Scramble Tools".into(),
        model_name: "stand-in camera".into(),
        firmware_version: env!("CARGO_PKG_VERSION").into(),
        serial_number: String::new(),
        mac,
        interface_name: interface.clone(),
        clock_identity: ClockIdentity(0),
        clock_quality: ClockQuality::NOT_GRANDMASTER_CAPABLE,
        sampling_rates: vec![48_000],
        current_sampling_rate: 48_000,
        outputs: vec![StreamModel {
            name: "Camera".into(),
            formats: vec![h264],
            current_format: h264,
            channels: 0,
        }],
        inputs: Vec::new(),
        clock_source: 0,
        clock_source_inputs: Vec::new(),
        logo: None,
        vendor_logo: None,
    };
    let mut entity = Entity::new(model, &[(StreamId(stream_id), destination)]);
    let start = Instant::now();
    let now = || atdecc::Instant::from_nanos(start.elapsed().as_nanos() as u64);
    entity.start(now());
    let mut buffer = vec![0u8; 1522];
    while start.elapsed() < Duration::from_secs(seconds) {
        if let Ok(Some(received)) = socket.receive(&mut buffer, Some(Duration::from_millis(20))) {
            entity.handle_frame(now(), received.source, &buffer[..received.length]);
        }
        entity.handle_timeout(now());
        while let Some((to, bytes)) = entity.poll_transmit() {
            let _ = socket.send(to, &bytes);
        }
    }
    entity.depart();
    while let Some((to, bytes)) = entity.poll_transmit() {
        let _ = socket.send(to, &bytes);
    }
}

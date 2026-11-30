//! Watches the first talker of video plaa's controller finds, as plaa's
//! Connect menu does, and counts its pictures:
//!
//! `cargo run -p plaa-avb --example watch-talker -- <interface> [seconds]`
//!
//! On Linux its raw sockets come from avb-netraw, as plaa's do.

use std::time::{Duration, Instant};

use plaa_avb::{Config, Network};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(interface) = args.first() else {
        eprintln!("usage: watch-talker <interface> [seconds]");
        std::process::exit(2);
    };
    let seconds: u64 = args
        .get(1)
        .map_or(10, |seconds| seconds.parse().expect("seconds"));
    let network = Network::start(
        Config {
            interface: interface.clone(),
            talker: false,
        },
        || {},
    )
    .expect("plaa's side of the network starts");
    network.watch(true, Vec::new());
    let start = Instant::now();
    let talker = loop {
        let found = network.snapshot().entities.iter().find_map(|entity| {
            let output = entity
                .outputs
                .iter()
                .find(|output| plaa_avb::video_format(output.format).is_some())?;
            Some(((entity.id, output.index), entity.name.clone()))
        });
        if let Some(found) = found {
            break found;
        }
        assert!(
            start.elapsed() < Duration::from_secs(seconds),
            "no talker of video found"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    println!("watching {} ({}, {})", talker.1, talker.0.0, talker.0.1);
    let watching = network.watch_video(talker.0);
    let counts = watching.counts();
    let (mut pictures, mut keys, mut timed) = (0u64, 0u64, 0u64);
    let (mut first, mut last) = (None, None);
    while start.elapsed() < Duration::from_secs(seconds) {
        if let Some(coded) = watching.next(Duration::from_millis(100)) {
            first.get_or_insert(start.elapsed());
            last = Some(start.elapsed());
            pictures += 1;
            keys += u64::from(coded.key);
            timed += u64::from(coded.at.is_some());
        }
    }
    let state = network
        .snapshot()
        .watching
        .iter()
        .find(|(end, _)| *end == talker.0)
        .map(|(_, state)| format!("{state:?}"));
    let [frames, lost, made, dropped, late, skipped] = counts.read();
    println!(
        "{pictures} pictures ({keys} key, {timed} timed), first after {first:?}, last after {last:?}; \
         {frames} frames, {lost} lost, {made} made, {dropped} left out, {late} late, \
         {skipped} skipped; {}",
        state.unwrap_or_default()
    );
}

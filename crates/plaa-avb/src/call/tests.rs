use super::*;
use atdecc::stream_format::StreamFormat;

const MACS: [MacAddress; 3] = [
    MacAddress([0x02, 0, 0, 0, 0, 0x01]),
    MacAddress([0x02, 0, 0, 0, 0, 0x02]),
    MacAddress([0x02, 0, 0, 0, 0, 0x03]),
];

fn with_instance(mac: MacAddress, instance: u8) -> EntityId {
    let [a, b, c, d, e, f] = mac.0;
    EntityId(u64::from_be_bytes([a, b, c, 0xff, instance, d, e, f]))
}

/// avb-endpointd's entity for a computer, as far as calls go: it says
/// whether it takes them, and wakes plaa on a ring.
struct Daemon {
    entity: EntityId,
    name: Option<String>,
    ring_status: u8,
    woken: Vec<(EntityId, MacAddress, u64, String)>,
}

impl Daemon {
    /// The response to a command for the entity, where it is one.
    fn answer(&mut self, source: MacAddress, bytes: &[u8]) -> Option<Vec<u8>> {
        let pdu = VendorUniquePdu::decode(bytes).ok()?;
        if pdu.header.target_entity_id != self.entity
            || pdu.header.message_type != AecpMessageType::VENDOR_UNIQUE_COMMAND
        {
            return None;
        }
        let read = wire::read(pdu.payload, false)?;
        let (status, payload) = match (read.kind, &self.name) {
            (Kind::Probe, Some(name)) => (
                wire::SUCCESS,
                wire::response(Kind::Probe, 0, Some((wire::TAKES_CALLS, name)), None),
            ),
            (Kind::Ring, Some(_)) => {
                if self.ring_status == wire::SUCCESS {
                    let name = read.name.unwrap_or_default();
                    self.woken
                        .push((pdu.header.controller_entity_id, source, read.call, name));
                }
                (
                    self.ring_status,
                    wire::response(read.kind, read.call, None, None),
                )
            }
            _ => (
                wire::NOT_IMPLEMENTED,
                wire::response(read.kind, read.call, None, None),
            ),
        };
        let response = VendorUniquePdu {
            header: AecpHeader {
                message_type: AecpMessageType::VENDOR_UNIQUE_RESPONSE,
                status,
                ..pdu.header
            },
            protocol_id: wire::PROTOCOL_ID,
            payload: &payload,
        };
        let mut out = vec![0; 1500];
        let length = response.encode(&mut out).ok()?;
        out.truncate(length);
        Some(out)
    }
}

struct Computer {
    mac: MacAddress,
    calls: Calls,
    daemon: Daemon,
}

/// Computers on one network, in time.
struct Net {
    computers: Vec<Computer>,
    now: Duration,
    /// Frames to and from this computer are lost.
    cut: Option<usize>,
}

impl Net {
    fn new(names: &[Option<&str>]) -> Net {
        let computers = names
            .iter()
            .zip(MACS)
            .map(|(name, mac)| Computer {
                mac,
                calls: Calls::new(with_instance(mac, 0xfc), name.map(str::to_owned)),
                daemon: Daemon {
                    entity: with_instance(mac, 0),
                    name: name.map(str::to_owned),
                    ring_status: wire::SUCCESS,
                    woken: Vec::new(),
                },
            })
            .collect();
        Net {
            computers,
            now: Duration::from_secs(1),
            cut: None,
        }
    }

    fn entity(&self, index: usize) -> EntityId {
        self.computers[index].daemon.entity
    }

    fn calls(&self, index: usize) -> &Calls {
        &self.computers[index].calls
    }

    fn calls_mut(&mut self, index: usize) -> &mut Calls {
        &mut self.computers[index].calls
    }

    fn phase(&self, index: usize) -> Option<Phase> {
        self.calls(index).call().map(|call| call.phase)
    }

    /// Hands every frame on to where it goes, and what that sends, and
    /// wakes plaa where a daemon was rung.
    fn deliver(&mut self) {
        for _ in 0..64 {
            let mut frames = Vec::new();
            for (index, computer) in self.computers.iter_mut().enumerate() {
                for (to, bytes) in computer.calls.drain() {
                    frames.push((index, to, bytes));
                }
            }
            let mut woke = false;
            for index in 0..self.computers.len() {
                let woken = std::mem::take(&mut self.computers[index].daemon.woken);
                for (caller, mac, call, name) in woken {
                    woke = true;
                    let now = self.now;
                    self.computers[index]
                        .calls
                        .rung(now, caller, mac, call, &name);
                }
            }
            if frames.is_empty() && !woke {
                return;
            }
            for (from, to, bytes) in frames {
                let Some(target) = self.computers.iter().position(|it| it.mac == to) else {
                    continue;
                };
                if self.cut.is_some_and(|cut| cut == from || cut == target) {
                    continue;
                }
                let source = self.computers[from].mac;
                let now = self.now;
                let computer = &mut self.computers[target];
                if let Some(response) = computer.daemon.answer(source, &bytes) {
                    self.computers[from].calls.heard(now, to, &response);
                } else {
                    computer.calls.heard(now, source, &bytes);
                }
            }
        }
        panic!("frames went on and on");
    }

    /// Lets time pass, a tenth of a second at a time.
    fn wait(&mut self, time: Duration) {
        let until = self.now + time;
        while self.now < until {
            self.now += Duration::from_millis(100);
            let candidates: Vec<(EntityId, MacAddress)> = self
                .computers
                .iter()
                .map(|computer| (computer.daemon.entity, computer.mac))
                .collect();
            let now = self.now;
            for (index, computer) in self.computers.iter_mut().enumerate() {
                let others: Vec<(EntityId, MacAddress)> = candidates
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != index)
                    .map(|(_, candidate)| *candidate)
                    .collect();
                computer.calls.turn(now, &others);
            }
            self.deliver();
        }
    }

    fn ring(&mut self, from: usize, to: usize) {
        let (entity, mac) = (self.entity(to), self.computers[to].mac);
        let now = self.now;
        self.calls_mut(from).ring(now, entity, mac);
        self.deliver();
    }
}

#[test]
fn a_ring_payload_reads_back() {
    let payload = wire::command(Kind::Ring, 0x1234, Some("desk: top"), None);
    let read = wire::read(&payload, false).unwrap();
    assert_eq!(read.kind, Kind::Ring);
    assert_eq!(read.call, 0x1234);
    assert_eq!(read.name.as_deref(), Some("desk: top"));
}

#[test]
fn a_probe_answer_reads_back_with_its_flags() {
    let payload = wire::response(
        Kind::Probe,
        0,
        Some((wire::TAKES_CALLS | wire::APP_OPEN, "pi")),
        None,
    );
    let read = wire::read(&payload, true).unwrap();
    assert_eq!(read.flags, wire::TAKES_CALLS | wire::APP_OPEN);
    assert_eq!(read.name.as_deref(), Some("pi"));
}

#[test]
fn version_0_and_unknown_messages_are_not_read() {
    let mut payload = wire::command(Kind::Alive, 7, None, None);
    payload[3] = 0;
    assert_eq!(wire::read(&payload, false), None);
    let mut payload = wire::command(Kind::Alive, 7, None, None);
    payload[1] = 99;
    assert_eq!(wire::read(&payload, false), None);
}

#[test]
fn a_later_version_and_the_u_bit_are_read() {
    let mut payload = wire::command(Kind::Alive, 7, None, None);
    payload[0] |= 0x80;
    payload[3] = 2;
    payload.extend_from_slice(&[1, 2, 3]);
    let read = wire::read(&payload, false).unwrap();
    assert_eq!((read.kind, read.call), (Kind::Alive, 7));
}

#[test]
fn a_long_name_is_cut_where_a_character_ends() {
    let long = "é".repeat(40);
    let payload = wire::command(Kind::Ring, 1, Some(&long), None);
    let name = wire::read(&payload, false).unwrap().name.unwrap();
    assert_eq!(name.len(), 64);
    assert!(long.starts_with(&name));
}

#[test]
fn a_wake_parameter_is_read_with_colons_in_the_name() {
    let rung =
        Rung::parse("enp5s0:a010a3fffca8113f:00000000000000ff:a010a3a8113f:desk:top").unwrap();
    assert_eq!(rung.interface, "enp5s0");
    assert_eq!(rung.caller, EntityId(0xa010_a3ff_fca8_113f));
    assert_eq!(rung.call, 0xff);
    assert_eq!(rung.mac, MacAddress([0xa0, 0x10, 0xa3, 0xa8, 0x11, 0x3f]));
    assert_eq!(rung.name, "desk:top");
    assert_eq!(mac_of(rung.caller), rung.mac);
}

#[test]
fn a_wake_parameter_with_short_hex_is_refused() {
    assert_eq!(
        Rung::parse("enp5s0:a010:00000000000000ff:a010a3a8113f:x"),
        None
    );
    assert_eq!(Rung::parse("enp5s0:a010a3fffca8113f:ff"), None);
}

#[test]
fn the_list_shows_computers_that_take_calls() {
    let mut net = Net::new(&[Some("desk"), Some("pi"), None]);
    net.calls_mut(0).list(true);
    net.wait(Duration::from_secs(1));
    let callable = net.calls(0).callable();
    assert_eq!(callable.len(), 1);
    assert_eq!(callable[0].name, "pi");
    assert_eq!(callable[0].entity, net.entity(1));
}

#[test]
fn nothing_is_asked_while_no_list_shows() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.wait(Duration::from_secs(1));
    assert!(net.calls(0).callable().is_empty());
}

#[test]
fn a_call_is_rung_answered_and_hung_up() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.calls_mut(0).list(true);
    net.wait(Duration::from_secs(1));
    net.ring(0, 1);
    assert_eq!(net.phase(0), Some(Phase::Ringing));
    let incoming = net.calls(1).call().unwrap();
    assert_eq!(incoming.phase, Phase::Incoming);
    assert_eq!(incoming.name, "desk");
    assert!(!incoming.outgoing);
    assert_eq!(net.calls(0).call().unwrap().name, "pi");
    assert_eq!(net.calls(0).call().unwrap().id, incoming.id);

    net.wait(Duration::from_secs(5));
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    assert_eq!(net.phase(0), Some(Phase::InCall));
    assert_eq!(net.phase(1), Some(Phase::InCall));

    // Alive keeps it up.
    net.wait(Duration::from_secs(30));
    assert_eq!(net.phase(0), Some(Phase::InCall));
    assert_eq!(net.phase(1), Some(Phase::InCall));

    let now = net.now;
    net.calls_mut(0).leave(now);
    net.deliver();
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Left)));
    assert_eq!(net.phase(1), Some(Phase::Ended(Ended::HungUp)));
    net.calls_mut(0).dismiss();
    assert_eq!(net.phase(0), None);
}

#[test]
fn a_declined_call_ends_for_the_caller() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, false);
    net.deliver();
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Declined)));
    assert_eq!(net.phase(1), Some(Phase::Ended(Ended::Left)));
}

#[test]
fn a_ring_nobody_answers_stops_on_both_sides() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    net.wait(RING_FOR + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::NoAnswer)));
    assert_eq!(net.phase(1), Some(Phase::Ended(Ended::Missed)));
}

#[test]
fn a_cancel_before_the_callee_speaks_still_stops_its_ring() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    let (entity, mac) = (net.entity(1), MACS[1]);
    let now = net.now;
    net.calls_mut(0).ring(now, entity, mac);
    // The caller gives up while the callee's plaa starts: its Ringing
    // then comes for a call over.
    let frames = net.calls_mut(0).drain();
    net.calls_mut(0).leave(now);
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Left)));
    for (to, bytes) in frames {
        let response = net.computers[1].daemon.answer(MACS[0], &bytes).unwrap();
        net.calls_mut(0).heard(now, to, &response);
    }
    net.deliver();
    assert_eq!(net.phase(1), Some(Phase::Ended(Ended::Missed)));
}

#[test]
fn a_callee_in_a_call_says_busy() {
    let mut net = Net::new(&[Some("desk"), Some("pi"), Some("mac")]);
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    net.ring(2, 1);
    assert_eq!(net.phase(2), Some(Phase::Ended(Ended::Busy)));
    assert_eq!(net.phase(1), Some(Phase::InCall));
}

#[test]
fn a_ring_over_the_daemons_limit_counts_as_busy() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.computers[1].daemon.ring_status = wire::NO_RESOURCES;
    net.ring(0, 1);
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Busy)));
}

#[test]
fn a_computer_taking_no_calls_is_unavailable() {
    let mut net = Net::new(&[Some("desk"), None]);
    net.ring(0, 1);
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Unavailable)));
    assert_eq!(net.phase(1), None);
}

#[test]
fn a_ring_to_a_silent_computer_is_unreachable() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.cut = Some(1);
    net.ring(0, 1);
    net.wait(Duration::from_secs(3));
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Unreachable)));
}

#[test]
fn a_callee_whose_plaa_never_starts_is_unreachable() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    // The daemon answers the ring, but no plaa rings.
    net.computers[1].calls = Calls::new(with_instance(MACS[1], 0xfc), None);
    net.ring(0, 1);
    assert_eq!(net.phase(0), Some(Phase::Calling));
    net.wait(WAKE_WAIT + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Unreachable)));
}

#[test]
fn a_call_whose_other_side_goes_quiet_is_lost() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    net.cut = Some(1);
    net.wait(LOST_AFTER + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::Lost)));
    assert_eq!(net.phase(1), Some(Phase::Ended(Ended::Lost)));
}

#[test]
fn a_call_unheard_a_while_says_so_until_heard_again() {
    let quiet = |net: &Net, index: usize| net.calls(index).call().is_some_and(|call| call.quiet);
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    net.wait(QUIET_AFTER + Duration::from_secs(1));
    assert!(!quiet(&net, 0) && !quiet(&net, 1));
    net.cut = Some(1);
    net.wait(QUIET_AFTER + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::InCall));
    assert!(quiet(&net, 0) && quiet(&net, 1));
    net.cut = None;
    net.wait(ALIVE_EVERY + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::InCall));
    assert!(!quiet(&net, 0) && !quiet(&net, 1));
}

#[test]
fn a_call_given_up_unheard_ends_on_the_other_side_once_it_hears() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    // The callee hangs up while the network is down, its Hang up lost
    // each time it goes.
    net.cut = Some(1);
    let now = net.now;
    net.calls_mut(1).leave(now);
    net.wait(Duration::from_secs(2));
    assert_eq!(net.phase(0), Some(Phase::InCall));
    // Back on the network, the caller's Alive is answered by word that
    // the call is off, rather than kept up.
    net.cut = None;
    net.wait(ALIVE_EVERY + Duration::from_secs(1));
    assert_eq!(net.phase(0), Some(Phase::Ended(Ended::HungUp)));
}

/// What `calls` answers to `payload`, a command to it from MACS[1]'s
/// controller: the status and the payload.
fn answer_to(calls: &mut Calls, payload: &[u8]) -> (u8, Vec<u8>) {
    let command = calls.frame(
        AecpMessageType::VENDOR_UNIQUE_COMMAND,
        wire::SUCCESS,
        calls.controller,
        with_instance(MACS[1], 0xfc),
        9,
        payload,
    );
    assert!(calls.heard(Duration::from_secs(1), MACS[1], &command));
    let mut sent = calls.drain();
    assert_eq!(sent.len(), 1, "one response");
    let (to, bytes) = sent.remove(0);
    assert_eq!(to, MACS[1]);
    let response = VendorUniquePdu::decode(&bytes).unwrap();
    assert_eq!(
        response.header.message_type,
        AecpMessageType::VENDOR_UNIQUE_RESPONSE
    );
    assert_eq!(response.header.sequence_id, 9);
    (response.header.status, response.payload.to_vec())
}

#[test]
fn a_message_not_known_here_is_not_implemented() {
    let mut calls = Calls::new(with_instance(MACS[0], 0xfc), Some("desk".into()));
    let mut payload = wire::command(Kind::Alive, 5, None, None);
    payload[1] = 10;
    let (status, answer) = answer_to(&mut calls, &payload);
    assert_eq!(status, wire::NOT_IMPLEMENTED);
    assert_eq!(wire::common(&answer), Some((10, 5)));
    assert_eq!(answer.len(), atdecc::call::COMMON_LEN);
}

#[test]
fn a_probe_or_ring_to_a_controller_is_not_implemented() {
    let mut calls = Calls::new(with_instance(MACS[0], 0xfc), Some("desk".into()));
    let probe = wire::command(Kind::Probe, 0, None, None);
    assert_eq!(answer_to(&mut calls, &probe).0, wire::NOT_IMPLEMENTED);
    let ring = wire::command(Kind::Ring, 6, Some("pi"), None);
    assert_eq!(answer_to(&mut calls, &ring).0, wire::NOT_IMPLEMENTED);
}

#[test]
fn a_message_too_short_to_read_comes_back_as_bad_arguments() {
    let mut calls = Calls::new(with_instance(MACS[0], 0xfc), Some("desk".into()));
    let payload = wire::command(Kind::Alive, 5, None, None);
    let (status, answer) = answer_to(&mut calls, &payload[..6]);
    assert_eq!(status, wire::BAD_ARGUMENTS);
    assert_eq!(answer, payload[..6]);
}

#[test]
fn a_second_wake_for_one_call_rings_once() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.ring(0, 1);
    let call = net.calls(1).call().unwrap();
    let now = net.now;
    net.calls_mut(1)
        .rung(now, with_instance(MACS[0], 0xfc), MACS[0], call.id, "desk");
    assert!(net.calls_mut(1).drain().is_empty());
    assert_eq!(net.calls(1).call(), Some(call));
}

#[test]
fn only_avb_endpointd_models_are_asked() {
    assert!(may_take_calls(atdecc::EntityModelId(0x8c1f_6436_c001_2345)));
    // An ESP board's, and a Milan device's.
    assert!(!may_take_calls(atdecc::EntityModelId(
        0x8c1f_6436_c030_0001
    )));
    assert!(!may_take_calls(atdecc::EntityModelId(
        0x001b_c50a_c100_0001
    )));
}

#[test]
fn a_name_shown_is_clean_and_short() {
    assert_eq!(name_shown("  desk\ttop \n"), "desktop");
    assert_eq!(name_shown(&"ü".repeat(40)).len(), 64);
    assert!(!name_shown("").is_empty());
}

fn media(index: u8) -> Media {
    Media {
        entity: with_instance(MACS[usize::from(index)], 0x70),
        video: Some((5, StreamFormat(0x0302_0100_0000_0000))),
        audio: Some((2, StreamFormat(0x0205_0220_0080_c000))),
    }
}

#[test]
fn each_side_learns_the_others_streams() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    net.calls_mut(0).set_own(Some(media(0)));
    net.calls_mut(1).set_own(Some(media(1)));
    net.ring(0, 1);
    // The caller's answer to Ringing told the callee its streams.
    assert_eq!(net.calls(1).call().unwrap().peer, Some(media(0)));
    assert_eq!(net.calls(0).call().unwrap().peer, None);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    assert_eq!(net.calls(0).call().unwrap().peer, Some(media(1)));
    assert_eq!(net.phase(0), Some(Phase::InCall));
}

#[test]
fn a_side_with_no_camera_sends_no_video() {
    let mut net = Net::new(&[Some("desk"), Some("pi")]);
    let sound_only = Media {
        video: None,
        ..media(1)
    };
    net.calls_mut(1).set_own(Some(sound_only));
    net.ring(0, 1);
    let now = net.now;
    net.calls_mut(1).answer(now, true);
    net.deliver();
    assert_eq!(net.calls(0).call().unwrap().peer, Some(sound_only));
}

#[test]
fn streams_read_back() {
    let payload = wire::command(Kind::Accept, 9, None, Some(media(1)));
    let read = wire::read(&payload, false).unwrap();
    assert_eq!(read.media, Some(media(1)));
    let payload = wire::response(Kind::Ringing, 9, None, Some(media(0)));
    assert_eq!(wire::read(&payload, true).unwrap().media, Some(media(0)));
}

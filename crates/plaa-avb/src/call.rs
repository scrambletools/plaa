//! Calls between plaa computers on the AVB network, one to one: which
//! computers take calls, ringing one, and answering. Each message is an
//! AECP vendor unique command under Scramble Tools' protocol ID, answered
//! by a response.
//!
//! - **Finding and ringing:** plaa asks each Scramble Tools entity on the
//!   network whether it takes calls (Probe), and rings one (Ring). On
//!   Linux avb-endpointd's entity for the computer answers both, with plaa
//!   open or not, and wakes plaa over D-Bus on a ring, which hands it to
//!   the runtime (`Calls::rung`).
//! - **Everything after:** Ringing, Accept, Decline, Busy, Cancel, Hang
//!   up and Alive pass between the two plaas' controllers. The callee's
//!   Ringing tells the caller where it is; Alive every couple of seconds
//!   tells each that the other is still there.
//!
//! Nothing is sent but these messages: the streams come later.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

use atdecc::aecp::{AecpHeader, VendorUniquePdu};
use atdecc::stream_format::StreamFormat;
use atdecc::{AecpMessageType, EntityId, MacAddress};

/// How often a listed computer is asked again whether it takes calls.
const PROBE_EVERY: Duration = Duration::from_secs(3);

/// How long a computer that answered stays listed without answering
/// again.
const PROBE_KEPT: Duration = Duration::from_secs(10);

/// How long one that never answered goes unasked.
const PROBE_QUIET: Duration = Duration::from_secs(30);

/// How long a command waits for its response before it is sent again,
/// and how many times it is sent in all.
const RETRY_AFTER: Duration = Duration::from_millis(500);
const TRIES: u8 = 3;

/// How long a ring waits for the callee's plaa, which may be starting,
/// to say it rings.
const WAKE_WAIT: Duration = Duration::from_secs(20);

/// How long the callee rings before the caller gives up.
const RING_FOR: Duration = Duration::from_secs(30);

/// How often each side of a call says it is still there, and how long
/// the other goes unheard before the call counts as lost.
const ALIVE_EVERY: Duration = Duration::from_secs(2);
const LOST_AFTER: Duration = Duration::from_secs(10);

/// How long the other side goes unheard in a call before the app says
/// the connection is interrupted: two of its Alives missed.
const QUIET_AFTER: Duration = Duration::from_secs(5);

/// The most bytes of a name, in UTF-8.
pub const NAME_MOST: usize = 64;

/// A computer that takes calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Callable {
    /// Its entity, which rings it.
    pub entity: EntityId,
    pub name: String,
    /// plaa runs there now; otherwise a ring opens it.
    pub open: bool,
}

/// How a call stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Rung, and waiting for the callee's plaa to say it rings.
    Calling,
    /// The callee rings.
    Ringing,
    /// This computer rings, for an answer.
    Incoming,
    /// Answered: both are in the call.
    InCall,
    /// Over, and why.
    Ended(Ended),
}

/// Why a call is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// This side cancelled, declined or hung up.
    Left,
    /// The callee declined.
    Declined,
    /// The callee is in another call, or rung too often just now.
    Busy,
    /// The callee rang for long with no answer.
    NoAnswer,
    /// The callee's computer did not answer the ring, or its plaa did not
    /// start.
    Unreachable,
    /// The callee's computer takes no calls.
    Unavailable,
    /// The caller gave up before this side answered.
    Missed,
    /// The other side hung up.
    HungUp,
    /// The other side went quiet.
    Lost,
}

/// The streams one side of a call sends on, for the other side to bind
/// its own inputs to: its computer's entity, and that entity's video and
/// Call sound outputs, each with the format it sends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Media {
    pub entity: EntityId,
    pub video: Option<(u16, StreamFormat)>,
    pub audio: Option<(u16, StreamFormat)>,
}

/// A call, as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The call's own number, both sides the same.
    pub id: u64,
    /// The other side's name.
    pub name: String,
    /// This side rang.
    pub outgoing: bool,
    pub phase: Phase,
    /// The other side's streams, once it said them: the caller's in its
    /// answer to Ringing, the callee's as it accepts.
    pub peer: Option<Media>,
    /// In the call, the other side has gone unheard a while, as when the
    /// connection is interrupted; unheard for longer, the call is lost.
    pub quiet: bool,
}

/// A call message, after its `u` bit and message number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Probe = 1,
    Ring = 2,
    Ringing = 3,
    Accept = 4,
    Decline = 5,
    Busy = 6,
    Cancel = 7,
    HangUp = 8,
    Alive = 9,
}

impl Kind {
    fn from_number(number: u16) -> Option<Kind> {
        Some(match number {
            1 => Kind::Probe,
            2 => Kind::Ring,
            3 => Kind::Ringing,
            4 => Kind::Accept,
            5 => Kind::Decline,
            6 => Kind::Busy,
            7 => Kind::Cancel,
            8 => Kind::HangUp,
            9 => Kind::Alive,
            _ => return None,
        })
    }
}

/// The messages' wire form, as atdecc's `call` reads and writes it.
pub(crate) mod wire {
    use atdecc::aecp::{AecpHeader, VendorUniquePdu};
    use atdecc::call::{
        CALL_PROTOCOL_ID, COMMON_LEN, CallFlags, CallMessage, CallMessageType, CallStatus,
        CallStream, CallStreams, ProbeAnswer, Ring,
    };
    use atdecc::{AecpMessageType, EntityId};

    use super::{Kind, Media, NAME_MOST};

    pub const PROTOCOL_ID: [u8; 6] = CALL_PROTOCOL_ID;

    /// Statuses, in the AECP header.
    pub const SUCCESS: u8 = CallStatus::SUCCESS.0;
    pub const NOT_IMPLEMENTED: u8 = CallStatus::NOT_IMPLEMENTED.0;
    pub const BAD_ARGUMENTS: u8 = CallStatus::BAD_ARGUMENTS.0;
    pub const NO_RESOURCES: u8 = CallStatus::NO_RESOURCES.0;

    /// A Probe response's flags.
    pub const TAKES_CALLS: u8 = CallFlags::TAKES_CALLS.0;
    pub const APP_OPEN: u8 = CallFlags::APP_OPEN.0;

    /// What a message's payload says.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Payload {
        pub kind: Kind,
        pub call: u64,
        /// A Probe response's flags.
        pub flags: u8,
        /// A Ring command's caller, or a Probe response's computer.
        pub name: Option<String>,
        /// An Accept command's streams, or those of a response to Ringing.
        pub media: Option<Media>,
    }

    fn streams_of(media: Media) -> CallStreams {
        let stream = |end: Option<(u16, atdecc::stream_format::StreamFormat)>| {
            end.map(|(output, format)| CallStream { output, format })
        };
        CallStreams {
            entity: media.entity,
            video: stream(media.video),
            audio: stream(media.audio),
        }
    }

    fn media_of(streams: CallStreams) -> Media {
        let end = |stream: Option<CallStream>| stream.map(|stream| (stream.output, stream.format));
        Media {
            entity: streams.entity,
            video: end(streams.video),
            audio: end(streams.audio),
        }
    }

    /// `media`'s fields, where there are some.
    fn media_fields(media: Option<Media>) -> Vec<u8> {
        let Some(media) = media else {
            return Vec::new();
        };
        let mut out = [0; CallStreams::LEN];
        let length = streams_of(media).encode(&mut out).unwrap_or(0);
        out[..length].to_vec()
    }

    /// `name`, cut to [`NAME_MOST`] bytes where a character ends.
    fn cut(name: &str) -> &str {
        let mut end = name.len().min(NAME_MOST);
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        &name[..end]
    }

    /// The payload of `kind` for `call`, with `fields` after the common
    /// ones.
    fn payload(kind: Kind, call: u64, fields: &[u8]) -> Vec<u8> {
        let message = CallMessage {
            data: fields,
            ..CallMessage::new(CallMessageType(kind as u16), call)
        };
        let mut out = [0; COMMON_LEN + ProbeAnswer::MAX_LEN + CallStreams::LEN];
        let length = message.encode_payload(&mut out).unwrap_or(0);
        out[..length].to_vec()
    }

    /// A command's payload: its name for a Ring, its streams for an
    /// Accept.
    pub fn command(kind: Kind, call: u64, name: Option<&str>, media: Option<Media>) -> Vec<u8> {
        match kind {
            Kind::Ring => {
                let mut fields = [0; Ring::MAX_LEN];
                let length = Ring {
                    name: cut(name.unwrap_or_default()),
                }
                .encode(&mut fields)
                .unwrap_or(0);
                payload(kind, call, &fields[..length])
            }
            Kind::Accept => payload(kind, call, &media_fields(media)),
            _ => payload(kind, call, &[]),
        }
    }

    /// A response's payload: flags and the name for a Probe's, the
    /// caller's streams for one to Ringing.
    pub fn response(
        kind: Kind,
        call: u64,
        probe: Option<(u8, &str)>,
        media: Option<Media>,
    ) -> Vec<u8> {
        match (kind, probe) {
            (Kind::Probe, Some((flags, name))) => {
                let mut fields = [0; ProbeAnswer::MAX_LEN];
                let length = ProbeAnswer {
                    flags: CallFlags(flags),
                    name: cut(name),
                }
                .encode(&mut fields)
                .unwrap_or(0);
                payload(kind, call, &fields[..length])
            }
            (Kind::Ringing, _) => payload(kind, call, &media_fields(media)),
            _ => payload(kind, call, &[]),
        }
    }

    /// `payload` in a command, for atdecc to read: only the payload
    /// counts, the header being the caller's to read.
    fn pdu_of(payload: &[u8]) -> VendorUniquePdu<'_> {
        VendorUniquePdu {
            header: AecpHeader {
                message_type: AecpMessageType::VENDOR_UNIQUE_COMMAND,
                status: 0,
                target_entity_id: EntityId(0),
                controller_entity_id: EntityId(0),
                sequence_id: 0,
            },
            protocol_id: PROTOCOL_ID,
            payload,
        }
    }

    /// A payload's message number and call, where its common fields read,
    /// whether or not the message is one known here.
    pub fn common(payload: &[u8]) -> Option<(u16, u64)> {
        let message = CallMessage::from_pdu(&pdu_of(payload)).ok()?;
        Some((message.message.0, message.call_id))
    }

    /// A response with the common fields alone: to `message`, by its
    /// number, for `call`, as for one not known here.
    pub fn bare(message: u16, call: u64) -> Vec<u8> {
        let reply = CallMessage::new(CallMessageType(message), call);
        let mut out = [0; COMMON_LEN];
        let length = reply.encode_payload(&mut out).unwrap_or(0);
        out[..length].to_vec()
    }

    /// Reads a payload, a command's or a response's: none where it is
    /// short, of version 0, of a message not known, or its fields do not
    /// read.
    pub fn read(payload: &[u8], response: bool) -> Option<Payload> {
        let message = CallMessage::from_pdu(&pdu_of(payload)).ok()?;
        let kind = Kind::from_number(message.message.0)?;
        let (flags, name) = match (kind, response) {
            (Kind::Ring, false) => (0, Some(Ring::decode(message.data).ok()?.name.to_owned())),
            // A Probe answered with a refusal carries no fields.
            (Kind::Probe, true) if message.data.is_empty() => (0, None),
            (Kind::Probe, true) => {
                let answer = ProbeAnswer::decode(message.data).ok()?;
                (answer.flags.0, Some(answer.name.to_owned()))
            }
            _ => (0, None),
        };
        // A peer of version 1 sends no streams: a call with nothing in it.
        let media = match (kind, response) {
            (Kind::Accept, false) | (Kind::Ringing, true)
                if message.data.len() >= CallStreams::LEN =>
            {
                CallStreams::decode(message.data).ok().map(media_of)
            }
            _ => None,
        };
        Some(Payload {
            kind,
            call: message.call_id,
            flags,
            name,
            media,
        })
    }
}

/// A command sent, waiting for its response.
#[derive(Debug, Clone)]
struct Sent {
    to: EntityId,
    mac: MacAddress,
    kind: Kind,
    call: u64,
    payload: Vec<u8>,
    at: Duration,
    tries: u8,
}

/// What plaa knows of a computer it asked.
#[derive(Debug, Clone)]
struct Probed {
    asked: Option<Duration>,
    /// When it last said it takes calls, and as whom.
    answered: Option<(Duration, String, bool)>,
}

/// The call under way, or the last, until the app lets it go.
#[derive(Debug, Clone)]
struct Current {
    call: Call,
    /// The other side's plaa, once known.
    peer: Option<(EntityId, MacAddress)>,
    /// When the phase began, the other side was last heard, and this side
    /// last said it is there.
    since: Duration,
    heard: Duration,
    alive: Option<Duration>,
}

/// A frame to send, to an address.
pub(crate) type Out = (MacAddress, Vec<u8>);

/// plaa's calls, on its controller's ID: what it asks and answers, and
/// what it has heard. Each step takes the time since the runtime began,
/// and queues frames for `drain`.
pub(crate) struct Calls {
    controller: EntityId,
    /// The name it calls as, while calls are on.
    name: Option<String>,
    sequence: u16,
    listing: bool,
    probed: HashMap<EntityId, Probed>,
    current: Option<Current>,
    /// This side's streams, which a call tells the other side.
    own: Option<Media>,
    sent: HashMap<u16, Sent>,
    out: Vec<Out>,
    seed: std::collections::hash_map::RandomState,
}

impl Calls {
    pub(crate) fn new(controller: EntityId, name: Option<String>) -> Self {
        Self {
            controller,
            name,
            sequence: 0,
            listing: false,
            probed: HashMap::new(),
            current: None,
            own: None,
            sent: HashMap::new(),
            out: Vec::new(),
            seed: std::collections::hash_map::RandomState::new(),
        }
    }

    /// This side's streams, as this computer's entity has them now.
    pub(crate) fn set_own(&mut self, own: Option<Media>) {
        self.own = own;
    }

    /// Whether calls are on.
    pub(crate) fn on(&self) -> bool {
        self.name.is_some()
    }

    /// The frames to send now.
    pub(crate) fn drain(&mut self) -> Vec<Out> {
        std::mem::take(&mut self.out)
    }

    /// The computers that take calls, by name.
    pub(crate) fn callable(&self) -> Vec<Callable> {
        let mut found: Vec<Callable> = self
            .probed
            .iter()
            .filter_map(|(entity, probed)| {
                let (_, name, open) = probed.answered.as_ref()?;
                Some(Callable {
                    entity: *entity,
                    name: name.clone(),
                    open: *open,
                })
            })
            .collect();
        found.sort_by(|left, right| {
            (left.name.to_lowercase(), left.entity.0)
                .cmp(&(right.name.to_lowercase(), right.entity.0))
        });
        found
    }

    /// The call, as the app shows it.
    pub(crate) fn call(&self) -> Option<Call> {
        self.current.as_ref().map(|current| current.call.clone())
    }

    /// Whether to ask which computers take calls, as a list of them
    /// shows.
    pub(crate) fn list(&mut self, listing: bool) {
        if listing && !self.listing {
            // Asked again at once, those that never answered too.
            for probed in self.probed.values_mut() {
                probed.asked = None;
            }
        }
        self.listing = listing;
    }

    fn next_sequence(&mut self) -> u16 {
        self.sequence = self.sequence.wrapping_add(1);
        self.sequence
    }

    fn new_call_id(&self, now: Duration) -> u64 {
        let mut hasher = self.seed.build_hasher();
        hasher.write_u64(self.controller.0);
        hasher.write_u128(now.as_nanos());
        hasher.write_u16(self.sequence);
        // 0 is a Probe's.
        hasher.finish().max(1)
    }

    fn frame(
        &self,
        message_type: AecpMessageType,
        status: u8,
        target: EntityId,
        controller: EntityId,
        sequence: u16,
        payload: &[u8],
    ) -> Vec<u8> {
        let pdu = VendorUniquePdu {
            header: AecpHeader {
                message_type,
                status,
                target_entity_id: target,
                controller_entity_id: controller,
                sequence_id: sequence,
            },
            protocol_id: wire::PROTOCOL_ID,
            payload,
        };
        let mut out = vec![0; 1500];
        let length = pdu.encode(&mut out).unwrap_or(0);
        out.truncate(length);
        out
    }

    /// Sends a command, kept until it is answered or given up on.
    fn command(
        &mut self,
        now: Duration,
        to: (EntityId, MacAddress),
        kind: Kind,
        call: u64,
        name: Option<&str>,
    ) {
        let media = (kind == Kind::Accept).then_some(self.own).flatten();
        let payload = wire::command(kind, call, name, media);
        let sequence = self.next_sequence();
        let frame = self.frame(
            AecpMessageType::VENDOR_UNIQUE_COMMAND,
            wire::SUCCESS,
            to.0,
            self.controller,
            sequence,
            &payload,
        );
        self.out.push((to.1, frame));
        self.sent.insert(
            sequence,
            Sent {
                to: to.0,
                mac: to.1,
                kind,
                call,
                payload,
                at: now,
                tries: 1,
            },
        );
    }

    /// Rings `entity`, at `mac`, as `name` lists it: a call starts, unless
    /// one is under way or calls are off.
    pub(crate) fn ring(&mut self, now: Duration, entity: EntityId, mac: MacAddress) {
        if self.busy() {
            return;
        }
        let Some(own) = self.name.clone() else {
            return;
        };
        let name = self
            .probed
            .get(&entity)
            .and_then(|probed| probed.answered.as_ref())
            .map(|(_, name, _)| name.clone())
            .unwrap_or_default();
        let id = self.new_call_id(now);
        self.current = Some(Current {
            call: Call {
                id,
                name,
                outgoing: true,
                phase: Phase::Calling,
                peer: None,
                quiet: false,
            },
            peer: None,
            since: now,
            heard: now,
            alive: None,
        });
        self.command(now, (entity, mac), Kind::Ring, id, Some(own.as_str()));
    }

    /// avb-endpointd woke plaa for a ring: `caller`'s controller, at
    /// `mac`, rings for call `id` as `name`. It rings here, unless a call
    /// is under way, which the caller is told.
    pub(crate) fn rung(
        &mut self,
        now: Duration,
        caller: EntityId,
        mac: MacAddress,
        id: u64,
        name: &str,
    ) {
        if !self.on() {
            return;
        }
        if self
            .current
            .as_ref()
            .is_some_and(|current| current.call.id == id)
        {
            return;
        }
        if self.busy() {
            self.command(now, (caller, mac), Kind::Busy, id, None);
            return;
        }
        self.current = Some(Current {
            call: Call {
                id,
                name: name.to_owned(),
                outgoing: false,
                phase: Phase::Incoming,
                peer: None,
                quiet: false,
            },
            peer: Some((caller, mac)),
            since: now,
            heard: now,
            alive: Some(now),
        });
        self.command(now, (caller, mac), Kind::Ringing, id, None);
    }

    /// Whether a call is under way, not yet over.
    fn busy(&self) -> bool {
        self.current
            .as_ref()
            .is_some_and(|current| !matches!(current.call.phase, Phase::Ended(_)))
    }

    /// Answers the call ringing here.
    pub(crate) fn answer(&mut self, now: Duration, accept: bool) {
        let Some(current) = &self.current else {
            return;
        };
        let (Phase::Incoming, Some(peer)) = (current.call.phase, current.peer) else {
            return;
        };
        let id = current.call.id;
        if accept {
            self.command(now, peer, Kind::Accept, id, None);
            self.enter(now, Phase::InCall);
        } else {
            self.command(now, peer, Kind::Decline, id, None);
            self.end(now, Ended::Left);
        }
    }

    /// Ends the call from this side: cancels a ring, declines one ringing
    /// here, or hangs up.
    pub(crate) fn leave(&mut self, now: Duration) {
        let Some(current) = &self.current else {
            return;
        };
        let id = current.call.id;
        let peer = current.peer;
        let phase = current.call.phase;
        match phase {
            Phase::Incoming => return self.answer(now, false),
            Phase::Calling | Phase::Ringing => {
                // Before the callee's plaa spoke, the cancel waits for its
                // Ringing, answered with one.
                if let Some(peer) = peer {
                    self.command(now, peer, Kind::Cancel, id, None);
                }
            }
            Phase::InCall => {
                if let Some(peer) = peer {
                    self.command(now, peer, Kind::HangUp, id, None);
                }
            }
            Phase::Ended(_) => return,
        }
        self.end(now, Ended::Left);
    }

    /// Lets an ended call go, as its window closes.
    pub(crate) fn dismiss(&mut self) {
        if self
            .current
            .as_ref()
            .is_some_and(|current| matches!(current.call.phase, Phase::Ended(_)))
        {
            self.current = None;
        }
    }

    fn enter(&mut self, now: Duration, phase: Phase) {
        if let Some(current) = &mut self.current {
            current.call.phase = phase;
            current.since = now;
        }
    }

    fn end(&mut self, now: Duration, why: Ended) {
        self.enter(now, Phase::Ended(why));
    }

    /// The current call, where it is `id` and not over.
    fn live(&self, id: u64) -> Option<&Current> {
        self.current.as_ref().filter(|current| {
            current.call.id == id && !matches!(current.call.phase, Phase::Ended(_))
        })
    }

    /// A frame plaa's socket heard, from `source`: whether it was a call
    /// message, which the controller then needs not see.
    pub(crate) fn heard(&mut self, now: Duration, source: MacAddress, bytes: &[u8]) -> bool {
        let Ok(pdu) = VendorUniquePdu::decode(bytes) else {
            return false;
        };
        if pdu.protocol_id != wire::PROTOCOL_ID {
            return false;
        }
        let header = pdu.header;
        match header.message_type {
            AecpMessageType::VENDOR_UNIQUE_COMMAND
                if header.target_entity_id == self.controller =>
            {
                self.command_heard(now, source, header, pdu.payload);
                true
            }
            AecpMessageType::VENDOR_UNIQUE_RESPONSE
                if header.controller_entity_id == self.controller =>
            {
                self.response_heard(now, header, pdu.payload);
                true
            }
            _ => false,
        }
    }

    /// Answers a command to plaa's controller, and acts on it.
    fn command_heard(
        &mut self,
        now: Duration,
        source: MacAddress,
        header: AecpHeader,
        payload: &[u8],
    ) {
        let read = wire::read(payload, false);
        // A message whose common fields read but which does not: one not
        // known here, or a Ring with a name that does not read.
        let unknown = read.is_none().then(|| wire::common(payload)).flatten();
        let status = match &read {
            None if unknown.is_some() => wire::NOT_IMPLEMENTED,
            None => wire::BAD_ARGUMENTS,
            // Only the computer's entity takes Probe and Ring.
            Some(read) if matches!(read.kind, Kind::Probe | Kind::Ring) => wire::NOT_IMPLEMENTED,
            Some(_) if !self.on() => wire::NOT_IMPLEMENTED,
            Some(_) => wire::SUCCESS,
        };
        // The caller's answer to Ringing tells the callee its streams.
        let media = read
            .as_ref()
            .filter(|read| read.kind == Kind::Ringing)
            .and_then(|read| self.live(read.call))
            .filter(|current| current.call.outgoing)
            .and(self.own);
        let answer = match (&read, unknown) {
            (Some(read), _) => wire::response(read.kind, read.call, None, media),
            (None, Some((message, call))) => wire::bare(message, call),
            // Common fields that do not read go back as they came.
            (None, None) => payload.to_vec(),
        };
        let frame = self.frame(
            AecpMessageType::VENDOR_UNIQUE_RESPONSE,
            status,
            header.target_entity_id,
            header.controller_entity_id,
            header.sequence_id,
            &answer,
        );
        self.out.push((source, frame));
        let Some(read) = read.filter(|_| status == wire::SUCCESS) else {
            return;
        };
        let from = (header.controller_entity_id, source);
        let id = read.call;
        let Some(current) = self.live(id) else {
            // A call over, or never known here, that the other side still
            // rings, answers or keeps: it is told the call is off. Alive
            // answered alone would keep the other side's call going after
            // this side gave it up unheard.
            if matches!(read.kind, Kind::Ringing | Kind::Accept | Kind::Alive) {
                self.command(now, from, Kind::Cancel, id, None);
            }
            return;
        };
        let phase = current.call.phase;
        let outgoing = current.call.outgoing;
        if let Some(current) = &mut self.current {
            current.heard = now;
            current.call.quiet = false;
        }
        match (read.kind, phase) {
            (Kind::Ringing, Phase::Calling) if outgoing => {
                if let Some(current) = &mut self.current {
                    current.peer = Some(from);
                    current.alive = Some(now);
                }
                self.enter(now, Phase::Ringing);
            }
            (Kind::Accept, Phase::Calling | Phase::Ringing) if outgoing => {
                if let Some(current) = &mut self.current {
                    current.peer = Some(from);
                    current.call.peer = read.media;
                }
                self.enter(now, Phase::InCall);
            }
            (Kind::Decline, Phase::Calling | Phase::Ringing) => self.end(now, Ended::Declined),
            (Kind::Busy, Phase::Calling | Phase::Ringing) => self.end(now, Ended::Busy),
            (Kind::Cancel, Phase::Incoming) => self.end(now, Ended::Missed),
            (Kind::HangUp | Kind::Cancel, Phase::InCall) => self.end(now, Ended::HungUp),
            (Kind::HangUp | Kind::Cancel, Phase::Calling | Phase::Ringing) => {
                self.end(now, Ended::Declined);
            }
            (Kind::HangUp, Phase::Incoming) => self.end(now, Ended::Missed),
            _ => {}
        }
    }

    /// Acts on a response to a command plaa sent.
    fn response_heard(&mut self, now: Duration, header: AecpHeader, payload: &[u8]) {
        let Some(sent) = self.sent.remove(&header.sequence_id) else {
            return;
        };
        let status = header.status;
        let read = wire::read(payload, true);
        if sent.kind == Kind::Probe {
            let probed = self.probed.entry(sent.to).or_insert(Probed {
                asked: Some(now),
                answered: None,
            });
            probed.answered = match read {
                Some(read) if status == wire::SUCCESS && read.flags & wire::TAKES_CALLS != 0 => {
                    let name = read.name.unwrap_or_default();
                    Some((now, name, read.flags & wire::APP_OPEN != 0))
                }
                _ => None,
            };
            return;
        }
        let Some(current) = self.live(sent.call) else {
            return;
        };
        let phase = current.call.phase;
        if current.peer.is_some_and(|peer| peer.0 == sent.to)
            && let Some(current) = &mut self.current
        {
            current.heard = now;
            current.call.quiet = false;
        }
        // The caller's answer to Ringing says its streams.
        if sent.kind == Kind::Ringing
            && status == wire::SUCCESS
            && let Some(media) = read.as_ref().and_then(|read| read.media)
            && let Some(current) = &mut self.current
        {
            current.call.peer = Some(media);
        }
        match (sent.kind, status) {
            (Kind::Ring, wire::SUCCESS) => {}
            (Kind::Ring, wire::NO_RESOURCES) => self.end(now, Ended::Busy),
            (Kind::Ring, _) => self.end(now, Ended::Unavailable),
            // The other side's plaa no longer has the call.
            (Kind::Ringing, status) if status != wire::SUCCESS => self.end(now, Ended::Missed),
            (Kind::Accept | Kind::Alive, status)
                if status != wire::SUCCESS && phase != Phase::Calling =>
            {
                self.end(now, Ended::Lost);
            }
            _ => {}
        }
    }

    /// Runs the timers: asks which computers take calls among the
    /// `candidates`, sends again what went unanswered, says this side is
    /// there, and gives up on what took too long.
    pub(crate) fn turn(&mut self, now: Duration, candidates: &[(EntityId, MacAddress)]) {
        self.retry(now);
        self.probe(now, candidates);
        self.keep_call(now);
    }

    fn retry(&mut self, now: Duration) {
        let due: Vec<u16> = self
            .sent
            .iter()
            .filter(|(_, sent)| now >= sent.at + RETRY_AFTER)
            .map(|(sequence, _)| *sequence)
            .collect();
        for sequence in due {
            let Some(mut sent) = self.sent.remove(&sequence) else {
                continue;
            };
            if sent.tries >= TRIES {
                self.unanswered(now, &sent);
                continue;
            }
            sent.tries += 1;
            sent.at = now;
            let frame = self.frame(
                AecpMessageType::VENDOR_UNIQUE_COMMAND,
                wire::SUCCESS,
                sent.to,
                self.controller,
                sequence,
                &sent.payload,
            );
            self.out.push((sent.mac, frame));
            self.sent.insert(sequence, sent);
        }
    }

    /// A command that was never answered.
    fn unanswered(&mut self, now: Duration, sent: &Sent) {
        if sent.kind == Kind::Probe {
            if let Some(probed) = self.probed.get_mut(&sent.to) {
                probed.answered = None;
            }
            return;
        }
        if self.live(sent.call).is_none() {
            return;
        }
        match sent.kind {
            Kind::Ring => self.end(now, Ended::Unreachable),
            Kind::Ringing => self.end(now, Ended::Missed),
            Kind::Accept => self.end(now, Ended::Lost),
            _ => {}
        }
    }

    fn probe(&mut self, now: Duration, candidates: &[(EntityId, MacAddress)]) {
        // Those gone from the network leave the list.
        self.probed
            .retain(|entity, _| candidates.iter().any(|(candidate, _)| candidate == entity));
        for probed in self.probed.values_mut() {
            if probed
                .answered
                .as_ref()
                .is_some_and(|(at, _, _)| now > *at + PROBE_KEPT)
            {
                probed.answered = None;
            }
        }
        if !self.listing || !self.on() {
            return;
        }
        for &(entity, mac) in candidates {
            let outstanding = self
                .sent
                .values()
                .any(|sent| sent.kind == Kind::Probe && sent.to == entity);
            let probed = self.probed.entry(entity).or_insert(Probed {
                asked: None,
                answered: None,
            });
            let every = if probed.answered.is_some() {
                PROBE_EVERY
            } else {
                PROBE_QUIET
            };
            if outstanding || probed.asked.is_some_and(|asked| now < asked + every) {
                continue;
            }
            probed.asked = Some(now);
            self.command(now, (entity, mac), Kind::Probe, 0, None);
        }
    }

    fn keep_call(&mut self, now: Duration) {
        let Some(current) = self.current.clone() else {
            return;
        };
        let id = current.call.id;
        let quiet = current.call.phase == Phase::InCall && now >= current.heard + QUIET_AFTER;
        if let Some(current) = &mut self.current {
            current.call.quiet = quiet;
        }
        match current.call.phase {
            Phase::Calling if now >= current.since + WAKE_WAIT => {
                self.end(now, Ended::Unreachable);
                return;
            }
            Phase::Ringing if now >= current.since + RING_FOR => {
                if let Some(peer) = current.peer {
                    self.command(now, peer, Kind::Cancel, id, None);
                }
                self.end(now, Ended::NoAnswer);
                return;
            }
            Phase::Ringing | Phase::Incoming | Phase::InCall
                if now >= current.heard + LOST_AFTER =>
            {
                let why = if current.call.phase == Phase::Incoming {
                    Ended::Missed
                } else {
                    Ended::Lost
                };
                self.end(now, why);
                return;
            }
            Phase::Ended(_) | Phase::Calling => return,
            _ => {}
        }
        if let Some(peer) = current.peer
            && current.alive.is_none_or(|alive| now >= alive + ALIVE_EVERY)
        {
            if let Some(current) = &mut self.current {
                current.alive = Some(now);
            }
            self.command(now, peer, Kind::Alive, id, None);
        }
    }
}

/// The address of a MAC-based entity ID, as avb-endpointd's entities and
/// plaa's controller make theirs: the ID less its middle two octets.
pub fn mac_of(entity: EntityId) -> MacAddress {
    let [a, b, c, _, _, d, e, f] = entity.0.to_be_bytes();
    MacAddress([a, b, c, d, e, f])
}

/// Whether an entity's model is one that may take calls, under Scramble
/// Tools' MA-S: one of avb-endpointd's, whose entities take them for the
/// apps on their computers, or plaa's own on a Mac, from revision 6.
pub(crate) fn may_take_calls(model: atdecc::EntityModelId) -> bool {
    let daemon = model.0 & 0xffff_ffff_ff01_0000 == 0x8c1f_6436_c001_0000;
    let plaa = model.0 & !0xff == PLAA_MAC_MODEL && model.0 & 0xff >= 6;
    daemon || plaa
}

/// plaa's own entity model on a Mac, its revision left out.
const PLAA_MAC_MODEL: u64 = 0x8c1f_6436_c020_0000;

/// Whether an entity of `model` sends video only in a call: plaa's own on
/// a Mac, which has no camera to send otherwise.
pub(crate) fn video_in_calls_only(model: atdecc::EntityModelId) -> bool {
    model.0 & !0xff == PLAA_MAC_MODEL
}

/// This computer's name, which calls show where none is set, and a Mac's
/// entity takes: on a Mac, the one System Settings gives it, as an app
/// the Finder or launchd starts has no COMPUTERNAME or HOSTNAME.
pub fn computer_name() -> String {
    #[cfg(target_os = "linux")]
    {
        avb_endpointd::config::computer_name()
    }
    #[cfg(target_os = "macos")]
    {
        mac_computer_name().unwrap_or_else(|| "This computer".into())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "This computer".into())
    }
}

/// The Mac's name, as Sharing in System Settings shows it.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn mac_computer_name() -> Option<String> {
    use std::ptr::NonNull;

    use objc2_core_foundation::{CFRetained, CFString};

    #[link(name = "SystemConfiguration", kind = "framework")]
    unsafe extern "C" {
        fn SCDynamicStoreCopyComputerName(
            store: *const std::ffi::c_void,
            encoding: *mut u32,
        ) -> *const CFString;
    }
    // SAFETY: with no store, the system's own is read; no encoding is
    // asked back.
    let name = unsafe { SCDynamicStoreCopyComputerName(std::ptr::null(), std::ptr::null_mut()) };
    // SAFETY: the copy is handed over retained, or none.
    let name = unsafe { CFRetained::from_raw(NonNull::new(name.cast_mut())?) };
    let name = name.to_string();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The name calls show this computer by: `typed`, or the computer's own
/// where it is empty, without control characters, trimmed and cut to
/// [`NAME_MOST`] bytes where a character ends.
pub fn name_shown(typed: &str) -> String {
    let clean = |text: &str| -> String {
        let text: String = text.chars().filter(|char| !char.is_control()).collect();
        let text = text.trim();
        let mut end = text.len().min(NAME_MOST);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text[..end].trim_end().to_owned()
    };
    let typed = clean(typed);
    if typed.is_empty() {
        clean(&computer_name())
    } else {
        typed
    }
}

/// What avb-endpointd's wake for a ring says, its parameter read:
/// `<interface>:<controller>:<call>:<mac>:<name>`, in hex but the
/// interface and the name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rung {
    pub interface: String,
    pub caller: EntityId,
    pub call: u64,
    pub mac: MacAddress,
    pub name: String,
}

impl Rung {
    pub fn parse(text: &str) -> Option<Rung> {
        let mut parts = text.splitn(5, ':');
        let interface = parts.next()?.to_owned();
        let hex = |part: &str, digits: usize| {
            (part.len() == digits)
                .then(|| u64::from_str_radix(part, 16).ok())
                .flatten()
        };
        let caller = EntityId(hex(parts.next()?, 16)?);
        let call = hex(parts.next()?, 16)?;
        let mac = hex(parts.next()?, 12)?.to_be_bytes();
        let name = parts.next()?;
        if interface.is_empty() || name.len() > NAME_MOST {
            return None;
        }
        Some(Rung {
            interface,
            caller,
            call,
            mac: MacAddress([mac[2], mac[3], mac[4], mac[5], mac[6], mac[7]]),
            name: name.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests;

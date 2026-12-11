# ADR 0002: WebRTC for internet calls

Date: 2026-12-10. Status: proposed.

## Decision

Make calls over the internet with str0m, a WebRTC library without its
own threads or sockets, driven by a thread of plaa's own: plaa opens the
sockets, gathers the candidates, runs a TURN client and keeps the jitter
buffer, and str0m does ICE, DTLS-SRTP, RTP and RTCP, and the bandwidth
estimate. Pictures and sound are coded and decoded through FFmpeg, as
everything else in plaa is. Echo cancellation, noise suppression and
level come from WebRTC's own audio processing, through sonora, its port
to Rust.

## Options considered

| Library | License | Outcome |
|---|---|---|
| str0m 0.26 | MIT or Apache-2.0 | Chosen |
| webrtc-rs (`webrtc` and `rtc` 0.21) | MIT or Apache-2.0 | Close second: rewritten in 2026 around a core without sockets of its own, with a TURN client and a jitter buffer, but its bandwidth estimate and pacer are new in 0.21, it does DTLS 1.2 only, and almost every change is one person's. Its `rtc-turn` can serve as str0m's TURN client |
| Google's libwebrtc, through LiveKit's `libwebrtc` and `webrtc-sys` | Apache-2.0 bindings, BSD library | Rejected: the whole of Google's stack, its NetEq jitter buffer and audio processing included, but it codes pictures itself, beside plaa's FFmpeg, its build downloads a prebuilt static library, and building it ourselves takes Chromium's tools |
| GStreamer's webrtcbin | LGPL, MPL-2.0 plugins | Rejected, as in ADR 0001: GStreamer to bundle on Windows and macOS beside FFmpeg |
| libdatachannel | MPL-2.0 | Rejected: no bandwidth estimate, and its Rust bindings are made for data channels |

| Echo, noise and level | License | Outcome |
|---|---|---|
| sonora 0.3, WebRTC's audio processing (AEC3, noise suppression, AGC2) in Rust | BSD-3-Clause | Chosen, after a trial against recordings |
| `webrtc-audio-processing` 2.1, the C++ of freedesktop's release | BSD-3-Clause | Kept as the measure for sonora, and the way out if it falls short; its CI covers Linux and macOS only |
| The system's voice processing: macOS's voice processing I/O unit, Windows' communications mode | the systems' | Rejected: on macOS sound must play through that unit and it turns other programs down while it runs; on Windows echo cancellation is there only if the device's driver brings it |
| speexdsp | BSD-3-Clause | Rejected: a weaker echo canceller, and its Rust crate is unmaintained |

## Reasons

- str0m leaves threads and sockets to plaa, as avb-media's runtime keeps
  its own, and takes coded pictures and sound, so the encoders and
  decoders the AVB calls use serve here too.
- Its bandwidth estimate follows libwebrtc's (transport-wide feedback,
  the trendline, loss, probing and a pacer), with NACK, RTX and key
  picture requests, and it packetizes H.264, VP8, VP9, AV1 and Opus.
- Its DTLS, 1.2 and 1.3, is its own Rust crate (dimpl), with aws-lc-rs,
  already in plaa's tree through rustls, for the cryptography; it builds
  on all of plaa's systems with Cargo alone.
- It runs in production in Lookback's media server and Firezone's
  connections.
- Echo cancellation in plaa itself works the same on every system, takes
  what plaa plays as its reference, and leaves other programs' sound
  alone.

## Consequences

- plaa writes what str0m leaves out: the sockets on each interface, STUN
  to learn its outside address, a TURN client (or `rtc-turn`), an
  adaptive jitter buffer for sound, and the encoders' rate set from the
  estimate.
- sonora is young and mostly one person's work: it is tried against
  recordings of real calls and against the C++ before calls depend on
  it.
- str0m does not resolve the `.local` names browsers give their own
  addresses; that matters only once a browser can join a call.

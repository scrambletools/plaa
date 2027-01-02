# plaa: design and plan

plaa is a fast, open source media player for Linux, Windows and macOS,
similar to QuickTime Player and IINA. It plays nearly any video or audio
file or stream through FFmpeg, and shares its look and its stack with
[prev](https://github.com/scrambletools/prev) and
[triib](https://github.com/scrambletools/triib) through
[scramble-ui](https://github.com/scrambletools/scramble-ui). The
[README](../README.md) lists what it does today; this document covers how
it is built, what it will do, and in what order.

## Guiding priorities

1. Open source: plaa and every dependency are open source, checked in CI.
2. Performance: instant open, smooth playback of large videos on modest
   machines, low latency controls.
3. Small footprint: few dependencies, a lean binary and memory use.

QuickTime Player and IINA are the reference for features and behaviour,
unless something is not possible on one of the systems plaa runs on; the
look follows Material Design 3, as in prev.

## Decisions

| Area | Decision |
|---|---|
| License | GPL-3.0-or-later, so packages can bundle a full FFmpeg build, GPL parts included; avb-media and scramble-media are MIT OR Apache-2.0, as other apps use them |
| Platforms | Linux (Wayland first, X11 supported), Windows 10 and 11, macOS 15 and later on Apple Silicon and Intel, the oldest the FFmpeg it carries there is built for |
| Language | Rust, stable toolchain, edition 2024, minimum Rust 1.95 |
| GUI | iced 0.14 with scramble-ui's Material 3 components; the picture through a wgpu shader widget of plaa's own |
| Media engine | FFmpeg's libraries (libavformat, libavcodec, libavfilter, libswresample, libswscale) through `ffmpeg-next`, all inside `scramble-media` ([ADR 0001](decisions/0001-media-engine.md)) |
| Hardware decoding | Through FFmpeg: VAAPI, then CUDA, then Vulkan on Linux, where NVIDIA's VAAPI driver waits until last, as it copies pictures out several times slower than CUDA; D3D11VA, CUDA, then DXVA2 on Windows; VideoToolbox on macOS. AV1 through FFmpeg's own decoder on graphics cards, dav1d on the processor. Pictures are copied to reused memory and converted on the graphics card; the processor takes over when no device opens |
| Sound out | cpal: the sound server on Linux through the PulseAudio protocol, which PipeWire speaks too, asked for 50 ms of buffering, and ALSA without a server; WASAPI on Windows, Core Audio on macOS. The device's clock drives playback; Settings picks the device |
| Color | Y'CbCr to RGB in the shader, BT.601, BT.709 and BT.2020, limited and full range, 8 to 16 bits. PQ and HLG are tone mapped for standard screens, BT.2020 mapped to BT.709 |
| Subtitles | Text subtitles (SubRip, WebVTT, MP4 text and the rest FFmpeg reads) drawn by plaa; ASS and SSA drawn as styled by libass, loaded as plaa runs, with the file's fonts; Blu-ray, DVD and DVB picture subtitles. Both kinds of picture are laid over the video in its shader, and fit and shrink with it |
| Windows | One window per file, one running instance; a start window when nothing is open |
| Overlay | M3 floating toolbars over the picture, or a sound file's cover, by default, hiding once the pointer rests (2 s, adjustable) or leaves the window; the toolbar or Settings docks them |
| Editing | Not destructive: an edit is the file's clips in order and a turn and flip, played as it will be and kept until exported, as QuickTime Player keeps it until saved |
| Export | Re-encoded through FFmpeg: NVENC, AMF or Quick Sync where they open, VAAPI on Linux, VideoToolbox on macOS, else x264, x265 and SVT-AV1, in MP4 with AAC sound (Apple's encoder on macOS); sound alone as AAC, MP3 or Opus at a bit rate chosen, or FLAC, ALAC or WAV in 16 or 24 bits |
| Web pages | yt-dlp, run as a program of its own when it is installed, not bundled: it follows the sites' changes faster than plaa could; its JSON names the streams, which FFmpeg plays |
| Settings | `~/.config/plaa.toml` (`%APPDATA%\plaa\plaa.toml`, `~/Library/Application Support/plaa/plaa.toml`), with a `[keys]` table as prev's; where files were left off in the state folder |
| Interface languages | Fluent files in `i18n/`, English first, and the 38 languages prev has |
| Assistant and MCP | As prev: one tool registry for MCP clients (`plaa --mcp`) and an assistant panel with the user's own model |
| AVB and Milan | plaa's Milan entity in avb-endpointd on Linux, the daemon that runs every entity on the computer, and the Mac's own entity on macOS, with the `atdecc`, `avb-net` and `avb-stream` crates of scrambletools/avb and `avb-endpointd` of scrambletools/Linux-AVB-Endpoint from crates.io: a talker of what plays, and a listener to play or record a stream. gptpd, shared with triib, on Linux; audio (AAF, AM824), and on Linux IEEE 1722 video to watch, CVF's H.264 and MJPEG and RVF's raw 4:2:2 and 4:2:0, which plaa reserves and receives itself |
| Video calls | One to one between plaa computers on an AVB network: AECP vendor unique messages to find and ring a computer, avb-endpointd answering for plaa and waking it, the camera's own coding over CVF and the microphone over AAF ([Video calls](#video-calls)). Moved to foon, an app of their own ([Internet calls](#internet-calls), stage 0) |
| Distribution | A .deb for each Debian and Ubuntu release and an .rpm for Fedora's, each built against its FFmpeg, a PKGBUILD, an MSI and zip for Windows and an installer package for macOS ([Releasing](RELEASING.md)); no AppImage, Flatpak or plain archive for Linux, as none can grant the raw socket capability AVB needs |

## Scope

Playback as QuickTime Player and IINA have it, and beyond them:

- trimming, splitting, rotating and exporting, as QuickTime's Edit menu;
- streams and web video: HTTP, HLS, DASH, RTSP and SRT through FFmpeg,
  and web pages through yt-dlp when it is installed;
- an audio visualizer for files without pictures;
- casting to Chromecast and DLNA/UPnP renderers;
- recording from a microphone, a camera, the screen and AVB streams;
- being an AVB/Milan talker and listener;
- two-person video calls between computers on an AVB network, moved
  to foon;
- the assistant panel and MCP server prev has.

Not in scope: a media library, DVD and Blu-ray menus, and editing
beyond trimming and splitting.

## Milestones

1. **Playback core** (done): FFmpeg reading and decoding on threads,
   hardware decoding, sound with the device's clock, pictures drawn by the
   shader with HDR tone mapping, seeking, speed with the pitch kept, the
   floating and docked controls, audio and subtitle tracks, text
   subtitles, the inspector, saved frames, resuming, Settings, one
   running instance, CI on the three systems.
2. **Playback complete** (done): playlists (files opened or dropped
   together, M3U and PLS lists, the folder's other files), chapters on
   the timeline, subtitle files beside the video, thumbnails over the
   timeline, A-B loops, picture in picture, choosing the output device,
   the system's media controls (MPRIS, SMTC and Now Playing), keeping the
   screen awake, picture subtitles and ASS styling (libass), drag and
   drop on Wayland (prev's smithay-clipboard patch), the macOS menu bar,
   and title bars in plaa's colors on Windows and macOS.
3. **Network** (done): web pages through yt-dlp, their picture and
   sound read as two streams in step, and playlists; choosing a
   stream's quality, by default as tall as the screen; buffering ahead,
   waiting to read on, and a spinner while it waits; recent addresses.
4. **Edit and export** (done): trim, split and arrange clips, rotate and
   flip, with undo, the edit playing without gaps; export to H.264,
   HEVC or AV1, as edited and made smaller, on hardware encoders where
   they open, or the sound alone, compressed or lossless.
5. **Recording** (done): microphone, screen (the ScreenCast portal and
   PipeWire on Linux, Windows.Graphics.Capture on Windows,
   ScreenCaptureKit on macOS), camera (FFmpeg's device inputs); AVB
   streams with the entity, in milestone 7.
6. **Visualizer** (done): a spectrum of what is heard and the file's
   waveform under a sound file's cover, a scene in three dimensions
   filling the window, or the cover alone.
7. **AVB and Milan** (done): the entity, its talker and listener, a
   controller to connect talkers and listeners, and AVB Lite, through
   triib's entity service or on plaa's own participants with avb's
   avb-lite crate.
8. **Casting** (done): DLNA/UPnP renderers and Chromecasts.
9. **Assistant and MCP** (done): the MCP server, `plaa --mcp`, with
   prev's consent prompts, and the assistant panel, both on one tool
   registry.
10. **Release** (done): packages for each system, with installer tests
    (`docs/RELEASING.md`), translations (38 languages), signing, and the
    website, plaa.run.
11. **Video calls** (built, moved to foon): finding and ringing
    the other plaa computers on the AVB network; then sound and picture
    both ways between Linux computers; then the Mac
    ([Video calls](#video-calls)).

## Architecture

### Workspace

```
crates/
  plaa/          the app: iced windows, the picture's shader, controls,
                 Settings, dialogs, single instance
  plaa-store/    settings, where files were left off, atomic writes
```

Then `plaa-cast` (casting: SSDP and mDNS to
find DLNA renderers and Chromecasts, a small HTTP server for the file,
AVTransport and RenderingControl over SOAP for DLNA, CASTV2 over TLS
for Chromecasts) and `plaa-assist` (the
assistant's chats with a language model, through rig, as prev's).
plaa's AVB and Milan code, `avb-media`, MIT OR Apache-2.0 and shared
with foon, comes from Linux-AVB-Endpoint, beside avb-endpointd. The
engine, `scramble-media` (FFmpeg reading and decoding, sound out, the
clock, pictures and subtitles for the interface), MIT OR Apache-2.0 and
also shared with foon, has a repository of its own.

### Engine

A `Player` plays one source. Opening it starts a reading thread, which
opens the source with FFmpeg (an interrupt callback lets closing cut a
stalled network read short), reads its streams and starts a thread per
decoder. A web page is read by yt-dlp first, when it is installed: plaa
picks the best format the chosen quality allows from what yt-dlp ranks,
and when the site keeps sound apart, as YouTube does, opens it as a
second input, read in step with the picture's. Streams no decoder takes
are skipped, so an HLS stream fetches one of its qualities.

- **Reading**: reads packets and hands each to its stream's queue,
  keeping a second or so ahead of a file and up to 30 seconds ahead of a
  stream, and takes commands: seeks and track changes. Text subtitles
  are small enough to decode here.
- **Video**: decodes, on the graphics card when it can, copies hardware
  pictures into memory it reuses (at 8K, fresh memory for each picture
  costs the system more than the copy), converts the few formats the shader does not read
  with swscale, and queues six pictures ahead of the clock.
- **Audio**: decodes and runs a filter graph (`atempo` for speed with
  the pitch kept, then `aformat` for the device's rate, channels and
  float samples), queueing 400 ms ahead.
- **Output**: cpal's callback plays the queue and sets the clock to the
  media time of what it plays, heard after the device's latency.

The clock follows the sound while there is sound: it stalls while sound
is missing, after a seek or while a stream buffers, so pictures wait
rather than run ahead. With no sound device, the sound goes to a silent
output that takes it in time, so playback goes on as with one. Without
sound, it starts from the first picture after a seek and runs on the
system's clock. Once the source runs out, after a seek and when it
opens, the clock also waits for the source to read 2 seconds ahead, so a
slow network pauses playback once rather than every moment. Every seek
bumps a serial that packets, pictures and samples carry, so anything
from before it is dropped wherever it is. Exact seeks also drop what
decodes before the target.

An edit plays as it will be. Its clips, joined where one carries on
the next in the file, are parts the reader reads one after another,
seeking to the next once every stream playing has read past the end of
this one, by decoding time where packets have it. Packets carry their
part, so the decoders know where each picture and sound goes in the
edited time: a decoder drains itself at the end of a part, pictures
keep within it by their middle and sound to the sample, and the clock,
seeks and the position all count in the edited time, so the parts play
one after another without a gap.

Dragging the timeline holds the clock and seeks exactly, so the picture
only moves the way the handle does; seeking to keyframes instead would
show each keyframe before the frames after it, rocking back and forth.
Ahead of the picture, with no keyframe between in the file's index, the
target moves on and decoding carries on to it, which keeps up with the
handle; otherwise one seek at a time, the next once the last one's
picture shows, to the handle's latest position. Letting go lands on the
handle and lets the clock go on.

### Export

An export runs on a thread of its own, from its own reading of the file:
each part of the edit is read in turn, as in playback, its pictures and
sound kept within it and stamped with the edited time. Pictures, copied
out of graphics memory when decoded there, go through a filter graph
that flips, turns and sizes them for the encoder, and sound through one
that resamples it and cuts it into the encoder's frames, filling gaps
between parts. The encoder is the first of the system's that opens for
the format and size, so a card that cannot take 8K H.264 leaves it to
the processor; the dialog asks the same way, so it says which. Ten bit
pictures stay ten bits, but a card that encodes only eight, as AMD's
with older drivers, takes them in eight unless they are HDR. What it
writes goes to a hidden file beside the one chosen, renamed once done,
and removed if it is stopped.

### Recording

A recording window opens its input device at once, so its meter moves
before recording starts: the device's callback, on cpal's thread, notes
each channel's peak and, while recording, queues its samples. A thread
of the recording's own takes them through the same filter graph and
encoder as exporting sound alone, timestamped by the samples counted,
into a hidden file renamed once stopped; the window then plays it. The
sound server lists what each output plays as an input too, offered
apart from microphones.

Many microphones are quiet even at their full gain: a USB one here
peaks at −20 dB. The callback makes the samples louder by the gain
Settings keep for that input, up to 30 dB, held within full scale,
before noting peaks or queueing them, so the meter shows the level
recorded, every recording takes it, and the slider works while
recording. "Level automatically" puts FFmpeg's dynaudnorm first in the
sound graph (frames of 200 ms over about three seconds, up to twenty
times louder, peaks 3 dB below full as encoders overshoot), chosen as
a recording starts.

A screen recording on Linux asks the ScreenCast portal, whose picker is
the desktop's own, for a screen, window or region with the pointer in
it, then reads the stream it shares through PipeWire on a thread of its
own. A still screen sends no pictures, so while not recording one is
kept every quarter second, and the last one kept starts the recording.
Once Record is pressed, the encoder opens first (NVENC takes a fifth of
a second), then the pictures and the sound are taken from that moment:
each picture is copied out of PipeWire's buffer, timed in microseconds
as it came, made BT.709 limited range in the filter graph (encoders
that take RGB convert it as they please, NVENC by BT.601) and encoded
with the export's encoders, software ones at their quick presets. The
sound is the chosen input's, taken from its callback as a sound
recording takes it. The last picture is repeated where the recording
ends. Stopping sharing from the desktop ends the recording, saved as
it is; closing the window ends the portal's session, or the compositor
would keep copying the screen.

A screen sends as many pictures as it refreshes, 120 or more a second
on some, while it changes. A recording keeps at most the rate chosen
(60 by default), skipping the rest before they are copied: credit for
a picture builds with time, one is kept once there is three quarters
of a picture's, and up to a quarter more carries over. So a screen as
fast as the rate keeps every picture though they come a few
milliseconds early or late, a faster one keeps them evenly spaced, and
a still screen saves nothing up. Measured at 3840×1080 from a 120
picture source: NVENC keeps every picture at any rate; x264 drops none
at 60 and about one in fifteen at 120. Pictures dropped because the
encoder fell behind, with eight waiting, are counted and shown beside
the size.

Recording a screen or a region would show the recording window, so it
closes first, after a warning saying how to stop: no system lets a
Wayland window hide itself (Hyprland ignores minimizing), so the window
goes and the recorder lives on without one. The recording begins 0.8
seconds later, once the window has gone; of the pictures until then,
only the last is kept, to begin it. A red dot in the tray, a
StatusNotifierItem of plaa's own, stops it when clicked, and so does
opening plaa again, which tells the running plaa; the warning names
only the second where no tray is shown. Once saved, a new window plays
the recording. Other plaa windows stay, so a video plaa plays can be
recorded.

On Windows there is no picker of the system's that names what it picked
in a way FFmpeg takes, so plaa lists the screens, in the order Windows
lists them, which gfxcapture numbers them by, and the windows Alt+Tab
would show, but its own and minimized ones; the menu lists them again
each time it opens. FFmpeg's gfxcapture (Windows.Graphics.Capture, from
FFmpeg 8) captures either, with the pointer, on the graphics card;
hwdownload brings each picture into memory as BGRA for the same graph
and encoders as on Linux. Like PipeWire, it sends pictures only as the
screen changes, and looks for one a second at a time, so its thread
checks whether to stop between; a window recorded that closes ends the
stream, and so the recording. What an output plays is recorded through
its loopback, which sends nothing at all while nothing plays, so sound
that comes after a silence is timed by the clock rather than by the
samples counted, and the filter graph fills the silence; a recording
whose input fell quiet ends with silence up to where the clock does.

On macOS, ScreenCaptureKit lists the displays and windows (the windows
of other apps that are on screen, in the normal layer and named) and
captures one: a display with plaa's own application left out, as
QuickTime Player leaves itself out, so the recording window stays where
it is; or a window on its own. Pictures come as BGRA in sRGB, asked for
as the display may be P3, on a dispatch queue of plaa's, as often as
the display sends them; those saying nothing changed are skipped, and
each new one is copied out of its CVPixelBuffer into the same queue and
graph as elsewhere. Asking what there is to record fails until macOS
lets plaa record the screen, which the notice says. What an output
plays comes through cpal's process tap of it, which sends silence while
nothing plays.

A camera is read by FFmpeg's device input for the system, v4l2,
dshow or avfoundation, which decodes its pictures, MJPEG included, on
a thread of the capture's own, into the same queue, graph and encoders
as a screen's; its colors are made BT.709 video. FFmpeg lists the
cameras on Linux and Windows (one each where Linux has several nodes,
its doubled name tidied) and AVFoundation on macOS, where FFmpeg cannot.
v4l2 is asked for MJPEG at 1080p and 30 pictures a second first, as raw
pictures of that size come slowly over USB, then smaller, then as the
camera likes; avfoundation needs a rate the camera offers. With Record
at full resolution on, the camera opens at the largest size it gives
smoothly, up to 4K, where an encoder here takes that. Each picture
is also made a small RGBA preview, which the window shows mirrored, as
people expect to see themselves; the recording is as the camera sees.
`PLAA_TEST_CAMERA` adds FFmpeg's test picture as the first camera, for
machines without one.

### Visualizer

Under a sound file's cover, the toolbar's menu chooses a spectrum, the
waveform, or the cover alone, kept in Settings for every window. With
one showing, the cover gives way to it in a short window.

The output's callback keeps the last third of a second it was handed,
mixed to one channel before the volume, and when the newest of it is
heard. The spectrum takes the 4096 frames heard by now, leaving out
what the device holds yet, through a Hann window and a Fourier
transform of plaa's own (85 ms at 48 kHz, so the bass's pitches part),
into bars spaced evenly by octave from 40 Hz to 16 kHz, 70 dB deep,
tilted 3 dB an octave about 1 kHz as music's highs are quieter. Each
frame drawn asks for the next while there is sound or a bar is still
falling: bars rise to the sound in a frame or two and fall back a
little more than their height a second, so a paused spectrum comes to
rest and stops drawing.

The waveform is read from the file on a thread of its own, decoded from
start to end into 4096 stretches of its length, each its loudest sample
and root mean square, handed over every quarter second as it goes so it
draws from the left as it is read. Lines are drawn by the square root
of the loudness, so quiet sound is seen, the played part in the accent
color; an edit's time is turned into the file's for each line. Clicking
or dragging seeks as the timeline does. Streams have no waveform, as
they would be read twice over the network.

Prism fills the window as a video does, the bars floating over it and
hiding while the pointer rests, the cover, title, artist and album in
its corner. Each frame, 32 bands of the sound heard are eased as the
spectrum's are; their low, middle and high thirds, the overall level,
and beats (the bass rising 0.07 over its level of the last half second
or so, once until it falls back) drive a scene of signed distance
fields, ray marched in a shader of plaa's own with no textures: a
sphere's shell carved by a gyroid into lace that turns, swells with
the bass and opens with the highs, colored as a thin film by the angle
it is seen at; a white-hot core lighting it from within, its halo the
glow's integral along each ray worked out whole, so it has no seams;
a tipped, spinning crown of 32 shards, the bands up one side and down
the other, each glowing by its level; a grid of light below rippling
out with the bass; and a nebula of Kali's fractal with stars, folding
tighter with the bass, that the surfaces reflect. A beat punches the
lens, flashes the core and sends a ring of light out from the middle.
The scene's time runs faster as the sound is louder, so it drifts when
quiet and races when loud; paused, it comes to rest and stops drawing.
It is drawn at no more than 800,000 pixels into a picture of its own,
then stretched over the window with its colors parting toward the
edges, more on each beat, vignetted, and grained at the screen's own
pixels.

### Pictures

The picture is a shader widget that asks the player for the picture due
each time it draws, and asks to be drawn again when the next one is due,
so playback runs without the window's interface being rebuilt for every
frame. Each picture's planes are uploaded once, by its id: 8 bit planes
as `R8` and `RG8` textures, 16 bit ones split into their two bytes
(filtering each byte still blends the values correctly, as the value is
linear in them). They go through two staging buffers each window keeps
and reuses, as wgpu's own staging is fresh memory for every write, which
at 8K takes three times as long. The shader turns Y'CbCr into RGB with
the picture's matrix, range and bit depth, tone maps PQ and HLG, maps
BT.2020 into BT.709, turns the picture by the stream's display matrix,
and fits it into the widget. Where the picture is shrunk, each screen
pixel weighs the texels within its size of its centre on a Hermite
curve, as mpv's default downscaling does, two texels to a linear sample;
single samples would skip texels and make text and fine lines shimmer.
At its size or larger, one linear sample. Every window shares one
pipeline, keyed by a surface id per window.

Ctrl and the wheel zoom the picture at the pointer: the widget sends
each turn, with where the pointer is and how the picture fits, and the
window applies them in turn, so quick turns of a touchpad all count. A
zoom is a scale and the point of the picture in the widget's middle;
the shader moves and scales the picture's corners, and the widget's
edges cut it. Where the zoomed picture is larger than the widget it is
kept covering it, its edge stopping at the widget's, and where it is
smaller, in the middle; so near an edge the point under the pointer can
move toward it. Dragging a zoomed picture moves it with the pointer, as
far as it still covers the widget; the press is left to the window, so
a double click still fills the screen, and the overlay stays away while
dragging. A new file starts fitted.

### Interface

Windows follow prev: an iced daemon, one window per file, a start window
when nothing is open, Settings drawn over the window that asked, the
theme from the system's accent (Omarchy's on Omarchy) and light or dark,
and a close button where the window manager draws no title bar. The
overlay is scramble-ui's floating bars; the picture widget notes pointer
moves without rebuilding the window, and a tick every 100 ms while
something plays takes the status and hides the bars once the pointer
rests. The timeline, too, places its handle from the player's position
as it draws, and asks to draw again when the handle reaches the screen's
next pixel, so it moves a pixel at a time at any width.

### Platform layer

| Area | Linux | Windows | macOS |
|---|---|---|---|
| Settings and data | XDG folders | `%APPDATA%\plaa`, `%LOCALAPPDATA%\plaa` | `~/Library/Application Support/plaa` |
| Single instance | Unix socket | named pipe | Unix socket |
| File dialogs | XDG desktop portal (ashpd) | rfd | rfd |
| Sound | cpal (PulseAudio protocol to PipeWire or PulseAudio, else ALSA) | cpal (WASAPI) | cpal (Core Audio) |
| Media keys, now playing | MPRIS over D-Bus (zbus) | SMTC, on a window never shown (windows) | MPNowPlayingInfoCenter and MPRemoteCommandCenter (objc2) |
| Menus and title bar | the window manager's | the system title bar, dark or light as plaa is | a menu bar (muda), the title bar transparent over plaa's chrome |
| Drag and drop | winit on X11; prev's patched smithay-clipboard on Wayland | winit | winit |
| Screen kept on | the screen saver's D-Bus service, else logind's idle lock (keepawake) | execution state (keepawake) | power assertions (keepawake) |
| Hardware decoding | VAAPI, CUDA, Vulkan | D3D11VA, CUDA, DXVA2 | VideoToolbox |
| Hardware encoding | NVENC, VAAPI, Quick Sync | NVENC, AMF, Quick Sync | VideoToolbox |
| Sound in | cpal (the sound server through the PulseAudio protocol, which also offers what outputs play; ALSA without one) | cpal (WASAPI; what an output plays through its loopback) | cpal (Core Audio; what an output plays through a process tap, from macOS 14.2) |
| Camera in | FFmpeg's v4l2 input, cameras listed by it | FFmpeg's dshow input, cameras listed by it | FFmpeg's avfoundation input, cameras listed by AVFoundation (objc2) |
| Screen in | the ScreenCast portal (ashpd), its picture through PipeWire | Windows.Graphics.Capture through FFmpeg's gfxcapture, screens and windows listed by plaa (Win32) | ScreenCaptureKit (objc2), screens and windows listed by it, plaa's own windows left out |
| Tray, while recording hidden | StatusNotifierItem over D-Bus (zbus) | the notification area (planned) | none needed: plaa's windows are left out, so it does not hide |
| yt-dlp | on the path, or `~/.local/bin` | on the path, WinGet's or Scoop's | on the path, or Homebrew's |
| FFmpeg | the system's | bundled | bundled |
| Theme | the settings portal, Omarchy | accent color, light or dark | accent color, light or dark |

### AVB and Milan

plaa uses the AVB crates triib grew, which moved for it to their own
repository, scrambletools/avb: `atdecc` for ATDECC's controller, `avb-net`
for raw Ethernet, `avb-stream` for the audio between plaa and its entity's
device; and on Linux the files of avb-endpointd, the daemon in
scrambletools/Linux-AVB-Endpoint. The `avb-media` crate runs the
controller on one thread for the interface Settings choose.

Its controller, on every system, reads each entity's names, streams,
formats and bindings, and binds a listener's input to a talker's output,
setting the input to the talker's format first where it lists it, as
Milan listeners only take a stream in their own format.

plaa's talker and listener are an entity another program runs, which
plaa plays into and plays from (`feed.rs`): what the media window plays,
a copy of each chunk plaa's audio output gives its device, in stereo after
the volume, goes through a buffer into the entity's playback device,
steering both sides to their clocks; and while a controller binds the
entity's input, the input's device plays in a player window, or on the
sound output.

On Linux the entity is this computer's default entity, which
avb-endpointd runs (`daemon.rs`): the daemon in the person's session
that runs every entity on the interface, whichever app made it (Linux-AVB-Endpoint's
`docs/endpointd.md`). There is one on each interface the daemon runs on,
named for the computer, with a two-channel output, "Playback", and input,
"Listen", each with a PipeWire device, `avb-<entity ID>-out-1` and
`-in-1`, which plaa finds by those node names. It takes instance 0x70,
so its entity ID is the interface address with 0xff70 in the middle, as
plaa's own entity's was, and controllers' bindings to it stay. With
sending on, plaa starts and enables `avb-endpointd@<interface>`; quitting
plaa, or turning sending off, leaves it running for other apps. The
daemon does the rest: ADP, AECP and ACMP, MAAP, MSRP and MVRP in one
participant it shares, AVB Lite where gptpd falls back to its profile,
gptpd and avb-link@ on the interface, and the stream threads at realtime
priority. plaa reads the default entity's state, why a stream is
blocked, and gptpd's state from the daemon's status file, and the unit's
state where the daemon does not run. An older plaa, whose own entity has
the default entity's ID, holds the default entity off while it runs, and
the status says so.

plaa holds no capability: a program holding one runs as one other
programs may not look into, and the desktop portal then refuses it file
dialogs and screen sharing. avb-endpointd's `avb-netraw` is the one file
granted CAP_NET_RAW; plaa starts it once, and its controller's raw
sockets come from it, passed over a Unix socket (`avb_net::broker`), as
the daemon's do.

On a Mac, the talker is the Mac's own entity, which macOS runs once AVB
is on for the port in Audio MIDI Setup: macOS never shows its AVB stack
what a program writes to BPF, so the controller sends that entity its
commands through Apple's AudioVideoBridging framework
(`atdecc::blocking::Local`), which answers them, and the Network Audio
sheet offers the entity's first output as plaa's. While one of its
stream outputs is connected, macOS makes a Core Audio device of it,
which plaa plays into and from as above (`host.rs`).

Until November 2026 plaa ran its own entity in its process on Linux, with
its own MRP participants, sharing triib's where triib's entity service
ran, and AVB Lite with avb's avb-lite crate. It was tested against an
ESP32 Milan listener through a MOTU AVB switch, and in AVB Lite against
an ESP32 endpoint and triib's. That entity moved into avb-endpointd, so
that any app can play into it without plaa running and one daemon keeps
the port's reservations.

## Video calls

Two people call each other from plaa to plaa over the AVB network. One
picks the other's computer from a list, the other's plaa rings, opening
first if it was closed, and once the call is answered each side sends
the other its camera and its microphone as AVB streams. It comes in
three stages, each merged behind Settings' "Video calls", off by
default. All three are built. They have since moved to foon
([Internet calls](#internet-calls), stage 0): the protocol, its state
machine and lip sync to the crate tslan-av-calling, the window and
Settings to foon's app. This section keeps how they work.

### Decided (December 2026)

| Question | Decision |
|---|---|
| Network | AVB first; the internet, through WebRTC, later ([Internet calls](#internet-calls)) |
| Who | Two people, one to one, and only plaa computers: no other AVB devices, such as cameras |
| Starting a call | A Call button in the toolbar, and in the start window, opens the list of the plaa computers found; choosing one rings it |
| Ringing | A ring and the caller's name, with Accept and Decline; nothing is sent until the call is accepted |
| plaa closed | plaa opens and rings: on Linux avb-endpointd wakes it through D-Bus; on a Mac plaa starts in the background at login while calls are on, and stays open with its windows closed |
| Picture | The camera's own MJPEG, or its own H.264 where it meets the Basic Video Profile (Constrained Baseline at level 4.0 or lower), untouched; else plaa codes H.264 itself, Constrained Baseline, and MJPEG at 720p where the camera's own does not go out at that size |
| Window | The other side fills it; one's own camera shows small and mirrored in a corner it can be dragged to |
| Buttons in a call | Hang up, Mute and Camera off |
| Name shown | The computer's name, which Settings can change |
| Systems | Linux and macOS in the first version |
| Left out for now | Screen sharing, recording calls, text chat and echo cancellation |
| First test pair | The desktop and a Raspberry Pi 5 (Raspberry Pi OS on Debian 13, its own port on the bench's bridge, a Logitech C270) |

### How a call goes

With calls on, plaa asks avb-endpointd to say that this computer takes
calls, by the name Settings give it, and to wake plaa by its name on the
session bus when one rings. While a Call menu is open, plaa asks each of
avb-endpointd's entities on other computers whether it takes calls
(Probe) and lists those that do, by name. Choosing one rings that
computer's entity (Ring). Its daemon answers at once and wakes plaa
there through D-Bus, plaa open or not, with who rings; that plaa rings
and tells the caller where it is (Ringing). From then on the two plaas
speak to each other directly: Accept, Decline, Busy, Cancel and Hang
up, and Alive every 2 seconds from each side while the call rings and
lasts.

A call rings for 30 seconds before the caller gives up. A callee whose
plaa does not answer within 20 seconds of the ring counts as
unreachable, and a side not heard from for 10 seconds as lost. The call
has a window of its own, which shows how the call ended for 4 seconds
before it closes. plaa started by the bus for a ring quits once that
window closes.

In stage 2, once the call is accepted, each side binds its own entity's
inputs to the other's outputs, so neither controller changes the other
computer's entity, and starts its camera and microphone. Hanging up
unbinds them.

### The call protocol

Each message is an AECP vendor unique command, answered by a response,
under the protocol ID `8C:1F:64:36:C0:09`, from Scramble Tools' MA-S,
as the registry lists it and the tsLAN AV Calling Profile gives it
(earlier `C0:CA`). After the protocol ID
come a 16 bit word, its top bit `u` (always 0 here) and the message in
the rest, a 16 bit version, from 1, and the call's 64 bit ID, chosen at
random by the caller; then the message's own fields. A later version
only adds fields at the end, which an earlier one leaves alone, and each
side answers in its own version.

| Message | Sent | Its fields |
|---|---|---|
| 1 Probe | by a controller to a computer's entity | the response's: whether it takes calls, whether plaa is open there, and its name |
| 2 Ring | by the caller to the callee's entity | the caller's name; in stage 2, its streams |
| 3 Ringing | by the callee's plaa to the caller's | |
| 4 Accept | by the callee | in stage 2, its streams |
| 5 Decline | by the callee | |
| 6 Busy | by a callee in another call | |
| 7 Cancel | by the caller giving up; or by either, for a call it no longer has | |
| 8 Hang up | by either | |
| 9 Alive | by each, every 2 seconds | |

Names are UTF-8, at most 64 bytes and without control characters. A
response's status is SUCCESS, NOT_IMPLEMENTED (calls are off, or the
receiver takes no such message), BAD_ARGUMENTS, or NO_RESOURCES, a ring
too soon after another, which the caller shows as busy. A command not
answered within 0.5 seconds goes again, three times in all.
avb-endpointd answers Probe and Ring for the computer; plaa's controller
(the interface address with 0xfffc in the middle) answers the rest.

The daemon wakes plaa with `ActivateAction("avb-call")` and one string,
`<interface>:<caller's controller>:<call ID>:<caller's address>:<name>`,
the IDs and the address in hexadecimal and the name last, as it may
hold a colon. It wakes plaa once for a call, rings from one caller at
most every 2 seconds and from anyone at most once a second, as a
controller's ID is whatever its frames say.

### Components

| Component | What it is for | Built by | Stage | State |
|---|---|---|---|---|
| The protocol ID's entry in the registry (`eui.toml`, `C0:09`, was `C0:CA`; scrambletools/registry#4) | Holds the ID for calls | plaa | 1 | Registered |
| `atdecc::call` | The messages' wire form, shared by the daemon and plaa | endpointd | 1 | Built |
| atdecc's entity answering Probe and Ring | Answers within AECP's time and tells the daemon a call rings (`CallEvent`) | endpointd | 1 | Built |
| avb-endpointd's `call` setting and `avb-call` wake | Says the computer takes calls, by which name, and wakes the app named, with the limits above; the status lists `call` | endpointd | 1 | Built |
| tslan-av-calling's calls (`call.rs`, now in foon) | The state machine on the controller: Probe, ringing, answering, Alive, retries and timeouts, and the snapshot the windows show | plaa | 1 | Built |
| The call's window, the Call menu and Settings | The list, ringing, Accept and Decline, Cancel, Hang up and how a call ended; the switch and the name; plaa's `avb-call` action on the bus | plaa | 1 | Built |
| The ring (scramble-media `ring.rs`) | Two soft notes, twice, then a rest, made by plaa | plaa | 1 | Built |
| Streams in Ring and Accept | Each side's entity, its video and Call outputs and their formats (`CallStreams`, protocol version 2), in the caller's answer to Ringing and in Accept, for the other to bind | endpointd (wire form), plaa | 2 | Built |
| The Call audio streams | An output and an input named "Call" on the computer's entity, apart from "Playback" and "Listen", whose output may feed speakers: the daemon runs them on the default microphone and speakers, opening each only while it streams, and a `muted` setting has the output send silence | endpointd | 2 | Built |
| plaa's call sound | Binding the Call input to the other side's Call output, and Mute through the daemon's setting; the daemon carries the sound | plaa | 2 | Built |
| plaa's call picture | The camera on the entity's video output as Send a camera does, or coded by plaa with low delay where its pictures cannot go out as they are: x264 or VideoToolbox, no B pictures, a key picture each second; the other's on the video input; Camera off | plaa | 2 | Built |
| The call's view | The other side filling the window, one's own camera small, mirrored and dragged to a corner, Mute, Camera and Hang up | plaa | 2 | Built |
| plaa's own entity on a Mac | Video and Call sound out and in, beside macOS's own entity: ADP, AECP, ACMP, MAAP and the MSRP talker and listener, over BPF, with atdecc's entity and avb-mrp; it answers Probe and Ring itself | plaa | 3 | Built |
| Starting at login on a Mac | A launch agent of the person's own, in `~/Library/LaunchAgents`, starts plaa in the background at login while calls are on, and plaa stays open with its windows closed, so a ring finds it; Settings turns calls on as on Linux | plaa | 3 | Built |
| gPTP time on a Mac | The presentation times of the Mac's pictures and sound, from macOS's own gPTP through TimeSync | plaa | 3 | Built |
| Call sound on a Mac | Through plaa's own entity, in SR class B, as macOS keeps class A frames from programs | plaa | 3 | Built |
| VideoToolbox coding | A Mac's camera gives raw pictures, so a Mac codes H.264 itself, Constrained Baseline as the Basic Video Profile has it, and MJPEG at 720p through FFmpeg | plaa | 3 | Built |

### Stages

1. **Finding and ringing**, between the desktop and the Pi 5: the list,
   Ring, Accept, Decline, Cancel, Busy and Hang up, and waking plaa
   closed, with no sound or picture. Merged, and tested by unit tests,
   by two daemons and two plaas in a network namespace, and between
   the desktop and the Pi 5 on the bench.
2. **Sound and picture** both ways between Linux computers. Built, and
   tested in a network namespace with plaa's test camera, coded by plaa
   itself; the bench with real cameras next. plaa's controller takes
   only ATDECC's own frames, as the streams' reach its socket too
   wherever the daemon listens.
3. **The Mac**: plaa's own entity beside macOS's, its reservations
   kept through macOS's LeaveAll, its pictures and sound stamped with
   macOS's gPTP time. Built, and tested in calls between the Mac mini
   and the desktop.

### Limits

- AVB streams are not encrypted: anyone on the network with a
  controller can bind to a call's streams and see and hear it.
- Calls reach only computers on the same AVB network.
- Without echo cancellation, one side hears itself unless the other
  uses headphones.
- No Windows: plaa runs no AVB endpoint there.

## Internet calls

Planned in December 2026; nothing is built yet. Two people call each
other over the internet through WebRTC, with the ring, the window and
the buttons of the [video calls](#video-calls) on AVB. One makes a call
link and sends it however they like; opening it rings the one who made
it, and once the call is answered the two connect directly where their
networks let them, else through a relay. A small service of foon's own,
on Cloudflare Workers, introduces them; it never carries the call.

### Decided (December 2026)

| Question | Decision |
|---|---|
| What first | One to one calls between computers running foon over the internet. Watching WebRTC streams, browsers joining a call and sending to WebRTC servers may come later |
| Reaching someone | A call link, made by one side and sent by any means; opening it rings the side that made it. No accounts and no contact list |
| Systems | Linux, macOS and Windows, as WebRTC needs no AVB hardware |
| WebRTC | str0m, driven by a thread of foon's own, with foon's sockets, TURN client and jitter buffer ([ADR 0002](decisions/0002-webrtc.md), proposed) |
| Echo, noise and level | WebRTC's audio processing (AEC3, noise suppression, AGC2) through sonora, with what the speakers play as the echo's reference |
| Where calls live | foon, an app of their own in its own public repository, scrambletools/foon, MIT OR Apache-2.0, with plaa-media relicensed the same so foon can use it, and an FFmpeg without x264 or other GPL parts in foon's packages. Calls move out of plaa before any WebRTC work lands (stage 0) |
| The app's name | foon |
| The crates | AVB calls in tslan-av-calling, in foon's repository for now, running as an extension on avb-media's network thread. avb-media, MIT OR Apache-2.0, lives in Linux-AVB-Endpoint beside avb-endpointd, and tslan-av-calling may follow it there |
| Media in avb-endpointd | The daemon codes and decodes nothing compressed except MJPEG: it always offers 720p MJPEG, which every call endpoint takes, and codes it where the camera's own does not come at that size or cannot go out as it is, as for a camera that gives only raw pictures. The apps convert other formats where they need to |
| The camera on Linux | avb-endpointd owns it, the only program that opens it through V4L2, and sends it on the computer's video output: its capture settings, muted until an app turns the camera on, and the cameras and any capture error in its status. A camera plaa sent before starts muted too. Send a camera leaves plaa for the daemon, and foon's calls send their picture through it as one more listener on the same stream; neither app opens the camera on Linux. On a Mac, avb-media's own entity sends as before |
| Releases | plaa and foon ship together: plaa's release that drops calls goes out with foon's first, so nobody loses calls in between. foon takes over plaa's call settings |
| The service | On Cloudflare Workers: a Worker in Rust through workers-rs, and for each person who makes links a Durable Object, their mailbox. The mailbox keeps that person's links and holds the WebSocket to their app through the hibernation API, so it is not billed while the connection sits idle. There are no accounts, and nothing of a call's offer or answer is kept or logged |
| Relays | Cloudflare's TURN service, as it answers near both sides, on port 443 too, with 1,000 GB a month free and $0.05 a GB after. The service hands out credentials that last the call, so a coturn of our own can take over without changing the app. Settings can name one's own TURN server |
| A link's life | Its maker chooses, from a number of days to never, one day unless they pick another. Until it expires or is withdrawn, it rings its maker each time it is opened |

### How a call goes

1. **Making a link.** The maker's app has a mailbox on the service,
   made with its first link, and a key to it that only the app keeps
   and shows each time it connects. It asks the mailbox for a link that
   lasts as long as the maker chose, and makes a secret of 128 bits
   itself.
   The link is `https://plaa.run/call/<mailbox>.<link>#<secret>`; what
   follows `#` never reaches the service. The app holds one WebSocket to
   its mailbox however many links it has out, so it must be running to
   be rung: it starts at login while calls are on, as it does on a Mac
   for AVB calls.
2. **Opening it.** Pasted into the Call menu, or clicked: the page on
   plaa.run hands the link to the app through its URL scheme, or says
   where to get the app. The opener's app connects to the mailbox,
   which checks that the link is still open, and sends Ring with the
   name Settings give it; the maker's app rings. A mailbox carries one
   call at a time; anyone who opens one of its links during a call is
   told the maker is busy.
3. **Answering.** Until Accept nothing more passes, so neither side
   learns the other's address before the call is answered. Then each
   gathers its candidates (its own addresses, its outside address from
   STUN, and a relay's), and the offer, the answer and the candidates go
   through the mailbox. ICE finds a path and DTLS-SRTP keys the media end
   to end, relayed or not. Each side signs its DTLS fingerprint with the
   link's secret and checks the other's before trusting the connection,
   so the service, which never has the secret, cannot sit between them.
4. **In the call.** Mute, Camera off and Hang up as on AVB; the call's
   own messages go over a data channel. When a network changes, as from
   Wi-Fi to a phone's, ICE starts again through the mailbox, which keeps
   the call until it ends; with nothing heard for 10 seconds the call
   is lost.
5. **The end.** The mailbox forgets the call. The link rings its maker
   again the next time it is opened, until it expires or is withdrawn.

### Media

| | Choice |
|---|---|
| Sound | Opus at 48 kHz in 10 ms packets with its own error correction, coded through FFmpeg's libopus. Against 20 ms packets they take 10 ms off each direction, for about 50 kbit/s of packet headers each way instead of 25 |
| Picture | H.264 Constrained Baseline (`42e01f`, packetization mode 1), coded as the AVB calls code it, with x264 or VideoToolbox, and on Windows with the encoders export uses; its rate follows the bandwidth estimate, its size steps down from 720p as the rate falls, and a key picture goes when the other side asks for one |
| As browsers expect | BUNDLE, rtcp-mux and RTX; the mid, transport-wide-cc, abs-send-time and ssrc-audio-level header extensions; nack, nack pli, ccm fir and transport-cc feedback; and VP8, through FFmpeg's libvpx, once a browser can join |
| Jitter and loss | An adaptive jitter buffer of foon's own for sound, as deep as the measured jitter needs, with Opus's concealment for what is lost; for pictures NACK first, then a key picture |
| Lip sync | From the RTCP sender reports, which tie each stream's RTP time to the sender's clock; sound plays at most 40 ms ahead of its picture ([latency budget](#latency-budget)) |
| Echo | sonora on the microphone in 10 ms frames, with what the speakers play as its reference, resampled where the microphone and the speakers keep different clocks |

### Latency budget

One way, from the microphone or the camera on one side to the speakers
or the screen on the other, on top of the network's own delay. The aim
is under 60 ms for the voice and under 100 ms for the picture, so that
with 40 ms of network, as across a continent, the voice stays well
inside the 150 ms that ITU-T G.114 gives for easy conversation.

| Stage | Sound | Picture |
|---|---|---|
| Capture | 10 ms: the microphone's buffer, one 10 ms frame, the same frame sonora and Opus work on | 33 ms: a frame's time at 30 fps, and the camera's own delay on top |
| Processing | 2 ms: echo, noise and level through sonora | |
| Coding | 8 ms: Opus's 6.5 ms look-ahead and the coding itself | 10 ms: x264 with `zerolatency`, or VideoToolbox in real time, with no B-frames |
| Sending | 1 ms | 10 ms: the pacer spreading a frame's packets |
| Network | The path's own delay | The same |
| Jitter buffer | 20 ms on a good path: as deep as the measured jitter needs, and never less than one packet | 15 ms: waiting for a frame's last packet |
| Decoding | 1 ms | 10 ms |
| Playing | 10 ms: the speakers' buffer | 17 ms at most: until the screen's next refresh at 60 Hz |
| In all | 52 ms | 95 ms, and the camera's own delay |

- The sound devices' buffers are asked for at 10 ms on every system.
  PipeWire lowers its period to what its clients ask for.
- Sound plays up to 40 ms ahead of its picture, as ITU-R BT.1359 finds
  sound leading by less than 45 ms goes unnoticed. With the figures
  above the voice waits about 3 ms for the picture.
- A key picture is several times the size of others and takes longer
  to send, so one goes only when the other side asks for it.
- Stage 2 measures the whole path with both apps on one computer, in
  network namespaces, so one clock times both ends: a test picture that
  carries its capture time as a pattern, and clicks in the sound. Each
  stage also logs its own time. The camera's and the sound devices' own
  delays are measured for those at hand.

### Components

| Component | What it is for | Stage |
|---|---|---|
| foon | Calls, AVB's and the internet's, out of plaa: its own app ID, D-Bus name, launcher entry, controller ID on the AVB network, settings, Mac login item and permissions | 0 |
| tslan-av-calling | AVB calls as tsLAN's AV Calling Profile has them, as an extension on avb-media's network thread: finding, ringing, binding the other side's streams and lip sync | 0 |
| The service | The Worker and the mailboxes: links and when they expire, passing Ring and the offers between two apps, TURN credentials from Cloudflare's API, and limits: one call to a mailbox at a time, links made per address an hour, message sizes | 1 |
| Links | Making them, with a life from days to never, listing and withdrawing them, the URL scheme on each system, the page on plaa.run | 1 |
| Calls through a mailbox | Ring, Ringing, Accept, Decline, Busy, Cancel and Hang up, with `call.rs`'s state machine over a mailbox beside AVB's AECP | 1 |
| The connection | str0m on the app's thread: sockets on each interface, STUN, ICE, DTLS-SRTP, the fingerprint check, ICE restarts | 2 |
| The call's sound | cpal in and out, Opus, the jitter buffer, and echo, noise and level through sonora | 2, echo in 3 |
| The call's picture | The camera, encoders with their rate from the estimate, decoding, and the call's view as on AVB, with a sign when the connection is poor | 2 |
| TURN | A client over UDP, TCP and TLS on port 443 | 3 |

### Stages

0. **foon.** Calls move out of plaa into foon, in its own repository,
   their protocol in tslan-av-calling over avb-media. AVB calls work as
   before, and plaa keeps no call code; it leaves a call's pictures on
   the video input to foon, by the Call input's binding. Send a camera
   moves into avb-endpointd, and the daemon wakes foon only for a ring,
   never for a call's stream bindings.
1. **Links and ringing** over the internet, with no sound or picture:
   the service, making and opening links, and Ring to Hang up through a
   mailbox. Tested with the service under `wrangler dev`, which runs
   Cloudflare's runtime locally, and two apps in network namespaces.
2. **Sound and picture, direct**: str0m with host and STUN candidates,
   Opus and H.264 with the rate following the estimate, the jitter
   buffer and lip sync; Linux to Linux, then the Mac. Tested in network
   namespaces behind NAT, with loss, delay and jitter from netem, then
   between the desktop and the Mac mini with one of them on a phone's
   hotspot. Measured against the [latency budget](#latency-budget).
3. **Relays and echo**: TURN, tested behind a symmetric NAT and behind a
   firewall that lets only port 443 out; echo cancellation, noise
   suppression and level, tried against recordings and against the C++.
4. **Windows**, and the release: packages, the service running with its
   relays, and a privacy note on plaa.run.

### Limits

- The service sees both sides' addresses and when they call, and keeps
  each mailbox's links and when they expire; a relay sees the addresses
  and how much passes through it, and the media it carries is encrypted
  end to end.
- Connected directly, each side sees the other's address; a setting to
  always relay, later, would hide it.
- Anyone holding a link can ring its maker, under any name; the link is
  the only proof of who calls. A link that never expires keeps ringing
  until it is withdrawn.
- One person's links all name the same mailbox, so whoever holds two of
  them can tell they come from the same person.
- The service starts on the Workers free plan: 100,000 requests a day,
  where 20 incoming WebSocket messages count as one, and connections
  idle under the hibernation API are not billed for their time.
- The maker's app must be running to be rung; there are no push
  notifications.
- Two people a call.
- On older figures about a fifth of calls need a relay, more where one
  side is behind a phone network's NAT; plan for a third. A relayed call
  at 1.5 Mbit/s each way sends about 1.4 GB an hour out of the relay, so
  Cloudflare's free 1,000 GB a month covers about 700 relayed hours, and
  each hour after costs about 7 cents.

## Dependency and license policy

- `cargo-deny` runs in CI with an allowlist of licenses compatible with
  GPL-3.0-or-later. The FFmpeg bindings are WTFPL, allowed by name.
- A new crate is added only after checking its license and maintenance,
  and whether an existing dependency already does the job.
- FFmpeg comes from the system on Linux. Packages for Windows and macOS
  bundle a build of it, whose source is offered with the release as the
  GPL asks.

## Performance

Targets, to be measured as prev's are.

| Metric | Target |
|---|---|
| Start to window | < 150 ms |
| Open a local file to its first picture | < 150 ms |
| 4K HEVC 10 bit at 60 fps, hardware decoding | no dropped frames |
| Audio and picture apart | < 20 ms |
| Idle memory, one 1080p video playing | < 200 MB |

## Testing and CI

- Unit tests in each crate; the shader is parsed and validated with naga,
  and its uniforms' layout checked against what the app writes.
- scramble-media's `examples/play.rs` plays a file without a window and
  reports what it showed, for checking the engine by itself.
- Every push and pull request: `cargo fmt`, clippy with warnings as
  errors and the tests on Linux, Windows and macOS (FFmpeg from Ubuntu,
  Homebrew and BtbN's builds), the minimum Rust version, `cargo deny`,
  and the desktop entry and AppStream data.
- The packages, by the Release workflow: each installed, upgraded, run,
  made to play a clip and removed in a clean container, runner or Windows
  Server container (`packaging/tests`), as triib's are.
- The interface is tested by hand, as prev's is.

## Risks

| Risk | Mitigation |
|---|---|
| `ffmpeg-next` falls behind FFmpeg releases | The calls it lacks are in one small module (`ffi.rs`); a bindgen crate of plaa's own can replace it |
| libass missing where plaa runs | ASS shows as plain text then; packages for Windows and macOS bundle libass beside FFmpeg |
| Copying hardware pictures to memory costs bandwidth at 4K and above | Measured: with memory reused on the way out and on the way back in, an RTX 4080 SUPER copies 8K 10 bit pictures out at 137 a second through CUDA and uploads one in 8.5 ms, so 8K plays at 60 fps. Import DMA-BUF, D3D11 and IOSurface pictures into wgpu directly where it pays off |
| `atempo` holds a little sound, so speed changes are a fraction of a second late | Acceptable; the clock follows what is heard |
| Patented codecs in bundled FFmpeg builds | Linux uses the system's FFmpeg. The Windows and macOS builds carry H.264, HEVC and AAC, the x264 and x265 encoders included, as VLC, HandBrake and OBS do: the pools collect from device makers and software sold, and plaa is free. If plaa is ever sold, preinstalled or downloaded in large numbers, take advice; dropping x264 and x265 on macOS first costs nothing, as VideoToolbox and Apple's AAC encoder export there |
| Screen recording differs by desktop | The ScreenCast portal on Wayland, the system APIs elsewhere |
| macOS asks before an app hears the microphone or sees the camera, naming the app by its bundle | plaa.app's Info.plist gives the reasons (`NSMicrophoneUsageDescription`, `NSCameraUsageDescription`), and its Developer ID signature keeps the permissions across updates. Try development builds on a Mac as a bundle (`packaging/macos/bundle.sh`): on macOS 27 one started unbundled from a terminal gets a silent microphone and no camera |
| AVB needs hardware timestamping and gptpd | Follow triib: Linux first, the entity off where the interface cannot do it |

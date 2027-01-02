# Changelog

## [Unreleased]

### Added

- An edition for the Mac App Store, for Apple Silicon and Intel, in
  Apple's sandbox. It leaves out AVB, web pages through yt-dlp, the check for new
  versions and Make Default, and encodes H.264 and HEVC with the Mac's
  own encoders. The download from plaa.run keeps everything.
- An edition for the Microsoft Store, for x64 and ARM64, which the Store
  keeps up to date in place of plaa's own updates.
- plaa for Android 11 and later, laid out for touch: it plays, trims,
  exports, casts, and records sound, the camera and the screen, and plays
  on behind other apps with its controls in the notifications. Its assistant reaches
  models over https only, a server of your own included. It follows the
  dark theme and, from Android 12, the system's accent color.
- plaa for iPhone and iPad, laid out for touch: it plays, trims, exports,
  casts, and records sound and the camera. It leaves out AVB, web pages
  through yt-dlp and screen recording.
- On phones and tablets plaa plays SRT and DASH streams, draws ASS
  subtitles as their authors styled them, and exports AV1, Opus and MP3.
- On phones and tablets, two fingers zoom into the picture, and the
  speed menu steps by a frame and loops between two points. Picture in
  Picture keeps the video in a small window over other apps.
- On a phone, the assistant, the inspector and the playlist open from the
  bottom, with what plays above them. Sweeping up opens the assistant or
  the inspector, whichever was open last, and sweeping down closes it.
- On iPhone, iPad and Android, Open asks whether to choose from the photo
  library or from files. On a Mac, Photo Library in the File menu opens
  videos from the library.
- Settings' General tab can record the camera at its full resolution, up
  to 4K. Without it, camera recordings stay at 1080p at most.
- Settings links to the privacy policy.
- For Linux, one download holds plaa, avb-endpointd and gptpd, and `sh
  install.sh` in it installs them. A newer avb-endpointd or gptpd stays.
- Ready-made Arch packages, for x86-64 and ARM64, with their own FFmpeg.
  They update from plaa's settings, as the .deb and .rpm packages do.
- Every package carries the license texts of the open source code plaa is
  built from.

### Changed

- On Linux, plaa runs without avb-endpointd and gptpd: only AVB is off,
  and Settings, Network says what to install. AVB turns on once they are
  there, without restarting plaa.
- Releases carry avb-endpointd 0.8.0's packages.
- On a Mac, plaa uses the encryption built into macOS in place of its own.
  A phone that sends files to plaa asks once more to accept its
  certificate. Audible's .aa files no longer open there.
- The download for the Mac plays SRT and DASH streams.

### Fixed

- A mistake in `plaa.toml` no longer costs the other settings: the file is
  kept as `plaa.toml.bak` when plaa starts afresh. Settings also hold when
  the file can't be written.
- On Windows, plaa started without a desktop, as by a service or winget's
  check of new packages, says so and ends instead of crashing.
- The Cast menu goes on looking for TVs while it is open. It stopped after
  3 seconds, and missed those that answer later.
- Casting waits up to 30 seconds for a TV to start, as DLNA allows. It
  gave up on slower ones after 5.
- Record Sound tries a microphone that didn't open again every few seconds,
  as one that is slow to start or plugged in later.
- On a Mac whose FFmpeg has no x264 or x265, Export still offers H.264
  and HEVC with graphics cards turned off.
- On Linux, plaa's packages ask for the libraries it needs on X11.
  Without them plaa quit as it started there.
- On Linux without a graphics card, plaa starts on RISC-V and on PCs from
  before about 2012, where it quit as it opened its window.
- plaa draws on the processor where the graphics card can't show its
  window, instead of quitting.
- A model's server can't redirect the assistant to another server, which
  would get the chat and, with some providers, the API key.

## [0.9.0] - 2026-12-28

### Added

- On Linux, plaa shows raw video from cameras on the network (IEEE 1722
  RVF): 8-bit 4:2:2, as Basic Video sends at 240p, 720p and 1080p, and
  4:2:0, in BT.601, BT.709 or BT.2020. The Connect menu lists it by
  sampling, size and rate, and each picture shows once its last line is
  due.
- Export makes GIFs without sound, at most 15 pictures a second, with
  one palette for the whole GIF and ordered dithering. They play on a
  loop, and the Export dialog offers them 480, 360 or 240 lines tall.
  The assistant can export them too.
- plaa opens GIFs and edits and exports them as it does videos. A GIF
  opened on its own plays on a loop.
- Send from a Phone, in Settings, Storage: plaa serves a page over
  HTTPS on the local network, shown as addresses and a QR code, and a
  phone sends videos and sound from it. Videos and GIFs go to the video
  recordings folder and sound to the sound recordings folder, and each
  file plays as it arrives, the rest of a batch joining the first file's
  playlist. The page has plaa's colors, light or dark. The address
  carries a key, which New Address replaces. plaa makes the page's
  certificate itself, so the phone's browser warns that it isn't
  trusted. The page is on port 8444, or phone-port in plaa.toml, and
  where ufw keeps the port closed, Settings show the command that opens
  it.

### Changed

- plaa's media engine, plaa-media, is now scramble-media, in a
  repository of its own, as foon uses it too.
- The Connect menu lists a camera that sends a format plaa can't show
  and offers to watch it in a format it has that plaa shows, which the
  camera switches to first.
- Export is a button of its own beside Edit, no longer in the Edit menu.
- Settings shows its tabs as icons, with their names in tooltips.
- About plaa on macOS names Scramble Tools LLC.
- Releases carry avb-endpointd 0.7.4's packages and gptpd 0.2.5's, and
  the Linux packages need avb-endpointd 0.7.1 or later, the version plaa
  is built with. gptpd 0.2.5 no longer spins when a network port goes
  down.

### Fixed

- The Connect menu no longer offers interlaced MJPEG, which plaa doesn't
  show.
- During a call, the Connect menu still offers other cameras' formats.
  Only the camera the call's pictures come from keeps its format.
- The Network sheet warns that gptpd isn't running while plaa watches
  video, as it does while plaa sends.
- With hardware decoding on, AV1 files play and export on graphics
  cards that can't decode AV1, such as NVIDIA's RTX 20 series. Before,
  their pictures were lost.
- plaa plays and records on sound devices whose default format is
  24-bit, such as some USB headsets. Before, it played nothing on them.
- With hardware decoding on, AV1 from the network, such as HLS, also
  plays on graphics cards that can't decode AV1. Before, its pictures
  were lost.
- An edit with its sound silenced or its picture made black no longer
  stays buffering for good.

## [0.8.0] - 2026-12-12

### Added

- On Linux, Settings' Network tab has Camera Sharing and Mic Sharing,
  which let other devices on the network watch this computer's camera
  and hear its microphone, and show who is watching or listening.
  Camera Sharing also picks the camera that calls use. Turning the
  camera off or muting in a call pauses sharing until the call ends.
  avb-endpointd keeps these settings, so they hold with plaa closed.
- Settings' General tab has Check for Updates, which asks GitHub for
  plaa's latest release only when you click it. Update and Restart
  installs a newer one in place of the Windows installer or zip, the
  macOS package, or the Linux .deb or .rpm, with the avb-endpointd and
  gptpd packages it needs. On a Mac, the package opens in Apple's
  Installer. While a recording runs or saves, Update and Restart waits
  for it to finish. A copy from Homebrew, from an Arch package or from
  outside any package shows how to update it instead. Each release
  carries a manifest signed with plaa's own key, and plaa installs
  nothing that doesn't match it. 0.8.0 is the first plaa that can
  update itself, so updates start with the release after it.

### Changed

- plaa's AVB crate, plaa-avb, is now avb-media, and lives in
  Linux-AVB-Endpoint beside avb-endpointd, as foon uses it too. It and
  plaa's media engine, plaa-media, are now licensed MIT OR Apache-2.0,
  so other apps can use them. plaa itself stays GPL-3.0-or-later.
- The trim tool stays open after each trim, over the part kept, until
  you press Done, which replaces Cancel. Undo, Redo and Revert while
  trimming the whole movie leave it open too.
- Releases carry avb-endpointd 0.6.0's packages, and the Linux packages
  need avb-endpointd 0.6.0 or later, which shares the camera and
  microphone.
- The Mac installer's first page is shorter.

### Removed

- Video calls have moved to foon, Scramble Tools' app for calls, which
  takes over the call settings plaa had. On Linux, plaa leaves the call
  offer it gave avb-endpointd for foon to take over. On a Mac, it
  removes the login item it added for calls, and so does the
  uninstaller.
- Settings' "Send a camera" is gone: avb-endpointd sends the camera on
  the computer's video output itself, while an app such as foon turns
  it on. A camera plaa sent stays off until then. The Network sheet
  still connects that output to video listeners.

### Fixed

- On a Mac, the menu bar works when no plaa window is open, as after
  plaa starts at login. Settings, Open, Open Address and the recording
  items now open a window for themselves; before, they did nothing.
- Leaving picture in picture puts the window back in its old place as
  well as its old size. On Wayland, where apps can't place their
  windows, only the size comes back.
- Dragging an end of the trim tool shows the picture at that end. The
  loop over the part kept could throw the picture back to its start
  while the end was dragged, and leave it there.

## [0.7.1] - 2026-12-10

### Fixed

- On a Mac, a call no longer freezes as it is answered. plaa listened
  to the microphone a second time, for whether it sends only silence,
  and as the call's own stream from it started, CoreAudio could
  deadlock between the two: the call never sent, the other side hung up
  after 10 s, and Hang up did nothing. plaa now finds the silence in
  what the call sends.

## [0.7.0] - 2026-12-08

### Added

- On Linux, plaa watches the talkers' video on an AVB network: IEEE
  1722 compressed video, H.264 by RFC 6184 and MJPEG by RFC 2435, under
  a Video heading in the Connect menu, in a window of its own. plaa
  reserves the stream through the participant avb-endpointd shares on
  the port, or MSRP and MVRP of its own where no daemon runs there,
  takes its frames itself, and shows each picture at its presentation
  time on gPTP. The video code is avb-stream's `cvf` and `reservation`,
  on avb-stream 0.5, atdecc 0.3, avb-endpointd 0.4 and avb-mrp 0.1.7.
- On Linux, Settings' "Show video sent here", off by default, gives the
  computer's entity in avb-endpointd a video input, and plaa shows the
  camera a controller connects to it: in the window showing that talker
  already, the lone start window or a new one. Closing the window
  disconnects the input; a controller disconnecting it closes the
  window. The new strings are in every language.
- On Linux, Settings' "Open when a stream is connected", off by
  default, has avb-endpointd start plaa while it is closed as a
  controller connects a stream to this computer: plaa is on the session
  bus as run.plaa (`org.freedesktop.Application`), the packages install
  its D-Bus service file, and started by it (`--gapplication-service`)
  plaa opens no window of its own, shows the stream and quits once it
  is closed, or after 30 s with nothing to show. It needs avb-endpointd
  with the `wake` setting.
- On Linux, Settings' "Send a camera", off by default, gives the
  computer's entity in avb-endpointd a video output offering what the
  camera codes, H.264 first, then MJPEG at each size where its JPEGs
  carry JPEG's suggested Huffman tables. While a controller connects the
  output to a listener, plaa opens the camera in the chosen format and
  sends its pictures as they come, untouched, in IEEE 1722 compressed
  video frames on the stream the daemon advertises, presented the
  stream's transit time after each was taken and paced to the
  reservation the daemon's status gives. It needs avb-endpointd with the
  `video-output` feature.
- On Linux, Settings' "Video calls", off by default, with a name to be
  called by, the computer's own where none is typed: a Call menu in the
  toolbar and the start window lists the other plaa computers on the
  AVB network that take calls, and rings one. A call has a window of
  its own: Accept and Decline, with a ring plaa makes itself, on the
  side rung, Cancel on the side that rang, Hang up once answered, and
  how it ended. plaa computers ask and ring each other with AECP
  vendor unique messages under Scramble Tools' protocol ID;
  avb-endpointd answers for the computer and wakes plaa over D-Bus as a
  call rings (`ActivateAction("avb-call")`), plaa open or not. It needs
  avb-endpointd 0.4.1 or later with the `call` feature.
- Calls carry each side's camera and sound. Each side tells the other
  its entity's video and Call sound outputs, with their formats, as it
  answers Ringing or accepts, and binds its own inputs to them;
  avb-endpointd carries the sound on the default microphone and
  speakers, and Mute has it send silence. plaa sends the camera as it
  codes its pictures, or, for a camera whose pictures cannot go out as
  they are, as H.264 it codes itself with little delay (x264, or
  VideoToolbox on a Mac). The other side's camera fills the call's
  window, or its name while that camera is off, and this side's own
  shows small and mirrored in a corner it can be dragged to, with Mute,
  Camera and Hang up.
- On Linux, a call's window says when the call can't reach this
  computer's microphone or speakers, as when one is unplugged or has no
  microphone, in the device's own words, and Settings says so of any of
  the computer's streams, as avb-endpointd's status tells it
  (`audio_error`, avb-endpointd 3682209). Where PipeWire runs without
  pipewire-alsa, which avb-endpointd's default devices need, both say to
  install it. The new strings are in every language.
- Calls on a Mac, turned on in Settings as on Linux: plaa runs an AVB
  entity of its own beside macOS's, with a video and a Call sound
  output and input, and places and answers calls like avb-endpointd's
  entity on Linux. It codes the camera with VideoToolbox, takes the
  call's sound from the default microphone and plays the other side's
  on the default output, and Mute sends silence. While calls are on,
  plaa starts in the background at login, from a launch agent it puts
  in `~/Library/LaunchAgents` and takes away once they are off, which
  macOS lists among the login items, and stays open with its windows
  closed, so a call rings with no window of plaa's open; quitting
  still ends it. Opened again from the Dock or Finder, plaa shows a
  window. Settings' note on calls says so on a Mac, in every language.
- Calls line their sound and pictures up at each end. Each picture is
  stamped when the camera took it, by the camera's own stamp, and each
  side delays its pictures by the part of its microphone's capture lag
  that its sound's stamps leave out. About 3 s into a call, as the
  sound settles, each side holds the other's pictures back, or plays
  its sound later, so the two meet, on Linux through avb-endpointd's
  `least_delay` for the Call input.
- Connect offers each camera's other formats outside a call: one item
  changes the talker's format and watches it. MJPEG's format names say
  its size, "MJPEG 1280×720", in the inspector and the format picker
  alike.
- A call's window says when this side's microphone, not muted, sends
  only silence, as one turned all the way down does. The new strings
  are in every language.

### Changed

- Settings' Language tab is now General, and chooses the microphone,
  which recordings take their sound from, and the camera, which
  recordings, Send a camera and calls take their pictures from, above
  the languages. Network no longer has a camera of its own to send.
- What opens from the start window, a file, a stream or a recorder,
  opens in a window of its own at its own size, which takes the start
  window's place, as in triib and prev, rather than the start window
  turning into it and resizing. Under window managers that float
  windows, such as labwc on Raspberry Pi OS, the resized window showed
  its old picture stretched.
- Releases carry avb-endpointd 0.4.1's packages and gptpd 0.2.4's, and
  the Linux packages need avb-endpointd 0.4.1 or later, for its video
  input and calls.
- avb-endpointd 0.4.1, for its video input and calls, and atdecc 0.3.1,
  for its calls, come from their repositories, pinned by commit with the
  avb crates beside atdecc, until they are on crates.io.
- A call's sound streams are SR class B, at avb-endpointd and on a Mac,
  since macOS keeps class A frames from programs: a computer whose
  avb-endpointd still offers class A takes no sound from a call with
  one that offers class B. The microphone is taken in short chunks as a
  voice, which plays sooner, and a single channel one fills both.
- A call's window draws each picture as soon as it is ready, rather
  than at its next look, every 10 ms. On a Mac it shows this side's own
  camera as the camera gives it, with no copy, rather than the pictures
  sent, coded and decoded again: about 17 ms sooner with a Logitech
  C270, no later than macOS hands the picture over.
- H.264 that plaa codes for a camera, with x264 or a Mac's
  VideoToolbox, is Constrained Baseline at level 4.0 or lower, as the
  Basic Video Profile has it, rather than Main or High. A camera's own
  H.264 goes into a call as it is only where its parameters say the
  same: else plaa codes H.264 itself in its place, from the camera's
  MJPEG. The Anker C200's own is Main at level 5.1. Its parameters say
  its colours, which players took to be BT.709 or BT.601 by their own
  rules: BT.709 at video range, turned from a JPEG camera's BT.601, and
  on a Mac those its camera marks, else BT.709.
- A camera's video output offers MJPEG at 720p, which every call
  endpoint takes, as the Basic Video Profile has it. plaa codes the
  JPEGs itself where the camera's own don't go out at that size: on a
  Mac, whose output offered H.264 alone, and on Linux for a camera with
  no MJPEG, none at 720p, or JPEGs with Huffman tables of their own.
  They are baseline JPEGs in 4:2:0 with JPEG's suggested tables, at
  about 20 Mbit/s, in JPEG's BT.601 colours, turned from the BT.709 a
  Mac's camera gives. A camera of another shape than the pictures plaa
  codes, H.264 or MJPEG, keeps its own between black bars: a 4:3 one
  has them at the sides.
- On Linux, a call avb-endpointd silenced by itself, while nobody held
  plaa's name on the session bus or the bus did not say, is heard
  again once plaa is back with the call under way and holds the name,
  once a call, so that a bus that still does not answer leaves it
  silent.
- Calls use the protocol ID of the tsLAN AV Calling Profile,
  `8C:1F:64:36:C0:09`, rather than `C0:CA`, with atdecc and
  avb-endpointd: a build from before can't call one from after, or be
  called by it.

### Fixed

- A window showing live pictures alone, a call's or a stream's, could
  have its clock wait for pictures as a file's does, and never go on,
  where it asked for its first picture just as the stream began.
- The PKGBUILD depends on hicolor-icon-theme, which owns the folders
  plaa's icons go in, as namcap asks.
- Under Wayland window managers that float windows, such as labwc on
  Raspberry Pi OS, a window plaa resizes, to fit a video or its turned
  picture, for picture in picture, or as a recorder's Network Audio
  sheet or assistant opens beside it, draws at its new size at once
  instead of showing its old picture stretched: scramble-ui 8882e28's
  winit reports the size the window takes, as in triib and prev.
- On Linux, with video calls on, the microphone goes out only in a call:
  avb-endpointd's Call output sends silence between calls, and from the
  moment a call ends here, even where the other side still listens.
  Before, it sent the microphone to anything a controller bound to it.
  plaa ends a call as it quits, and leaves the output silent.
- A call one side gave up without the other hearing, its network down
  for a moment, ends on the other side too once it hears again, rather
  than going on with no one there.
- A call message plaa does not know is answered NOT_IMPLEMENTED rather
  than BAD_ARGUMENTS, as for any vendor unique message not known.
- On Linux, with calls or sending a camera on, plaa gives the daemon's
  entity its Video output at start where its settings have none, so a
  call sends pictures after the daemon's settings were put back.
- A call's pictures stay out of the main window, in the call and after
  it, until the video input lets them go. Where plaa stopped in a call,
  it undoes the bindings the call left as it starts again.
- A call's window says "Connection interrupted…" while the other side
  goes unheard for 5 s, rather than "Camera off", and stays open once
  the call is lost, saying why.
- plaa mutes the call as it quits, in its stop path, rather than on a
  thread its exit could cut off.
- On a Mac, plaa's own entity takes the computer's name rather than
  "This computer", and Connect leaves out cameras nothing here can
  watch: this computer's own, and those that send only in a call.
- A call's sound waits for its pictures from the call's start, not only
  once both were measured.

## [0.6.1] - 2026-11-21

### Added

- A RISC-V .rpm for Fedora 44, which builds RISC-V as an alternative
  architecture, beside the RISC-V .debs, and riscv64 in the PKGBUILD,
  for Arch's RISC-V port. Releases carry avb-endpointd 0.3.5's
  packages, whose PKGBUILD builds on RISC-V too.

### Changed

- plaa's Linux packages depend on avb-endpointd's, 0.3.4 or later, and
  each release carries its debs and rpms. Apps with no controller of
  their own bind their entity's streams through the daemon, and
  `avb-endpointd log` follows the log a device such as an ESP32 board
  keeps. On avb-endpointd 0.3.4 and atdecc 0.2.4.

## [0.6.0] - 2026-11-21

### Added

- A macOS package for Intel Macs, `plaa-X.Y.Z-x86_64.pkg`, beside the
  one for Apple Silicon, for macOS 15 and later, with the sources of
  the libraries it carries.

### Changed

- The macOS packages need macOS 15 or later, as Homebrew, whose FFmpeg
  and libass plaa.app carries, no longer builds for macOS 14. Each
  package's library sources are named for its processor,
  `plaa-X.Y.Z-macos-arm64-library-sources.tar` and
  `plaa-X.Y.Z-macos-x86_64-library-sources.tar`.

- On Linux, what plaa plays goes to the network through this computer's
  entity, which avb-endpointd runs, the daemon in the person's session
  that runs every AVB entity on the computer, rather than through an
  entity in plaa. It stays on the network after plaa quits, and any app
  can play into its playback device, as plaa plays what the media window
  plays; plaa plays its recording device while a controller binds its
  input. plaa starts and enables the daemon's user service, and the
  entity keeps the ID plaa's had. plaa's controller takes its raw
  sockets from the daemon's avb-netraw, in place of plaa-netraw, and the
  daemon starts gptpd and avb-link@ on the interface. The entity's name
  is the computer's, which controllers change, so plaa's setting for it
  is gone.
- plaa's Linux packages depend on avb-endpointd's, 0.3.1 or later,
  which bring the daemon, avb-netraw, avb-link@, gptpd and RealtimeKit,
  and no longer carry plaa-netraw or plaa's ptp4l services; an upgrade
  stops any ptp4l service an older plaa started. Each release carries
  avb-endpointd's and gptpd's debs and rpms beside plaa's, as no
  distribution has them.
- plaa keeps network time with gptpd, shared with triib's entity
  service, in place of its own ptp4l services. Its packages bring gptpd,
  through avb-endpointd's, where they recommended linuxptp, the daemon
  starts `gptpd@<interface>` where it does not run yet, and Network
  Audio says why where gptpd refused to run. The stream takes its time
  from gptpd's record of the grandmaster's time, which steers no clock,
  so a new grandmaster, a restart or a link bounce no longer slews the
  clock the neighbor measures the link by, and streams follow a new
  grandmaster within a Sync or two. gptpd sends PTP 2.0 on every
  distribution.
- AVB Lite's fallback is gptpd's to decide, one decision for the port
  that plaa and triib both follow: plaa sends no peer delay requests of
  its own any more, and gptpd corrects for the grandmaster's link speed.
- plaa's entity reports this computer's clock as gptpd ranks it,
  grandmaster capable below priority1 255, and Network Audio shows its
  priority1, which `/etc/gptpd/<interface>.conf` sets. On atdecc 0.2,
  avb-endpointd 0.3, avb-stream 0.4 and gptp 0.2.
- `scripts/dev-ptp4l.sh` is gone, as gptpd and avb-link@ come with
  avb-endpointd's package.
- avb-link@, which the daemon starts on the interface, keeps
  Energy-Efficient Ethernet and PAUSE off the link, as the AVB Lite
  profile asks of an endpoint and triib's link service does, since a
  link waking from EEE or a PAUSE frame from the switch holds up frames
  already due. Where either was on, the link goes down and up once as
  the entity starts.
- Installing says what it changes on the system and why: Linux packages
  as they install, and the macOS installer on its first page.

### Fixed

- plaa builds against FFmpeg 9.1, as Arch Linux now has, whose CUDA
  header names types FFmpeg's Rust bindings had no stand-ins for, so
  the AUR package failed to build. On ffmpeg-next 9.1.
- A file with sound no longer stays at its spinner when the sound device
  never answers, as when macOS's coreaudiod hangs. plaa gives the device
  two seconds to open, then plays silently and says the device did not
  answer; until that device answers, later files play silently at once.
- Settings opens at once when the sound server does not answer. plaa
  lists the sound output devices on a thread of its own, and the list
  of devices appears in Settings when the server gives it.
- On Linux, plaa reaches PipeWire's PulseAudio server where no program
  had made a PulseAudio cookie yet. The server refused plaa's empty
  cookie, so plaa fell back to ALSA, where it could not find
  avb-endpointd's devices, and what it played never reached the
  network. plaa now makes the cookie, as libpulse does on first use.
- AVB streams' threads run at realtime priority on every Linux system:
  the packages bring RealtimeKit, through avb-endpointd's, which raises
  them, where they ran at normal priority without a word on a system
  that lacked it.
- plaa quits as its Quit does when the system asks it to, with SIGTERM
  at logout or shutdown, or SIGINT and SIGHUP from the terminal it runs
  in: its entity departs and its stream is withdrawn, rather than left
  for controllers and bridges to time out. A second signal ends it at
  once.
- plaa's own MSRP participant sends its stream's Leave as plaa quits,
  where it waited for its join timer and plaa was gone first, leaving
  the bridge to hold the stream until its LeaveTime ran out.
- plaa's entity keeps the grandmaster it had through a few seconds of
  gPTP naming none, as when gptpd restarts, rather than advertising no
  grandmaster, or itself, meanwhile.
- The talker of the stream plaa listens to shows failed as a bridge
  turns it failed with a Join alone, as PreSonus's switch does, rather
  than as advertised until the bridge's next LeaveAll. On avb-mrp 0.1.3,
  which also has plaa declare its SR classes again after a bridge's
  LeaveAll that carries the bridge's own.
- plaa takes its port again once a program it stepped aside for, one
  that declared streams there without sharing them, has gone quiet for
  30 seconds, rather than staying off the network until it restarts.
- A stream's frames leave in order: avb-link@, which the daemon starts
  with the entity, has every CPU send the interface's frames on its
  first transmit queue, as a card with several, as the I210 has four,
  spread a stream's frames over them by a hash that takes in its
  sequence number.
- Frames sent on time no longer wait in that queue when a busy desktop
  holds up the card's report of frames sent: avb-link@ lets about
  130 us of the link through to the card, 16 KiB at a gigabit, before
  byte queue limits stop the queue, where the limit shrank to a few of
  a stream's small frames.
- A stream's frames leave on time where the system's default queue
  discipline is fq, as on some tuned desktops: avb-link@ gives the
  interface's first transmit queue fq_codel, which sends frames in the
  order they come, where under fq a busy computer's frames left late.
- A stream's frames keep their order when that queue backs up, as when
  a late send catches up: they leave at priority 3, so the queue's fair
  scheduler holds them in one flow rather than a flow each. On avb-net
  0.1.3.
- Listeners are told of every restart of the stream's media clock: two
  restarts with no frame sent between, as when the talker falls behind
  twice in a row, changed the mr bit back, and a listener took the jump
  as a gap and played on a fraction of a millisecond off. On avb-stream
  0.2.1.
- Connecting in a format the talker is not sending in unbinds the
  talker's other listeners first, as its menu says, since a Milan
  talker takes another format only while it streams to none.
- plaa's entity refuses to change a bound input's or a streaming
  output's format, or a streaming output's max transit time, as Milan
  asks (atdecc 0.1.3), and takes a format adapted from one it offers
  as up to so many channels.
- Listening to a 192 kHz stream on a 48 kHz sound device plays, where
  the resampler gave up at four times the device's rate and stopped
  it (avb-stream 0.1.1).
- A stream withdrawn as soon as it is declared, as when its format
  changes at once, sends its Leave, rather than leaving the bridge to
  time it out (avb-mrp 0.1.1).
- The stream input's counters go on over plaa's life, rather than
  starting again from zero each time it connects or its talker comes
  back, which controllers saw as counters going back.
- plaa takes over the reservations it shares with triib's entity
  service at once as the service stops, and hands them back as it
  starts again, its stream and the one it listens to playing on, where
  it waited 15 seconds and stopped both (avb-mrp 0.1.2).
- A stream that grows, to more channels or a higher rate, goes on at
  once under the next of plaa's stream IDs, so a bridge that keeps the
  stream's old frame size a while, as MOTU's do, polices nothing.

## [0.5.0] - 2026-10-25

### Added

- A Make Default button in Settings, under Playback, makes plaa the
  system's default app for the video and sound files it plays, as
  prev's does for its files, with a dot showing whether none, some or
  all of them open with plaa. On macOS it asks for the common types,
  which macOS confirms one by one; on Windows it opens plaa's page in
  Default apps, which the installer now registers.
- `scripts/dev-ptp4l.sh` installs plaa's ptp4l services for dev builds,
  which then start ptp4l where none runs, as an installed plaa does.
- Agents and the assistant read any part of what plays, as edited: its
  pictures at any times (`get_frames`), how loud it is and where it is
  silent (`get_levels`), its subtitles' text (`get_subtitles`), and its
  sound for models that hear (`get_sound`).
- Agents and the assistant edit: trim, cut out a part, split, move
  clips, insert part of another file, play another file's sound or
  picture over a part, or silence or black, turn the picture, undo, and
  export (`get_edit`, `trim`, `cut`, `split`, `move_clip`, `insert`,
  `replace`, `turn_picture`, `undo`, `export`). Settings has a switch
  to be asked before an agent edits.
- Edits that mix files play as they will be, picture and sound each
  from its own file, and export the same way, other files' pictures
  fitted in the movie's.
- `apply_filter` and `remove_filters` put a window's picture or sound,
  all of it or a part, through FFmpeg filters, such as `hue=s=0` for
  black and white, checked before they start: only filters that change
  frames as they come, none given a file, device or address. They play
  at once and export; a filter over the whole movie that crops it
  exports at its size.
- Agents' calls that take more than two seconds report how far they
  have come, and the window shows it.
- `mix_in` mixes another file's sound in with what plays, such as music
  under a video, from a time of the edit, at a volume in decibels, with
  fades; it plays at once, exports, and is heard by `get_sound` and
  `get_levels`. `remove_mix` takes it out.
- On a Mac, Connect plays a talker's stream through the Mac's own AVB
  entity, as plaa's own entity does on Linux. The entity's clock follows
  the stream while it plays, as on the Mac's own clock its audio device
  leaves gaps, and goes back after. macOS asks once for microphone
  access, as the stream arrives through an audio input.

### Changed

- One panel at a time at a window's side: the inspector, the playlist,
  the network sheet and the assistant each close the one open before,
  and each runs the window's full height, beside the toolbars. A panel
  slides in only when none was open; one taking another's place shows
  at once. The assistant's slides in too.
- Windows has no Network tab in Settings, and plaa starts no AVB there,
  until Windows sends and plays AVB streams.
- The AVB crates come from crates.io, atdecc 0.1.2 among them, in place
  of a pinned revision of scrambletools/avb.

### Fixed

- Casting an edited window starts the TV or speaker where the edit's
  playhead is in the file, shows the file's own length while it casts,
  and goes on in the edit from where the file got to.
- Icons and labels on the floating bars and side panels no longer hop a
  pixel against their bars as a slide settles: slides move by whole
  pixels (scramble-ui 891f44c).
- Connect and Network Audio leave out talkers and listeners under
  another gPTP grandmaster than plaa's entity, which keep another time
  and take none of its streams; a listener on plaa's stream already
  stays, to be stopped.
- Stop no longer leaves a connection showing that the listener had
  already dropped: a listener that answers NOT_CONNECTED is asked how
  it stands, and the answer is not shown as a failure. Choosing another
  talker unbinds the first, as the Mac's entity takes no other until
  then.

## [0.1.0] - 2026-10-23

The first release.

- Plays files and streams through FFmpeg, decoding video on the graphics
  card where it can, 8K at 60 fps included, with sound in step through
  the output device's clock.
- Draws pictures with a shader of its own: BT.601, BT.709 and BT.2020,
  8 to 16 bits, HDR10 and HLG tone mapped, phone videos turned upright,
  and shrunk pictures filtered as mpv does, so text and fine lines stay
  free of moiré.
- Controls float over the picture or a sound file's cover and slide away
  while the pointer rests, or dock above and below; sound files show
  their cover and tags.
- A timeline that moves a pixel at a time at any window size, and
  shows the frame under its handle as it is dragged.
- Seeking, skipping, frame steps, speed with the pitch kept, looping,
  audio and subtitle tracks, text subtitles, the inspector, saving the
  frame, resuming where a file was left.
- Settings, keyboard shortcuts that the settings file can change, one
  window per file and one running plaa.
- Playlists of files opened or dropped together, M3U and PLS lists, and
  optionally the opened file's folder.
- Chapters on the timeline, pictures and chapter names over it where it
  is pointed at, and an A-B loop.
- Subtitle files beside the video, picture in picture, the sound output
  in Settings, MPRIS on Linux, and the screen kept on while video plays.
- Blu-ray, DVD and DVB picture subtitles, and ASS subtitles drawn as
  styled by libass.
- Now Playing on macOS and the media flyout on Windows, besides MPRIS,
  and files dropped on windows on Wayland.
- The menu bar on macOS, and title bars in plaa's colors on macOS and
  Windows.
- Streams buffer ahead, wait to read on rather than stutter, and fetch
  only the quality that plays; a spinner shows while they wait.
- Web videos and playlists through yt-dlp, a quality menu, recent
  addresses, and AV1 decoded on the graphics card.
- Zooming in on the picture with Ctrl and the wheel, at the pointer,
  and dragging it to look around.
- Trimming, splitting and arranging clips, rotating and flipping, with
  undo, the edit playing clip after clip without a gap.
- Exporting to H.264, HEVC, AV1 or sound alone, as edited and made
  smaller, on the graphics card's encoder where one opens; sound alone
  as AAC, MP3, Opus, FLAC, ALAC or WAV, at a quality chosen.
- Recording sound from a microphone, or what the computer plays, with a
  level meter, played back once saved.
- Recording the screen, a window or a region on Linux, through the
  ScreenCast portal and PipeWire, with a microphone's sound or what the
  computer plays, encoded on the graphics card where it can. Recording
  a screen, plaa's recording window hides, and a red dot in the tray,
  or opening plaa again, stops it.
- Recording the screen or a window on macOS, through ScreenCaptureKit,
  plaa's own windows left out, and what the computer plays there.
- Recordings take a quiet input up to 30 dB louder, kept for each input,
  and can even out the sound's level automatically.
- Recording a camera, its picture shown mirrored as it records, through
  FFmpeg's device inputs: V4L2 on Linux, DirectShow on Windows and
  AVFoundation on macOS.
- Screen recordings at 24, 30, 60 or 120 pictures a second, or every
  picture the screen sends, and the pictures dropped shown as they
  record.
- Recording the screen or a window on Windows, through Windows.Graphics.
  Capture, and recording what the computer plays there through each
  output's loopback.
- Each recording named as it finishes, and saved to the folder Settings
  choose for its kind: sound to Music, screen and camera to Videos at
  first.
- A visualizer under a sound file's cover: the spectrum of what is
  heard, or the file's waveform, which seeks where it is clicked.
- plaa as an AVB talker on Linux: a Milan entity of its own sending what
  plays as a stereo AAF stream on gPTP time, reserved by its own MSRP or
  by triib's entity service where that runs, and a Network Audio sheet
  listing the listeners that can play it, with the chosen one's status,
  format, stream and counters under them, kept up to date as other
  controllers change them, by asking again where entities send no
  notifications. plaa and triib's entity service greet each other as
  they share the port's reservations, and listeners on this computer
  say when triib must be updated to play there. plaa's entity shows
  controllers its app icon, and Scramble Tools' logo as its vendor's,
  PNG memory objects read through Address Access, and counts its
  stream's starts, stops and frames, and its interface's link and
  grandmaster changes, for them. Started again, plaa sends
  to the address its stream had last time at once, while MAAP claims
  one anew, so listeners hear it again within a fraction of a second.
  Where no ptp4l runs, plaa starts its own, `plaa-ptp4l@<interface>`,
  which the packages bring, and Network Audio says when ptp4l keeps no
  time for its stream.
- plaa listens too: its entity's stream input plays the stream connected
  to it, with Milan's input counters, the talkers it can take listed by
  Connect.
- plaa sends and takes the formats the avb crates set for every
  endpoint: the AVB community's Basic and Extended Audio profiles'
  AAF, in SR class A and B at 48, 96 and 192 kHz, and AM824 as MOTU's,
  Apple's and PreSonus's endpoints send, of 2 channels or 8; and meets
  a talker or listener whose format takes up to as many channels.
- Connect, beside Open on the start screen and in the toolbar: a menu of
  the talkers plaa can listen to, those sending in a format it plays and
  those that can change to one, which it changes as it connects, saying
  which other listeners that cuts off.
- The stream plaa listens to plays in a window as a file plays, titled
  by its talker, with plaa's volume, the visualizer and the media keys:
  pausing stops listening and closing the window stops it too. The
  inspector shows the talker and the stream as it comes, its counters,
  and its format, which it changes to another plaa takes.
- AVB Lite where no bridge reserves streams, as on a switch without AVB:
  plaa falls back from its own MSRP, or follows triib's entity service,
  declaring by CVU SRP, sending each listener it admits, up to 5, a
  unicast copy of its stream, taking one sent here, and answering
  GET_LITE_STATUS and SET_LITE_CONFIG, while its ptp4l runs the AVB Lite
  PTP profile, `plaa-ptp4l-lite@<interface>`.
- On a Mac, plaa sends through the Mac's own AVB entity, turned on in
  Audio MIDI Setup, as triib uses it: its controller reaches the entity
  through Apple's AVB framework, and plaa plays into the Core Audio
  device macOS makes of it while a listener is connected.
- Prism, a visualizer in three dimensions filling the window, drawn on
  the graphics card from shapes alone, no pictures, moved by the
  spectrum and its beats.
- Packages: a .deb for each of Debian 13 and Ubuntu 24.04 and 26.04, an
  .rpm for Fedora 44, the AUR's PKGBUILD, an MSI and zip for Windows and
  an installer for macOS, the Windows and macOS ones carrying FFmpeg,
  each installed, upgraded, run, made to play a video and removed in a
  clean system by the Release workflow before a release goes out.
- `plaa --interfaces` says whether plaa may use raw Ethernet and which
  wired interfaces could send an AVB stream.
- The assistant's models and keys shared with the other Scramble Tools
  apps, such as prev, in `~/.config/scramble/assistant.toml`: set up in
  one, they are there in the others, and a change reaches them while
  they run.

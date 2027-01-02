# plaa's interface text in English, the source for every other language.
#
# Each line is `key = text`. Keys stay the same in every language; only the
# text after `=` is translated. `{ $name }` is a value plaa fills in, such
# as a time or a file name; keep it, and move it where the language needs
# it. Plural and other variants use Fluent's selectors:
# https://projectfluent.org/fluent/guide/selectors.html
#
# Sections follow the parts of the interface. Keys shared by several
# parts are under "Common".

## Language

# This language's name in itself, as the Settings language list shows it,
# such as English, Deutsch or עברית.
language-name = English (US)

## Common

app-name = plaa
common-cancel = Cancel
common-close = Close
common-more = More

## Command line

usage-help =
    Usage: plaa [FILE OR ADDRESS]...

    Play video and audio files, and streams at addresses such as
    https://example.com/live.m3u8. Each opens in a window of the running
    plaa, which starts if needed.

    Options:
      -h, --help        Show this help
      -V, --version     Show the version
          --interfaces  Show the wired interfaces, and whether plaa can
                        send AVB streams on them
          --mcp         Serve MCP on stdin and stdout, for AI agents to
                        see what the running plaa plays and control it

## Start window

start-hint = Open a video or audio file, a stream or a web video.
start-open = Open
start-open-address = Open Address
# Opens a list of the talkers on the AVB network to listen to.
start-connect = Connect

## Actions, as buttons, tooltips and menus name them

action-open = Open
action-open-address = Open Address
open-file = Open file…
open-address = Open address…
action-settings = Settings
action-info = Inspector
action-loop = Loop
action-screenshot = Save Frame as Picture
action-play = Play
action-pause = Pause
# $seconds is how far the button moves, such as 10.
action-back = Back { $seconds } seconds
action-forward = Forward { $seconds } seconds
action-mute = Mute
action-unmute = Unmute
action-speed = Speed
action-tracks = Audio and Subtitles
action-full-screen = Full Screen
action-playlist = Playlist
action-chapters = Chapters
action-picture-in-picture = Picture in Picture
action-previous = Previous
action-next = Next
action-exit-full-screen = Exit Full Screen
action-quality = Quality
action-visualizer = Visualizer
action-network = Network Audio
action-cast = Cast
action-connect = Connect
action-assistant = Assistant

## What a sound file shows under its cover

visualizer-spectrum = Spectrum
visualizer-waveform = Waveform
visualizer-prism = Prism
visualizer-cover = Cover only

## The floating controls

overlay-keep-shown = Keep controls docked
overlay-auto-hide = Float controls over the picture

## Audio and subtitle tracks

tracks-audio = Audio
tracks-subtitles = Subtitles
tracks-off = Off
# A track the file gives no name or language, by its number.
tracks-numbered = Track { $number }

## The qualities a stream or a web video comes in

# A picture's height in lines, as qualities are named: 1080p.
quality-lines = { $lines }p
quality-audio-only = Audio only

## Inspector

info-title = Inspector
playlist-title = Playlist
chapters-numbered = Chapter { $number }
info-file = File
info-name = Name
info-address = Address
info-folder = Folder
info-size = Size
info-format = Format
info-duration = Duration
info-bit-rate = Bit rate
info-video = Video
info-audio = Audio
info-codec = Codec
info-dimensions = Dimensions
info-frame-rate = Frame rate
info-frames-per-second = { $rate } frames per second
info-pixel-format = Pixel format
info-decoding = Decoding
# $api is the graphics card interface, such as vaapi or d3d11va.
info-decoding-hardware = Graphics card ({ $api })
info-decoding-software = Processor
info-sample-rate = Sample rate
info-hertz = { $rate } Hz
info-channels = Channels
info-language = Language
info-no-sound = No sound
info-tags = Tags
# For a stream plaa listens to on the network: the talker sending it, and
# the stream as it comes.
info-talker = Talker
info-stream = Stream
# The talker's listeners other than plaa.
info-other-listeners = Other listeners
# The stream's SR class, A or B, by how often its frames come.
info-sr-class = SR class
# Over the talker's formats to change to: its other listeners do not take
# the new one.
info-format-cuts-off = A new format cuts off { $count ->
        [one] the talker's other listener.
       *[other] the talker's { $count } other listeners.
    }

## Dialogs

dialog-open = Open
dialog-filter-media = Video and audio
dialog-filter-all = All files
open-from-library = Photo Library
open-from-files = Files

address-title = Open Address
address-note = A web page with a video, such as a YouTube video's, or a stream or file on the network, such as https://example.com/live.m3u8.
address-label = Address
address-open = Open
address-recent = Recent
address-forget = Remove from recent

## Notices

notice-dialog-failed = The file dialog could not open: { $error }
notice-screenshot-saved = Saved “{ $name }”.
notice-screenshot-failed = The picture could not be saved: { $error }
notice-no-sound = Playing without sound: { $reason }
notice-loop-from = Loop from { $time }. Press again where it should end.
notice-loop-between = Looping { $from } to { $to }.
notice-loop-off = Loop off.

## Errors, shown in place of what could not play

error-needs-yt-dlp = This looks like a web page. plaa plays the videos on web pages with yt-dlp, which is not installed.
error-empty-list = This list has nothing to play.

## Settings

settings-title = Settings
settings-tab-appearance = Appearance
settings-tab-playback = Playback
settings-tab-storage = Storage
settings-tab-network = Network
settings-tab-language = Language
settings-tab-general = General
settings-tab-agents = Agents
settings-tab-assistant = Assistant
settings-version = plaa { $version } ({ $build })
settings-version-development = plaa { $version } (dev build, { $build })
settings-privacy = Privacy policy
settings-choose = Choose…

settings-appearance-system = Follow system
settings-appearance-light = Light
settings-appearance-dark = Dark
settings-colors = Colors
settings-system-accent = Use the system accent color
settings-omarchy-note = Colors are built from the accent of “{ $theme }”.
settings-system-accent-note = Colors are built from the system's accent color.
settings-system-accent-none = The system has no accent color, so plaa uses the one chosen below.
settings-accent-chosen-note = Colors are built from the color chosen below.
settings-controls = Controls
settings-overlay = Float controls
settings-overlay-note = The toolbar and playback controls float over the picture or the cover and slide away while the pointer rests or is outside the window.
settings-overlay-delay = Hide after
settings-overlay-delay-note = How long the pointer rests over what plays before the controls slide away.
settings-seconds = { $seconds } s
settings-transparency = Transparency
settings-transparency-note = How much of the picture shows through the floating controls.
settings-percent = { $percent }%
settings-corner-radius = Corner radius
settings-corner-radius-note = For dialogs and the floating controls.
settings-pixels = { $pixels } px
settings-animations = Animations
settings-animations-note = Sliding bars and panels, growing dialogs and springy buttons.
settings-animations-reduced = Off while the system asks for reduced motion.

settings-hardware = Use the graphics card
settings-hardware-note = Decodes video and encodes exports on it: uses less power, plays large videos smoothly and exports faster. Takes effect for files opened afterwards.
settings-audio-device = Sound output
settings-audio-device-system = System default
settings-microphone-note = Sound recordings take their sound from it, and screen and camera recordings too when they record sound.
settings-camera-note = Camera recordings take their pictures from it.
settings-camera-full = Record at full resolution
settings-camera-full-note = Records as large as the camera can, up to 4K, instead of 1080p at most. Files get larger, and a slow device may drop pictures.
settings-resume = Resume where you left off
settings-resume-note = Files start where they were when last closed.
settings-folder-playlists = Play the folder's other files
settings-folder-playlists-note = Opening one file lists the others in its folder, which play after it.
settings-streams = Streams and web videos
settings-stream-quality = Quality
settings-stream-quality-note = For streams and web videos that come in several qualities. Takes effect for what opens afterwards.
settings-quality-auto = Automatic, as tall as the screen
settings-quality-best = Best
settings-web-pages = Play web videos with yt-dlp
settings-web-pages-found = yt-dlp finds the video on pages such as YouTube's.
settings-web-pages-missing = yt-dlp is not installed. Install it to play the videos on pages such as YouTube's.
settings-default-app = Default app
settings-default-app-label = Open files with plaa
settings-default-app-note = Make plaa the app that opens video and sound files.
settings-default-app-note-windows = Windows lets you choose default apps only in its own Settings. This opens plaa's page there.
settings-default-app-note-macos = macOS asks you to confirm each type: MP4, MOV, MKV, WebM, MP3, M4A, FLAC and WAV.
# $set of the $total file types the button covers open with plaa.
settings-default-app-status = { $set } of { $total } file types open with plaa.
settings-default-app-button = Make Default
settings-default-app-button-windows = Open Settings
settings-default-app-no-entry = plaa's desktop entry is not installed, so the system cannot open files with it. Install plaa from a package.
settings-default-app-no-bundle = Open plaa from plaa.app to make it the default.
settings-default-app-failed = Could not make plaa the default: { $error }
settings-folders = Folders
settings-sound-recordings = Sound recordings
settings-video-recordings = Video recordings
settings-screenshots = Saved frames
settings-phone = From a Phone
settings-phone-sending = Send from a Phone
settings-phone-sending-note = While plaa is open, a phone on this network can send it videos and sound from a web page. Videos go to the video recordings folder and sound to the sound recordings folder. Each file plays as it arrives.
settings-phone-open = Open one of these addresses on the phone, or point its camera at the code.
settings-phone-copy = Copy
settings-phone-certificate = The phone's browser warns that the page's certificate isn't trusted, because plaa made it itself. Go on to the page, and bookmark it to come back.
# Keep the command as it is.
settings-phone-firewall = This computer's firewall keeps phones out of port { $port }. To let them in, run: sudo ufw allow { $port }/tcp
# Keep phone-port and plaa.toml as they are.
settings-phone-not-started = plaa couldn't serve the page on port { $port }: { $reason }. If another program has that port, set phone-port in plaa.toml to another one.
settings-phone-receiving = Receiving { $name }: { $percent }%
settings-phone-received = Received { $name }
settings-phone-incomplete = { $name } didn't arrive whole.
settings-phone-new-address = New Address
settings-phone-new-address-note = A new address stops the old one working on any phone that saved it.
# The page the phone opens. Short, since phone screens are narrow.
phone-page-title = Send to plaa
phone-page-intro = Pick videos or sound to send. They play in plaa on the computer as they arrive.
phone-page-pick = Choose Files
phone-page-waiting = Waiting
# $done and $total are sizes such as 12 MB.
phone-page-sending = Sending: { $done } of { $total }
phone-page-sent = Sent
phone-page-keep-open = Keep this page open until every file is sent.
phone-page-all-sent = All sent.
phone-page-not-media = plaa doesn't play this kind of file.
phone-page-too-big = This file is too big to send.
phone-page-incomplete = It didn't arrive whole. Send it again.
phone-page-unreachable = Can't reach the computer. Check that the phone is on the same network and plaa is open.
phone-page-not-saved = The computer couldn't save it: { $reason }
phone-page-wrong-key = This address is out of date. Open the one plaa shows under Settings, Storage.
# The name a received file gets when the phone sent none.
phone-file-name = From a phone

settings-interface-language = Interface language
# The first entry of the language list.
settings-language-system = Follow system
settings-track-languages = Track languages
settings-track-languages-note = Language codes such as en or fra, most wanted first, separated by commas. plaa picks audio and subtitles in these languages when a file has them.
settings-audio-languages = Audio
settings-subtitle-languages = Subtitles
settings-update-held = Updating waits until the recording ends.

## The AVB network, in Settings and the Network Audio sheet

settings-avb-interface = AVB interface
settings-avb-interface-note = The wired port plaa finds AVB and Milan talkers and listeners on. Sending needs a port with a PTP hardware clock, such as an Intel I210's.
settings-avb-missing = AVB is off, as avb-endpointd and gptpd, which it needs, aren’t installed. Everything else in plaa works without them. Get both at plaa.run, and AVB’s settings show here once they are installed.
settings-avb-off = Off
# An interface plaa can list streams on but not send from.
settings-avb-no-clock = { $interface } (lists only: no PTP clock)
settings-avb-off-mac = { $interface } (lists only: AVB is off)
settings-avb-interface-note-mac = The wired port plaa finds AVB and Milan talkers and listeners on. Sending goes through this Mac's own AVB entity, which needs AVB turned on for the port in Audio MIDI Setup's Network Device Browser.
settings-avb-talker-note-mac = plaa sends the sound of the window last played through this Mac's own AVB entity, to the listeners connected to it.
settings-avb-talker = Send what plays
settings-avb-talker-note = plaa becomes a Milan talker, sending the sound of the window last played to the listeners connected to it.
settings-avb-video-input = Show video sent here
settings-avb-video-input-note = This computer gets a video input on the network. When a controller connects a camera to it, plaa shows the camera in a window, and closing the window disconnects it.
settings-avb-wake = Open when a stream is connected
settings-avb-wake-note = When a controller connects a stream to this computer while plaa is closed, plaa opens to play it: sound while “Send what plays” is on, video while “Show video sent here” is on.
# $stream is the stream's name, as "Call"; $error is the sound
# device's own words, as avb-endpointd gives them, often in English.
settings-avb-audio-error-output = { $stream } sends silence: { $error }
settings-avb-audio-error-input = { $stream } plays nowhere: { $error }
settings-camera-sharing = Camera Sharing
settings-camera-sharing-note = Other devices on the network can connect to this computer’s camera while sharing is on. Turning your camera off in a call stops sharing too, until the call ends.
settings-camera-share = Share my camera
settings-camera-share-off = Off. Calls can still use the camera.
settings-camera-share-on = On. No one is watching.
settings-camera-share-watched = On. Watched by { $names }.
settings-camera-share-held = Paused while a call has its camera off.
settings-camera-sharing-unplugged = A camera that isn’t plugged in
settings-camera-sharing-none = No camera is plugged in.
settings-camera-sharing-old = avb-endpointd on { $interface } is too old to share a camera. Update it to share one.
settings-mic-sharing = Mic Sharing
settings-mic-sharing-note = Other devices on the network can listen to this computer’s microphone while sharing is on. Muting yourself in a call silences sharing too, until the call ends.
settings-mic-share = Share my microphone
settings-mic-share-off = Off. Calls can still use the microphone.
settings-mic-share-on = On. No one is listening.
settings-mic-share-heard = On. Heard by { $names }.
settings-mic-share-held = Paused while a call has you muted.
settings-mic-sharing-unplugged = A microphone that isn’t plugged in
settings-mic-sharing-old = avb-endpointd on { $interface } is too old to share a microphone. Update it to share one.
settings-sharing-no-interface = Choose an AVB interface above to share.
settings-sharing-not-running = avb-endpointd isn’t running on { $interface }. Turning on “Send what plays” starts it.
# plaa's name as a Milan entity, by default.
avb-could-not-start = Could not use { $interface }: { $error }
network-title = Network Audio
network-off = Turn on Send what plays in Settings to play on the network.
network-blocked = Not sending: { $reason }
network-waiting = Ready to send, waiting for a listener to connect.
network-sending = Sending to the listeners connected.
network-looking = Looking for listeners…
# gptpd keeps the network's time, which plaa's stream is sent by and
# listeners play it by. It is a program of its own, which plaa's and
# triib's releases offer.
network-ptp-starting = Starting gptpd, which keeps the network time plaa's stream is sent by…
network-ptp-missing = gptpd is not running, so plaa's stream keeps no network time and listeners may not play it. Install gptpd, from plaa's or triib's releases.
network-ptp-failed = gptpd is not running, so plaa's stream keeps no network time and listeners may not play it: { $reason }
network-ptp-watching = gptpd is not running, so plaa keeps no network time and may not show video from the network on time. Install gptpd, from plaa's or triib's releases.
# This computer's clock as the network's grandmaster, the clock every
# other one follows, as gptpd ranks it: $priority1 is its priority1, a
# number from 0 to 254 where lower ranks higher, and $config the file
# that sets it.
network-clock-grandmaster = This computer keeps the network's time, as its grandmaster (priority1 { $priority1 }, set in { $config }).
network-clock-capable = This computer can keep the network's time, should it rank first (priority1 { $priority1 }, set in { $config }).
network-clock-never = This computer never keeps the network's time (priority1 255, set in { $config }).
network-no-listeners = No listener on the network can play plaa's sound.
network-no-video-listeners = No video listener on the network can show plaa's camera.
avb-pipewire-alsa = Install pipewire-alsa so AVB streams can use the sound server’s microphone and speakers.
# A listener with several inputs: its name and the input's.
network-stream = { $entity }: { $stream }
network-play-on = Play on { $listener }
network-stop-on = Stop playing on { $listener }
network-choose-format = Choose a format to play on { $listener } in
network-failed = Could not connect: { $reason }
# Under a listener on this computer, such as one of triib's entities, while
# triib's entity service is too old to pass plaa's stream to it.
network-choose = Choose a listener to see how it takes its stream.
network-no-sources = No talker on the network sends in a format plaa plays, or can change to one.
# $talker is a talker's name, or its name and its output's.
network-listen-stop = Stop listening to { $talker }
network-listen-lite = The port runs AVB Lite, which reserves no streams: plaa plays only what reaches this computer anyway.

# The Connect menu: the talkers on the AVB network plaa can listen to,
# those sending in a format it plays, then those that change format.
connect-looking = Looking for talkers…
# plaa listens through its entity, which exists only while it sends.
connect-off = Turn on Send what plays in Settings to listen to talkers here.
# $reason is why plaa's entity cannot run, as network-blocked gives it.
connect-blocked = plaa cannot listen here: { $reason }
connect-sending = Sending in a format plaa plays
connect-changing = Changing to a format plaa plays
# The Connect menu's heading over the talkers of video plaa can watch.
connect-video = Video
# A talker of video to watch: its name, and how its video is coded, such as H.264.
connect-watch = { $talker } ({ $codec })
watch-finding = Looking for { $talker }'s stream…
watch-reserving = Waiting for { $talker } to send…
watch-failed = { $talker }'s stream cannot be reserved: { $reason }
watch-blocked = plaa cannot watch { $talker }: { $reason }
# A talker that changes to $format for plaa, under connect-changing.
connect-change = { $talker }, in { $format }
connect-change-cuts-off = { $talker }, in { $format }, cutting off { $count ->
        [one] its other listener
       *[other] its { $count } other listeners
    }

# The listener chosen: how its input takes its stream. A reservation is
# the bandwidth the network sets aside for a stream.
network-status = Status
network-not-connected = Not connected
network-from = From { $stream }
network-from-receiving = From { $stream }, receiving
network-from-waiting = From { $stream }, waiting for the talker
network-from-failed = From { $stream }, the talker's reservation failed: { $reason }
# Whether the listener's media clock follows the stream's.
network-media-clock = Media clock
network-locked = Locked to the stream
network-not-locked = Not locked
network-format = Format
# The formats both the listener and plaa's stream can be in.
network-formats = Formats it can take from plaa
# A stream's ID, as in 0xd111e597f5440000.
network-stream-id = Stream ID
# The MAC address the stream is sent to.
network-destination = Destination
# How long the stream's frames take to reach the listener, as the
# switches on the way add it up.
network-latency = Latency
network-microseconds = { $time } µs
network-frames = Frames received
# Frames that came with a sequence number other than the next, as when
# some were lost.
network-out-of-sequence = Frames out of sequence
# How often the stream stopped coming while it was taken.
network-interrupted = Interruptions
# Frames that came after, or long before, their time to be played.
network-late = Late frames
network-early = Early frames
network-entity-id = Entity ID

# Why a stream's reservation failed, by the MSRP failure codes of IEEE
# 802.1Q (35.2.2.8.7). A bridge is an AVB switch; the egress port is the
# port a stream leaves a bridge by.
msrp-failure-1 = insufficient bandwidth
msrp-failure-2 = insufficient bridge resources
msrp-failure-3 = insufficient bandwidth for the traffic class
msrp-failure-4 = stream ID in use by another talker
msrp-failure-5 = destination address already in use
msrp-failure-6 = pre-empted by a stream of higher rank
msrp-failure-7 = reported latency has changed
msrp-failure-8 = egress port is not AVB capable
msrp-failure-9 = use a different destination address
msrp-failure-10 = out of MSRP resources
msrp-failure-11 = out of MMRP resources
msrp-failure-12 = cannot store the destination address
msrp-failure-13 = priority is not an SR class priority
msrp-failure-14 = frames too large for the medium
msrp-failure-15 = fan-in port limit reached
msrp-failure-16 = first value changed for a registered stream
msrp-failure-17 = VLAN blocked on the egress port
msrp-failure-18 = VLAN tagging disabled on the egress port
msrp-failure-19 = SR class priority mismatch
msrp-failure-unknown = unknown reason
# $bridge is the MAC address of the bridge reporting the failure.
msrp-failure-at = { $reason }, at the bridge { $bridge }

## The macOS menu bar

menu-about = About plaa
menu-settings = Settings…
menu-services = Services
menu-hide = Hide plaa
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit plaa
menu-file = File
menu-open = Open…
menu-open-address = Open Address…
menu-close = Close Window
menu-edit = Edit
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
menu-select-all = Select All
menu-undo = Undo
menu-redo = Redo
menu-trim = Trim…
menu-split = Split Clip
menu-rotate-left = Rotate Left
menu-rotate-right = Rotate Right
menu-flip-horizontal = Flip Horizontal
menu-flip-vertical = Flip Vertical
menu-revert = Revert to Original
menu-export = Export…
menu-view = View
menu-playback = Playback
menu-play-pause = Play or Pause
menu-to-start = Go to Start
menu-previous-chapter = Previous Chapter
menu-next-chapter = Next Chapter
menu-faster = Faster
menu-slower = Slower
menu-normal-speed = Normal Speed
menu-ab-loop = Loop Between Two Points
menu-previous-frame = Previous Frame
menu-next-frame = Next Frame
menu-volume-up = Louder
menu-volume-down = Quieter
menu-mute = Mute or Unmute
menu-next-subtitles = Next Subtitles
menu-next-audio = Next Audio Track
menu-window = Window
menu-minimize = Minimize
menu-zoom = Zoom
menu-bring-all-to-front = Bring All to Front

## Editing

action-edit = Edit
title-edited = { $name } (edited)
edit-trim = Trim
edit-trim-apply = Trim
edit-split = Split clip
edit-remove-clip = Remove clip
edit-done = Done
edit-rotate-left = Rotate left
edit-rotate-right = Rotate right
edit-flip-horizontal = Flip horizontally
edit-flip-vertical = Flip vertically
edit-undo = Undo
edit-redo = Redo
edit-revert = Revert to original
action-export = Export

## Exporting

export-title = Export
export-format = Format
export-size = Size
export-h264 = H.264
export-hevc = HEVC
export-av1 = AV1
export-gif = GIF
export-gif-note = No sound, at most { $rate } pictures a second; plays on a loop
export-audio-only = Sound only
export-size-original = { $lines }p, as it is
export-on-graphics-card = Encoded on the graphics card ({ $api })
export-on-processor = Encoded on the processor, which takes longer
export-no-encoder = No encoder for this format opens here
export-checking = Looking for an encoder…
export-sound-format = Sound format
export-quality = Quality
export-aac = AAC
export-mp3 = MP3
export-opus = Opus
export-flac = FLAC
export-alac = ALAC
export-wav = WAV
export-aac-note = Compressed; plays almost everywhere, Apple’s devices included
export-mp3-note = Compressed; plays everywhere
export-opus-note = Compressed; the best sound for its size, though not every player takes it
export-flac-note = Lossless: the sound exactly as it is, in an open format
export-alac-note = Lossless: the sound exactly as it is, as Apple’s devices play it
export-wav-note = Uncompressed: the sound exactly as it is, in the largest files
export-kilobits = { $rate } kb/s
export-bits = { $bits }-bit
export-rate-lower = Saved at { $rate } kHz, below the file’s { $file } kHz
export-choose = Export…
export-name = { $name } export
export-name-edited = { $name } edited
export-progress = Exporting “{ $name }”
export-stop = Stop exporting
notice-exported = Exported “{ $name }”
notice-export-stopped = Export stopped
notice-export-failed = Couldn’t export: { $error }
close-title = Close without exporting?
close-unexported = The changes to “{ $name }” are lost unless you export them.
close-exporting = Exporting “{ $name }” stops, and what it wrote so far is lost.
close-anyway = Close
close-quit-anyway = Quit

## Recording

record-title = Sound recording
record-file-name = Sound recording
record-start = Record
record-stop = Stop recording
record-no-input = No microphone
record-microphone = Microphone
record-default-microphone = The system’s default
record-playing = What the computer plays
record-mono = mono
record-stereo = stereo
record-channels = { $count } channels
# The input's sample rate and channels, as "48 kHz · stereo".
record-input-format = { $rate } kHz · { $channels }
record-input-format-lowered = { $rate } kHz · { $channels }, saved at { $saved } kHz
action-record-sound = Record sound
open-record-sound = New sound recording
start-record-sound = Record Sound
menu-record-sound = New Sound Recording
record-screen-title = Screen recording
record-screen-file-name = Screen recording
record-screen-whole = Screen
record-screen-number = Screen { $number }
record-screen-main = Screen { $number } (main)
record-screens = Screens
record-windows = Windows
record-screen-what = What to record
# The most pictures a second a screen recording keeps, as "60 fps".
record-rate = { $rate } fps
record-rate-every = Every picture
record-rate-tip = Pictures a second
# The recording's size, and the pictures it dropped as the encoder fell
# behind, as "12.3 MB · 4 dropped".
record-dropped = { $size } · { $count } dropped
record-screen-window = Window
# What is shared and its size, as "Whole screen · 3840 × 2160".
record-screen-size = { $what } · { $width } × { $height }
record-screen-ended = No longer shared
record-screen-again = Choose again
record-screen-failed = Couldn’t record the screen
record-sound = Sound
record-no-sound = No sound
# How much louder the input is taken, for a quiet microphone.
record-gain = Louder
record-gain-value = +{ $decibels } dB
record-level-automatically = Level automatically
record-hide-title = plaa hides while it records
record-hide-tray = To stop recording, click the red dot plaa puts in the tray, or open plaa again.
record-hide-reopen = To stop recording, open plaa again.
record-hide-start = Start recording
record-tray-title = plaa is recording the screen
record-tray-tip = Click to stop recording
action-record-screen = Record screen
open-record-screen = New screen recording
start-record-screen = Record Screen
menu-record-screen = New Screen Recording
record-camera-title = Camera recording
record-camera-file-name = Camera recording
record-camera = Camera
record-camera-failed = Couldn’t open the camera
record-name-title = Name the recording
record-name-note = It’s saved as “{ $name }” in { $folder }.
record-name-label = Name
record-name-keep = Keep
record-name-rename = Rename
record-name-taken = There’s already a file named “{ $name }” there.
record-name-invalid = A name can’t have any of these: / \ : * ? " < > |
record-name-failed = Couldn’t rename it: { $error }
action-record-camera = Record camera
open-record-camera = New camera recording
start-record-camera = Record Camera
menu-record-camera = New Camera Recording
notice-no-camera = There is no camera to record
notice-recorded = Saved “{ $name }” in { $folder }
notice-record-failed = Couldn’t record: { $error }

## Outside control: AI agents, through plaa --mcp

settings-allow-outside-control = Allow outside control
settings-allow-outside-control-note = AI agents such as Claude Code can see what plays in plaa and control it, through plaa --mcp. plaa asks before each new agent.
# $agents is a list of agent names, such as claude-code.
settings-allowed-agents = Allowed: { $agents }
settings-forget-agents = Forget
settings-ask-before-note = Ask before an agent:
settings-ask-reading = Sees what plays, or the picture
settings-ask-playing = Controls playback, the sound or full screen
settings-ask-opening = Opens a file or closes a window
settings-ask-editing = Edits a file or exports it
# $agent is the agent's name, such as Claude Code.
agent-prompt-title = Allow { $agent } to control plaa?
agent-prompt-body = { $agent } asks to use plaa's outside control, to see what plays and control it. You can turn outside control off in Settings.
agent-prompt-allow = Allow
agent-prompt-deny = Don't allow
# The prompt before an agent's tool runs; $agent is the agent's name.
agent-ask-read = Let { $agent } see what plays here?
agent-ask-play = Let { $agent } control playback here?
agent-ask-open = Let { $agent } open or close a window?
agent-ask-edit = Let { $agent } edit or export here?
agent-working = { $agent } is working…
# $tool is the name of what the agent asks to do, such as Seek.
agent-ask-body = { $agent } asks to use “{ $tool }”. Settings chooses what plaa asks about.

## Casting to a TV or speaker on the network

cast-looking = Looking for TVs and speakers…
cast-none = No TV, speaker or Chromecast was found.
# $renderer is the TV's or speaker's name.
cast-stop = Stop playing on { $renderer }
notice-casting = Playing on { $renderer }.
notice-cast-failed = Could not play on { $renderer }: { $reason }
cast-web-page = Web pages cannot be cast yet: open the video's own address instead.

## The assistant panel, and its models in Settings

assistant-add-another = Add a model…
assistant-add-model = The assistant needs a model: a cloud model with its API key, or a local model.
assistant-ask = Ask about what plays
# $model is the model's name, as in assistant-problem-context.
assistant-compacted = The chat was getting too long for { $model } to read at once, so its earlier part was summarized. The assistant may look again at what it saw.
assistant-compacting = Summarizing the earlier chat
# A heading in the model menu for models on this computer; $provider is
# the server, such as Ollama.
assistant-group-local = { $provider } on this computer
# A heading for models on another computer; $host is its address, such
# as 192.168.4.61.
assistant-group-remote = { $provider } at { $host }
assistant-new-chat = New chat
assistant-no-model = Add a model in Settings first.
assistant-open-settings = Add a model
# Why the assistant's model did not answer. $model is the model's name,
# such as qwen3.8; $provider is who serves it, such as Anthropic or Ollama.
assistant-problem-context = The conversation no longer fits in what { $model } can read at once. Start a new chat, or choose a model that can read more.
assistant-problem-credit = { $provider } says the account has no credit. A new account needs some bought on { $provider }'s site before its key works; then try again.
assistant-problem-key = { $provider } turned down the API key. Check it in Settings.
assistant-problem-model = { $provider } has no model named { $model }. Check its name in Settings.
# $message is what the provider said, untranslated.
assistant-problem-other = { $model } did not answer: { $message }
assistant-problem-rate = { $provider } asks to slow down. Try again in a moment.
# $message is the provider's own words, untranslated, such as which limit
# was reached and when to try again.
assistant-problem-rate-said = { $provider } asks to slow down: { $message }
assistant-problem-refused = { $model } declined to answer.
assistant-problem-unavailable = { $provider } is busy or having trouble. Try again in a moment.
assistant-problem-unreachable = plaa could not reach { $provider }. Check your connection, or that the server is running.
assistant-running = Running…
assistant-send = Send
assistant-shortened = The chat was too long for { $model } to read at once, so earlier tool results were left out. The assistant may look again at what it saw.
assistant-stop = Stop
assistant-stopped = Stopped.
# $model is the model's name, such as claude-sonnet-5.
assistant-switched = Now talking to { $model }.
assistant-thinking = Thinking…
# Folded away above a reply: what the model thought before it.
assistant-thoughts = Thoughts
assistant-title = Assistant
settings-assistant-add = Add a model
settings-assistant-add-button = Add
# $model is the model's name.
settings-assistant-added = { $model } answered and is added.
settings-assistant-added-tag = Added
# $example is an address, such as http://localhost:11434.
settings-assistant-address = Address, such as { $example }
settings-assistant-change-key = Change key
# The menu entry for a server that speaks OpenAI's API.
settings-assistant-compatible = OpenAI-compatible server
# The menu of how much a local model reads at once.
settings-assistant-context = Context
settings-assistant-context-note = More lets the assistant keep more of a chat in mind, but the model takes more memory and may answer more slowly.
# $thousands is the size in thousands of tokens, such as 32.
settings-assistant-context-size = { $thousands }K tokens
# Opens the provider's page that fixes the problem shown, such as billing.
settings-assistant-fix-it = Open the page
# $provider is a local server, such as Ollama; $address is where it answered.
settings-assistant-found-at = { $provider } is running at { $address }.
settings-assistant-found-none = { $provider } has no models yet. Download one with it, then look again.
settings-assistant-get-key = Get an API key
settings-assistant-get-server = Get { $provider }
settings-assistant-in-use = In use
settings-assistant-key = API key
# $error is what the keychain said.
settings-assistant-key-failed = The key could not be kept in the keychain: { $error }
settings-assistant-key-kept = Your { $provider } key is kept in the system's keychain.
settings-assistant-key-needed = This model needs an API key.
settings-assistant-key-refused = { $provider } turned down this key. Check that it was copied whole, from the right account.
# $provider is a cloud provider, such as Anthropic.
settings-assistant-key-where = Make a key on { $provider }'s site and paste it here.
settings-assistant-look-again = Look again
settings-assistant-looking = Looking for models…
# $example is a model name, such as claude-sonnet-5-5.
settings-assistant-model = Model, such as { $example }
settings-assistant-no-server = plaa found no { $provider } running on this computer. Start it, or give its address below.
settings-assistant-https = On Android, plaa connects to { $provider } over https only. Give an address below that starts with https://, and check that the server is running.
settings-assistant-no-tools = Can't use tools, which the assistant needs
settings-assistant-none = No models yet. Add one below: a local model, such as Ollama's, stays on this computer; a cloud model needs an API key from its provider.
settings-assistant-note = The models the assistant panel can talk to. Keys are kept in the system's keychain.
# Shows the address field, to use a server on another computer.
settings-assistant-other-address = Use another address
settings-assistant-recommended = Recommended
settings-assistant-remove = Remove
settings-assistant-sees = Sees pictures
settings-assistant-trying = Trying…
settings-assistant-use = Use
settings-assistant-use-key = Continue
settings-assistant-uses-tools = Uses tools

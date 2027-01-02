# Releasing plaa

Everything a release ships is built from this repository:

| Path | What |
|---|---|
| `data/run.plaa.desktop` | Desktop entry |
| `data/run.plaa.metainfo.xml` | AppStream metadata, with the release history |
| `data/icons/hicolor/scalable/apps/run.plaa.svg` | The app icon, which `scripts/make-icons.sh` renders into the hicolor PNGs every package picks up, `data/icons/plaa-1024.png` for macOS and `packaging/windows/plaa.ico` |
| `packaging/licenses/` | The licenses of the fonts plaa carries, from scramble-ui |
| `docs/THIRD-PARTY.md` | The libraries, fonts and crates plaa is built from or carries, with their licenses, written by `scripts/third-party.py`, to run again after dependencies change, as CI fails while it is out of date; every package carries it |
| `docs/THIRD-PARTY-LICENSES.txt` | The crates' license texts, written and checked by the same script and in every package; after a new Rust release, run it with `--rust` |
| `docs/THIRD-PARTY-FFMPEG.txt` | The license texts of the libraries inside the Windows and Arch packages' FFmpeg. When that build changes, the release workflow's `ffmpeg-sources` job fails and keeps the new file as `ffmpeg-notices`, to commit here |
| `scripts/dist-install.sh` | Installs a build of plaa and the files above into a system layout; the Linux packages use it |
| `packaging/linux/` | Debian and RPM packages, each built by `build.sh` in a container of the release it is for and made with nfpm (`packaging/nfpm.yaml`); they depend on avb-endpointd and run `avb-check` |
| `packaging/arch/plaa/` | The release's `PKGBUILD`, whose install script does the same |
| `packaging/arch/website/` | The website's Arch package, the same with its own FFmpeg |
| `packaging/windows/` | Windows MSI (WiX 5) and zip, made by `build.ps1`, carrying FFmpeg's DLLs and libass's, which `libass.ps1` builds with vcpkg; `ffmpeg-sources.sh` gathers the sources of the FFmpeg build |
| `packaging/macos/` | plaa.app, carrying FFmpeg and libass, and its installer package, made by `bundle.sh --pkg` around `distribution.xml`, signed and notarized as [macOS signing](#macos-signing) says, with the BPF access helper |
| `.github/workflows/release.yml` | Builds all of them for a tag and drafts the GitHub release once the installer tests pass |
| `packaging/omarchy/`, `.github/workflows/omarchy.yml` | Prepare a published release for Omarchy, as [Omarchy](#omarchy) says |
| `packaging/android/` | plaa for Android, as [Google Play](#google-play) says |
| `packaging/tests/` | The installer tests: each package installed, upgraded, run, made to play a video and removed in a clean system, as [Installer tests](#installer-tests) says |
| `site/`, `.github/workflows/site.yml` | The website, plaa.run, published to GitHub Pages whenever it changes on main and when a release is published, its download table filled in from the latest release |
| `BUILD`, `.gitattributes` | The commit, which `git archive` and GitHub's source archives write into `BUILD` for the version line of a build without `.git`, as the PKGBUILD's |

The Linux packages are built for x86_64 and ARM64 on GitHub's runners of
that architecture, the Windows ones for x64 and ARM64, and the macOS
ones for Apple Silicon and Intel Macs. The Intel one is built on
GitHub's last Intel runner, macos-15-intel, where Homebrew, which has
made no Intel bottles since 7.0, builds FFmpeg, libass and what they
need from source; `packaging/macos/homebrew-cache.sh` keeps those
builds in the Actions cache, one for each set of versions, as they take
hours. A tag's run sees only its own cache and main's, so after a new
FFmpeg or libass, run the workflow by hand on main with only macOS
before tagging. The Intel package can be built this way until
Homebrew stops running on Intel Macs, in September 2027, or GitHub
retires the runner, in the fall of 2027.

GitHub has no RISC-V runners, so the RISC-V packages, .debs for Debian
13 and Ubuntu 24.04 and 26.04 and an .rpm for Fedora 44, are built on
x86_64 against each release's riscv64 libraries (`PLAA_CROSS=riscv64
packaging/linux/build.sh IMAGE OUT`), and tested under QEMU, which
leaves out raw Ethernet. Debian and Ubuntu install them
beside their own; Fedora builds RISC-V as an alternative architecture,
whose libraries come from its RISC-V koji
(`riscv-koji.fedoraproject.org/repos-dist/f44`), unsigned, into a root
of their own, and the test runs in Fedora's RISC-V container image from
its alternative architectures' downloads, checked against its published
checksum. Arch's PKGBUILD is built and tested on Arch and, as
Docker Hub's Arch image is x86_64 only, on Arch Linux ARM from the
system it offers for download (`packaging/tests/linux/arch-port-image.sh`).
The release also carries a ready-made package for each of the two
processors, from `packaging/arch/website/PKGBUILD`, which takes the
shared PKGBUILD and puts BtbN's FFmpeg in `/usr/lib/plaa`, so that a
change to Arch's FFmpeg does not stop plaa; avb-endpointd's and gptpd's
packages go beside it. The PKGBUILD attached to the release, which
Omarchy uses, keeps the system's FFmpeg. BtbN's ARM64 build has no
VA-API.
The PKGBUILD lists riscv64 too, for Arch Linux RISC-V, which no test runs.

Windows has no 32-bit x86 packages: Windows 11 has no 32-bit edition,
and neither does the FFmpeg build plaa carries. On a Raspberry Pi with
the 64-bit Raspberry Pi OS, which is built on Debian 13, the package to
install is Debian 13's ARM64 one.

Each Linux package also goes in one download with the avb-endpointd and
gptpd it needs, such as `plaa-X.Y.Z-debian13-amd64.tar.gz`, made by
`packaging/linux/downloads.sh`. `sh install.sh` in it installs them and
leaves a helper alone where a newer one is installed. They stay packages
of their own, so that triib and foon, which use the same ones, install
beside plaa.

Packages are built with `PLAA_PRODUCTION=1`, which makes the installed
copy: settings in `plaa.toml` (`~/.config` on Linux, `%APPDATA%\plaa` on
Windows, `~/Library/Application Support/plaa` on macOS), state and cache
under `plaa`, app id `run.plaa`. Builds without it
are development builds, which keep their own.

## What each system needs

- **Linux:** FFmpeg from the system, whose libraries change names from
  release to release, so each release of Debian, Ubuntu and Fedora gets
  a package of its own, built in a container of it:
  `plaa_X.Y.Z-1~debian13`, `~ubuntu24.04`, `~ubuntu26.04` and
  `plaa-X.Y.Z-1.fc44`. Each depends on what the programs link, as
  `dpkg-shlibdeps` and `rpmdeps` read them, so Fedora's package takes
  Fedora's FFmpeg or RPM Fusion's alike, and on what plaa loads as it
  runs: libass, the window system's libraries, and Vulkan with Mesa's
  drivers, whose software driver draws the picture where no graphics
  card can (without a Vulkan driver, wgpu turns to OpenGL, which panics
  configuring the window under some systems, as on Ubuntu 26.04 without
  a GPU); the Arch package only suggests a Vulkan driver, as pacman
  would otherwise pick NVIDIA's for anyone without one, and Arch's
  OpenGL draws where there is none. AVB comes from avb-endpointd, the
  daemon from the Linux-AVB-Endpoint repository that runs this
  computer's AVB entity, which the packages depend on, at least the
  version plaa is built with: its package grants its `avb-netraw`
  `CAP_NET_RAW`, which opens raw sockets for the daemon and for plaa's
  controller, so plaa holds no capability; it brings `avb-link@`, which
  keeps a stream's frames on one transmit queue with EEE and PAUSE off
  the link, RealtimeKit, ethtool and iproute2, and depends on gptpd,
  from the gptp repository. No distribution carries either, so each
  release carries their debs and rpms too, of the versions
  `AVB_ENDPOINTD_VERSION` and `GPTPD_VERSION` in release.yml name, and
  the Arch package needs avb-endpointd's PKGBUILD built first. Never
  carry either older than the newest one in any Scramble Tools app's
  current release, as updating plaa beside that app could then fail. On
  30 December 2026 those were gptpd 0.2.5 and avb-endpointd 0.8.0; check
  again just before tagging. The
  packages say when no wired interface has a PTP hardware clock, stop
  the ptp4l services and plaa-link@ an older plaa ran, and say as they
  install what they change on the system and why. The macOS installer's
  first page does the same. There is no plain archive, AppImage or
  Flatpak, as none can depend on the daemon's package, and an archive
  would hold one release's FFmpeg names.
- **macOS:** plaa's own FFmpeg and SRT (`packaging/macos/ffmpeg.sh`), with
  libass and the other libraries from Homebrew, inside plaa.app, built on
  the oldest macOS supported, macOS 15, as Homebrew builds them for the
  macOS it runs on and no longer builds for macOS 14; the app claims the newest macOS any of its parts needs, and
  the installer refuses an older one. `Contents/Resources/licenses/
  libraries.txt` names each library, its version, license and source,
  and the release carries those sources. For AVB, plaa needs the BPF
  devices, `/dev/bpf*`, which are root's alone at every start: the
  installer package puts `plaa.app` in /Applications, adds the user
  installing it to the `access_bpf` group, and installs the launch daemon
  `run.plaa.bpf`, which opens the devices to that
  group at every start, as triib's and Wireshark's ChmodBPF do with the
  same group. `sudo "/Library/Application Support/plaa/uninstall"`
  removes it all. As it opens, the installer warns when the Mac has no
  AVB Ethernet port.
- **Windows:** FFmpeg's DLLs, BtbN's shared GPL build
  (https://github.com/BtbN/FFmpeg-Builds), beside plaa.exe, with
  FFmpeg's license, and libass with the libraries it needs (FreeType,
  HarfBuzz, FriBidi and theirs), built as DLLs by vcpkg at the commit
  the workflow pins, each with its license in `licenses`. They use the
  Visual C++ runtime, whose DLLs a clean Windows lacks, so those go
  beside them too, keeping Microsoft's signatures. The MSI installs for
  the current user, with no administrator prompt, adds plaa to the
  Start menu, and offers it in Open With for video and audio files
  without taking them over. It also gives plaa a page in Settings'
  Default apps, with file types of its own, plaa.Video, plaa.Audio and
  plaa.Playlist, which Make Default in plaa's Settings opens; the file
  types are listed once, at the top of `plaa.wxs`, and a test checks
  that `default_app.rs` counts the same ones.

The release offers the corresponding source of everything GPL it
carries: each macOS job attaches the sources Homebrew built from
(`*-macos-arm64-library-sources.tar` and
`*-macos-x86_64-library-sources.tar`), and the App Store edition's
(`*-mac-app-store-library-sources.tar`); the
Windows jobs attach the source archives vcpkg built from
(`*-windows-library-sources.zip`) and, for FFmpeg, FFmpeg's source at
the commit of the build, BtbN's scripts at theirs and each library
they build for x64 and ARM64, fetched as the scripts fetch them
(`*-ffmpeg-sources.tar`), with those the Arch packages' builds add.

The FFmpeg build is pinned by its tag, version and SHA-256 in
`release.yml`, `ci.yml` and `packaging/arch/website/PKGBUILD`. BtbN keeps daily builds for 14 days and
each month's last build for two years, so pin a month's last build,
and try its ARM64 one: September 2026's crashes as it loads
(BtbN/FFmpeg-Builds#675). To move to a newer one, take its tag from
BtbN's releases, the FFmpeg version from its file names, FFmpeg's
commit from that version's hash, and the scripts' commit as the one
BtbN tagged; then update the SHA-256 of both zips. The Windows builds and the macOS
download carry FFmpeg with the x264 and x265 encoders, as other free players' downloads do
(`docs/PLAN.md`, Risks).

## Encryption on Apple's systems

On macOS and iOS plaa carries no encryption of its own, so that Apple's
questions about it can be answered with the system's alone:

- HTTPS, Chromecast and the page phones send files from use Secure
  Transport, in plaa's code through scramble-ui's
  `scramble-tls` and `native-tls`, and in FFmpeg. It speaks TLS 1.2 at most.
- FFmpeg's AES and DES, for encrypted HLS, MP4 and SRTP, and SRT's
  passphrases use CommonCrypto, by the patches in
  scramble-media's `apple` folder.
  FFmpeg's other ciphers are left out, and with them Audible's .aa files.
- What stays only hashes or checks signatures, as of updates.

The patches and scripts are shared with the other Scramble Tools apps and
come from scramble-media at the commit `Cargo.toml` pins, fetched by
`packaging/apple/shared.sh`. Its `check-encryption.sh` runs on every app
the bundle scripts make and stops when a program or library in it holds a
cipher. Its `ffmpeg.sh` builds the Mac's FFmpeg and SRT and compares the
patched ciphers with stock FFmpeg's results. A new FFmpeg or SRT needs its
patch tried again, there first.

Signing for the App Store runs that check again and answers Apple's question
in the app, with `ITSAppUsesNonExemptEncryption` false.

## Steps

1. Update the version in `Cargo.toml`, the workspace version and the
   versions of the `plaa-*` crates under `[workspace.dependencies]`, and
   run `cargo check` so `Cargo.lock` follows; update `pkgver` in
   `packaging/arch/plaa/PKGBUILD` and add a `<release>` to the metainfo.
2. Write the version's section in `CHANGELOG.md`, as `## [X.Y.Z]`; the
   release notes are taken from it, or made by GitHub when there is none.
   Changes go under `## Unreleased` as they land, which the release
   renames to `## [X.Y.Z] - YYYY-MM-DD`.
3. Try the packaging without releasing: run the Release workflow by hand
   (Actions, Release, Run workflow), which builds every package as an
   artifact and runs the installer tests on them, or with "Packages to
   build" only one system's, such as
   `gh workflow run release.yml -f only=windows`.
4. Before plaa's next release, check that a triib newer than 1.8.0 is
   out: 1.8.0 cannot be installed beside plaa's Linux packages.
5. Tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`. The workflow
   checks that the tag matches `Cargo.toml`, builds the packages and
   drafts a release with them, the sources of their libraries,
   `SHA256SUMS`, and a `PKGBUILD` with the source checksum filled in,
   beside its `plaa.install`. Check that the draft has every file, try the
   update to it on a Mac with
   `gh workflow run mac-update.yml -f draft=vX.Y.Z`, and add Android's
   download, as [Google Play](#google-play) says. Then the shared
   process takes the version and the tag's run, which has to have
   succeeded, checks the draft and marks it ready. From then on nothing
   in it may change, its text included. The owner publishes it with the
   Publish button on Scramble Tools' admin site, which covers no store;
   until that works, it stays a draft. Never change a published file: a fix
   takes a new version. Publishing rebuilds
   plaa.run, whose download table
   lists the release's files: a row for each kind of package it has, a
   .deb or .rpm row for each distribution, and the Arch row's processors
   from the PKGBUILD's `arch=()`. The pages need a change only
   for what the files' names don't say, such as a new macOS minimum or a
   new kind of package. For the Mac App Store, run the publishing
   repository's upload within a day, while GitHub keeps the signed
   package, as [The App Store edition](#the-app-store-edition) says.
6. Stores: everything that goes to one, test builds included, goes through
   the shared process, as [Stores](#stores) says.

## Stores

The private repository `scrambletools/publishing` sends every build that
goes to the App Store, TestFlight, Google Play, the Microsoft Store or
winget, test builds included, and its README has the steps. Homebrew's tap
and Omarchy follow the shared process too. Nothing in this repository
uploads to any of them, and nobody does by hand, except that Google Play's
first public release and the Microsoft Store's first submission can only be
sent by hand, each with the owner's approval.

Builds for internal testers that pass its check need no approval of their
own. Sending a version to a store's review, or to winget, takes the owner's
code there, and a version that passes review still needs the owner's yes to
go live. Google Play's first version goes live as soon as it passes, so
there that yes comes before the review.

This repository builds, tests and signs the packages, which the tag's run
keeps as artifacts for that repository to take:

| Artifact | For | Kept |
|---|---|---|
| `app-store-package` | Mac App Store, TestFlight | 1 day |
| `app-store-package-ios` | App Store, TestFlight | 1 day |
| `google-play-package` | Google Play | 30 days for a tag, else 1 |
| `microsoft-store-package` | Microsoft Store | 7 days |

winget takes the MSIs of the published release, so they must never be
replaced or removed: a fix takes a new version.

## Omarchy

Omarchy's Install > Package menu installs apps from the Omarchy Package
Repository, whose recipes are in
[omacom/omarchy-pkgs](https://github.com/omacom/omarchy-pkgs); new ones and
updates go in as pull requests, which its maintainers accept or not. plaa
goes in alone: `packaging/omarchy/recipe.sed` makes avb-endpointd, and gptpd
with it, optional there, and plaa turns AVB off while they are missing.

`.github/workflows/omarchy.yml` runs only by hand for now, and no pull
request is to be opened until the shared release steps are ready.
`packaging/omarchy/prepare.sh` takes the release's `PKGBUILD` and makes a
branch on Omarchy's master, unless Omarchy has that version already. The
workflow builds it with Omarchy's own tools for x86_64 and ARM64, and tests
the x86_64 package without avb-endpointd and then with it. Prepare a
release with `gh workflow run omarchy.yml -f tag=vX.Y.Z`: the branch is a
patch in the run's artifact `omarchy`, and nothing is sent anywhere.

Only the first request is ours to send, and it needs the owner's approval.
Once Omarchy carries plaa, its bot follows our GitHub releases, as
`packaging/omarchy/plaa.json`, kept beside the recipe, tells it, and
rebuilds plaa when FFmpeg moves (`rebuild_on`). A merged package is in
Omarchy's `edge` channel within minutes, and reaches everyone with the next
Omarchy release.

## winget and the Microsoft Store

**winget**: the [shared process](#stores) writes the manifests of
`ScrambleTools.plaa` for the published release's MSIs and submits them. The
description, file types and other details are carried over from the version
winget has. plaa's first version is winget-pkgs' pull request 485660, which
the shared process moves to 1.0 once that is public.

**The Microsoft Store**: the Store charges only for an MSIX package, so the
$4.99 edition is one. `packaging/windows/store/build.ps1`
packs the programs and DLLs of the two portable zips into
`plaa-X.Y.Z-store.msixbundle`, for x64 and ARM64. release.yml's
`windows-store` job builds it, installs it on both with a throwaway
certificate, opens plaa and a video file, and removes it. The bundle is the
run's artifact `microsoft-store-package` and is no part of the GitHub release. The
Store signs it, so it is uploaded unsigned.

It holds the same plaa.exe as the MSI, which sees at run time that it is
the Store's copy, leaves out Settings' own updates and says
`Microsoft Store` in `plaa --version`. The Store needs four numbers,
the last of them 0, so 1.0.0 is 1.0.0.0 there. It refuses versions that
start with 0, so upload none from before 1.0.

In Partner Center, it is a product of the type "MSIX or PWA app". Once its name is reserved, set the
repository variables `MSSTORE_IDENTITY_NAME` and
`MSSTORE_IDENTITY_PUBLISHER` to the two values Product identity shows as
`Package/Identity/Name` and `Package/Identity/Publisher`. Until then the
bundle carries a test identity, which the Store refuses. The first version
is sent by hand, with the owner's approval, and later ones by the
[shared process](#stores).

Partner Center has no field for a review contact: the company's contact
details are under Properties, and the name, email address and phone number
for reviewers go in the notes for certification, which are not for
customers. Keep them out of this repository, which is public.

## Installer tests

GitHub's runners have far more installed than the computers plaa goes
to, which can hide what a package leaves out. So the release workflow
tests each package in a clean system, as someone installing it would
meet it, and drafts the release only once every test passes. Each test
installs the last release's package first, when there is an older one,
so the new one upgrades it, and removes plaa at the end. The Linux tests
put avb-endpointd's and gptpd's packages in before plaa's, from their
releases, as no distribution carries them; on Arch both are built from
their releases' PKGBUILDs. Each also plays
`packaging/tests/media/test-clip.webm`, a few seconds of VP9 and Opus,
which every FFmpeg decodes, Fedora's without patented codecs too, and
looks for the yellow, cyan and magenta bars of its test pattern in the
window.

| Package | Where | What |
|---|---|---|
| .deb, .rpm | Fresh containers of Debian 13, Ubuntu 24.04 and 26.04 and Fedora 44, x86_64 and ARM64, and of the Debian, Ubuntu and Fedora releases for RISC-V under QEMU, each with its own package | `packaging/tests/linux/test-package.sh`: installs with the package's dependencies only, then checks its files, that none an older plaa installed for AVB is left, its dependency on avb-endpointd, that only avb-endpointd's `avb-netraw` holds `CAP_NET_RAW`, the AVB check's warning, that every shared library is found, the version line and the FFmpeg it names as a regular user, raw Ethernet as that user through `avb-netraw` (`plaa --interfaces`), and the window opening, drawing and playing the clip under a headless sway, with no sound device; then that removing leaves nothing |
| Arch | A fresh container of Arch, x86_64, and of Arch Linux ARM | `build-arch.sh` builds the PKGBUILD from this tree and `build-arch-first.sh` gptpd's and avb-endpointd's from their releases, then the same test |
| MSI | GitHub's Windows Server 2025 and Windows 11 ARM runners | `packaging/tests/windows/test-msi.ps1`: checks every DLL plaa, FFmpeg and libass import against those Windows itself provides, then installs and checks the files, the entry in Apps, the Start menu shortcut, Open With, Default apps, the version line and the FFmpeg and libass it names, the window and the clip played; then that uninstalling leaves nothing |
| MSI, x64 | A Windows Server 2022 container, which has nothing installed | The same, without the window and the clip |
| .pkg | Fresh macOS 15 and 26 runners on Apple Silicon and a macOS 15 runner on Intel, each with its package | `packaging/tests/macos/test-pkg.sh`: Gatekeeper's verdict on a downloaded copy, that plaa and every library it carries link only macOS's own libraries and each other, look nowhere outside the app, and run on the oldest macOS the app claims, then installs and checks the app, the version line, the BPF launch daemon and access for the user, the window and the clip played, keeping the window's picture and plaa's FFmpeg log when it does not; then that the uninstall script leaves nothing |

To run one by hand:

- Linux, with Docker: `packaging/linux/build.sh debian:13 dist`, then,
  with avb-endpointd's and gptpd's packages of the same kind in `first`,
  `PLAA_TEST_FIRST=first packaging/tests/linux/run.sh debian:13
  dist/plaa_X.Y.Z-1~debian13_amd64.deb [previous.deb]`.
- Windows, on a computer without plaa installed, as it installs and
  removes it: `powershell -ExecutionPolicy Bypass -File
  packaging\tests\windows\test-msi.ps1 -Msi plaa-X.Y.Z-x64.msi`. For a
  fully clean Windows 11, run it in Windows Sandbox.
- macOS, on a Mac without plaa installed, with sudo:
  `packaging/tests/macos/test-pkg.sh plaa-X.Y.Z-arm64.pkg`, or
  `plaa-X.Y.Z-x86_64.pkg` on an Intel Mac.

When a new DLL fails the Windows check, link it in or install it beside
plaa; add it to the script's list only when every Windows plaa supports
provides it.

## Windows code signing

Unsigned, the MSI and the programs get SmartScreen's warning on
Windows, so the workflow signs plaa.exe, the DLLs and the MSI with
Microsoft's Azure Artifact Signing, through the repository variables
`AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`,
`AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT` and
`AZURE_CERTIFICATE_PROFILE`; where `AZURE_SIGNING_ACCOUNT` is empty, it
builds them unsigned. It signs in with GitHub's OpenID Connect token as
the environment `release`, as triib's does
(`docs/RELEASING.md` there): the signing account, identity validation
and certificate profile are shared, and plaa has an app registration of
its own, whose ID is `AZURE_CLIENT_ID`, with plaa.run as its publisher
domain, verified by `site/.well-known/microsoft-identity-association.json`.
Its federated credential has the issuer
`https://token.actions.githubusercontent.com`, the audience
`api://AzureADTokenExchange` and the subject
`repo:scrambletools@339924107/plaa@1424990663:environment:release`.
GitHub puts the organization's and repository's IDs in the subject, so
the portal's GitHub Actions scenario, which leaves them out, does not
match; the azure/login step prints the subject a run presents. The app
holds the Artifact Signing Certificate Profile Signer role on the
certificate profile.

## The App Store edition

`packaging/macos/bundle.sh --app-store FFMPEG` builds plaa for the Mac
App Store. It differs from plaa.run's:

- It runs in Apple's sandbox, as `packaging/macos/app-store.entitlements`
  opens it: the network, the microphone, the camera, the music, movies
  and pictures folders, and files and folders the person chooses. A
  folder chosen in Settings is kept by a security-scoped bookmark
  (`sandbox_macos.rs`). Opening a file gives plaa that file alone, so
  subtitles beside it are found only in those folders.
- It has no AVB, whose raw Ethernet takes the BPF devices, root's alone;
  no web pages through yt-dlp, a program of its own; no check for new
  versions, which the App Store brings; and no Make Default, which the
  sandbox does not allow. `plaa_store::paths::APP_STORE`, set by building
  with `PLAA_APP_STORE`, leaves them out.
- Its FFmpeg, built by `packaging/macos/ffmpeg.sh`, is under the LGPL,
  without x264, x265 and FFmpeg's GPL filters, such as eq and hqdn3d.
  VideoToolbox encodes H.264 and HEVC. `bundle.sh` stops if any library
  the app carries is under the GPL.

The App Store takes one app for every Mac, so the release workflow
builds it on Apple Silicon and on Intel, where Homebrew builds the
libraries from source as for the download, and
`packaging/macos/universal.sh` joins the two, which must carry the same
libraries. It is signed ad hoc, and
`packaging/tests/macos/test-app-store.sh` installs it and plays and
exports in the sandbox, on both processors, though GitHub's Intel Macs
have no hardware encoder to test H.264 and HEVC exports with. Run the
workflow by hand with only app-store to try it. Once a tag's edition has passed its tests,
`packaging/macos/app-store-sign.sh` signs it with Scramble Tools' shared
Apple certificates and the run keeps it as the artifact
`app-store-package`. The sources of the edition's libraries go with the
release for plaa.run, which waits for the app-store job but not for the
signing, so publish that release before the App Store edition. The
private publishing repository uploads that package to App Store Connect,
which sends nothing to review. GitHub keeps the artifact for one day, so
the upload has to follow within it; after that, rerun app-store-sign in
the tag's run to sign it again. No App Store Connect key that can upload
belongs in this repository. A build an earlier run made is signed by
hand: run the workflow with app-store-sign and that run's number. For the
publishing repository, start both runs from the version's tag; from main
they only try it, and the app is signed with `TFInternalTestingOnly`, which
limits it to TestFlight's internal testers. Signing such a trial waits for
the run's app-store job, not for macOS 15's tests, so it can be started early. Signing
sets the build's number to its own run's count and attempt, such as 97.2,
as the App Store takes each number once.

Signing takes three secrets of this repository, each file in Base64:

- `APP_STORE_P12`, one password-protected .p12 file with the Apple
  Distribution and Mac Installer Distribution certificates and their
  private keys
- `APP_STORE_P12_PASSWORD`, its password
- `APP_STORE_PROFILE`, plaa's own Mac App Store provisioning profile, for
  `run.plaa`

While any is missing, a tag's run warns that the edition is not signed,
and the rest of the release goes on. The certificates and the profile
last a year.

An upload reaches nobody by itself, and preparing a version in App Store
Connect can be automated. Two steps each need Scramble Tools' owner to
approve them first, for every version, through the [shared process](#stores):
submitting the version for Apple's review, with the owner's code, and releasing it once Apple
has approved it. Choose "Manually release this version" before
submitting, so that an approved version waits for the second.

Run by hand with only app-store-screenshots and the number of a run that
built the edition, the workflow has `packaging/app-store/screenshots.sh`
take the store's screenshots, 2880x1800, on a Mac, and keeps them as an
artifact. With ios-screenshots and the number of a run of the iOS workflow,
`packaging/app-store/ios-screenshots.sh` does the same for iPhone and iPad.

## Google Play

`packaging/android/build.sh aab FFMPEG ABI...` builds plaa for Google Play,
for Android 11 and later. It differs from plaa.run's downloads:

- It shows one thing at a time, laid out for touch on phones. What plays
  goes on behind other apps, with its controls in the notifications.
- Files come through Android's own picker, and recordings and exports go
  in a folder called plaa in the phone's Music, Movies or Pictures.
- As on the Mac App Store it has no AVB, no web pages through yt-dlp and
  no check for new versions.
- Its FFmpeg, built by `packaging/android/ffmpeg.sh`, is under the LGPL.
  The phone's own encoders make H.264, HEVC and AV1, through MediaCodec.
- The assistant's API keys are encrypted by Android's Keystore
  (`Keys.java`).

Pushing to `mobile` builds the app for phones, and tries it in Google's
emulator with `packaging/tests/android.sh`, which plays, trims, exports,
casts to a TV it makes up (`packaging/tests/renderer.py`) and records.
`packaging/mobile/libraries.sh` builds what FFmpeg needs there and on iOS.

The release workflow builds the bundle for each tag and signs it with
plaa's upload key; run it by hand with only google-play to have the bundle
alone. It is the run's artifact `google-play-package`,
kept for 30 days for a tag, as the release takes the same bundle again after
internal testing, and otherwise for one.

The bundle's version code is 1,000,000 for the major version, 10,000 for the
minor and 100 for the patch, plus the number of the release workflow's run.
A tag's bundle is therefore higher than every one built before it; send no
newer test build until the release is out. Google takes each code once, so a
bundle that went to internal testing is moved on from there, not uploaded
again.

The [shared process](#stores) uploads that bundle, first for internal
testing. Sending changes to Google for review needs the owner's approval, on
test tracks as well. Its run keeps the APK that Google signed with the key
phones know plaa by, `android-apk`, for seven days. Put it in the draft
release, and its checksum with the others, before the draft is marked ready:

```
mv path/to/the.apk plaa-X.Y.Z-android.apk
gh release upload vX.Y.Z plaa-X.Y.Z-android.apk
gh release download vX.Y.Z -p SHA256SUMS
sha256sum plaa-X.Y.Z-android.apk >>SHA256SUMS
gh release upload vX.Y.Z SHA256SUMS --clobber
```

plaa.run's download table then offers it.

As both have one key, a copy from plaa.run and one from Google Play can
each update the other. The one from plaa.run does not look for new versions
itself.

To set it up:

1. Make plaa's upload key, a keystore no other app uses, as Google Play
   refuses a key that another app of the account has. Set the secrets
   `ANDROID_KEYSTORE`, the keystore in base64,
   `ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS` in the environment
   `release`.
2. In the [Play Console](https://play.google.com/console), under Scramble
   Tools LLC, make the app plaa, with Google making its app signing key.
   Decide on its price first: an app once offered for free can never cost
   something under the same package name.
   Fill in the store's page and the forms from `packaging/android/listing`,
   and leave Send for review under Publishing overview to the owner.
3. Google allows Managed publishing only once an app has been published, so
   plaa's first version goes on sale by itself as soon as its review passes:
   the owner's approval to send it for review is also the approval to publish
   it. Turn Managed publishing on under Publishing overview once plaa is
   available, so that later versions wait for a person after their review.
   Even then price changes, unpublishing and raising a staged rollout to 100%
   take effect at once, so ask the owner before any of them.
4. The sign-in to Google is the publishing repository's, whose README says
   how it is made.

## The iOS app

`.github/workflows/ios.yml` builds plaa for iPhone and iPad at each push to
`ios`, and `packaging/tests/ios.sh` opens it in Apple's simulators, plays,
trims, exports and records there by touch. The release workflow runs the
same for each tag. Once a tag's app has passed,
`packaging/ios/app-store-sign.sh` signs it and the run keeps it as the
artifact `app-store-package-ios`, one .ipa. The private publishing
repository uploads that to App Store Connect, for TestFlight, which sends
nothing to review. GitHub keeps the artifact for one day, as the Mac's;
rerun ios-sign in the tag's run to make it again. No App Store Connect key
that can upload belongs in this repository.

To sign by hand, run the release workflow with only ios, then with ios-sign
and that run's number. For the publishing repository, start both runs from
the version's tag; from main they only try it, and the app is signed with
`TFInternalTestingOnly`, which limits it to TestFlight's internal testers.
The build's number is set as the Mac's is.

Signing takes `APP_STORE_P12` and `APP_STORE_P12_PASSWORD`, as the Mac's
does, and `APP_STORE_PROFILE_IOS`, the iOS App Store provisioning profile
for `run.plaa`, in Base64. While any is missing, a tag's run warns that
the app is not signed, and the rest of the release goes on.

`packaging/ios/bundle.sh` takes the build's number from `PLAA_BUILD`, the
version unless given. With `PLAA_PRODUCTION=1` it makes plaa itself, as CI
does, and without it the development build, with a name and settings of
its own. Its FFmpeg, built by `packaging/ios/ffmpeg.sh`, is under the LGPL,
version 2.1 or later: H.264 and HEVC are encoded by VideoToolbox, and
dav1d decodes the AV1 a device does not. The libraries are linked into
plaa, whose source and build are public, so anyone can link it with
another FFmpeg, as the license asks.

## macOS signing

As for triib: releases carry Scramble Tools' Developer ID signatures and
are notarized, so Gatekeeper opens a downloaded copy without asking, and
macOS keeps the microphone, camera and screen recording permissions
across updates. `bundle.sh` signs every library the app carries, then the
app, with the hardened runtime and the microphone and camera entitlements
(`packaging/macos/plaa.entitlements`); under the hardened runtime the app
loads only libraries signed by its own team, so a build signed ad hoc,
which names no team, also takes
`com.apple.security.cs.disable-library-validation`. It signs with the
identity in `PLAA_SIGN_IDENTITY` where it is set, else ad hoc, from the
keychain in `PLAA_SIGN_KEYCHAIN`, unlocked with
`PLAA_SIGN_KEYCHAIN_PASSWORD`, and the package with
`PLAA_INSTALLER_IDENTITY`; given `PLAA_NOTARY_KEY`, `PLAA_NOTARY_KEY_ID`
and `PLAA_NOTARY_ISSUER` it has the package notarized and staples the
ticket.

The release workflow's macOS job runs in the environment `release` and
reads the same variables and secrets as triib's: `MACOS_APP_IDENTITY`,
`MACOS_INSTALLER_IDENTITY`, `APPLE_API_KEY_ID` and `APPLE_API_ISSUER`;
`MACOS_APP_P12`, `MACOS_INSTALLER_P12`, `MACOS_P12_PASSWORD` and
`APPLE_API_KEY`. Until `MACOS_APP_IDENTITY` is set the job signs ad hoc;
once it is, it checks that the app and every library are signed by it,
the package by `MACOS_INSTALLER_IDENTITY`, that the package is notarized
with its ticket stapled, and that Gatekeeper accepts both.

//! plaa's updates from its GitHub releases, through scramble-ui's updater.

use scramble_ui::update::{App, Kind, MacFormat};

/// The public half of plaa's update key, which signs each release's manifest.
const KEY: &str = "6d5927af364dfda3e35a9001ce5a2b49ceef929508a0ad2cbd6c72d7c5ea42e1";

/// The installs plaa updates itself; Homebrew and unpackaged copies get a notice.
const INSTALLS: &[Kind] = &[
    Kind::WindowsMsi,
    Kind::WindowsZip,
    Kind::MacPackage,
    Kind::Deb,
    Kind::Rpm,
    Kind::Pacman,
];

/// plaa's Arch package builds from its release's PKGBUILD, as the AUR has none.
const ARCH: &str = "mkdir -p plaa-update && cd plaa-update && curl -fLO 'https://github.com/scrambletools/plaa/releases/latest/download/{PKGBUILD,plaa.install}' && makepkg -si";

pub const APP: App = App {
    name: "plaa",
    repo: "scrambletools/plaa",
    version: env!("CARGO_PKG_VERSION"),
    production: plaa_store::paths::PRODUCTION,
    key: KEY,
    mac: MacFormat::Package,
    installs: INSTALLS,
    arch: Some(ARCH),
};

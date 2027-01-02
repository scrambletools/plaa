//! The Settings dialog: a fixed header with the title, close button and
//! tabs, and below it the chosen tab's settings, which scroll.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::widget::{container, mouse_area, opaque, qr_code, space, toggler};
use iced::window;
use iced::{Center, Color, Element, Fill, Length, Task, Theme};
use plaa_store::paths::APP_STORE;
use plaa_store::settings::{Appearance, Settings, StreamQuality};
use scramble_ui::button::Kind;
use scramble_ui::component::{self, Backdrop};
use scramble_ui::dropdown;
use scramble_ui::{Icon, Scheme, Type, button, column, row, style};

use crate::app::{Message, Plaa};
use crate::default_app;

const PRIVACY: &str = "https://plaa.run/privacy.html";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Appearance,
    Playback,
    Storage,
    Network,
    /// The microphone and camera plaa uses, and its languages.
    General,
    Agents,
    Assistant,
}

/// The folders Settings chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    SoundRecordings,
    VideoRecordings,
    Screenshots,
}

#[cfg(target_os = "macos")]
impl Folder {
    /// The setting's name, as in the settings file.
    fn key(self) -> &'static str {
        match self {
            Self::SoundRecordings => "sound-recordings",
            Self::VideoRecordings => "video-recordings",
            Self::Screenshots => "screenshots",
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    Close(window::Id),
    /// The Updates row's buttons and the work they started.
    Update(scramble_ui::update::Event),
    Tab(SettingsTab),
    Appearance(Appearance),
    SystemAccent(bool),
    Accent(String),
    Overlay(bool),
    OverlayDelay(f32),
    OverlayTransparency(f32),
    CornerRadius(f32),
    Animations(bool),
    Hardware(bool),
    /// An output device by id, or the system's default.
    AudioDevice(Option<String>),
    Resume(bool),
    FolderPlaylists(bool),
    StreamQuality(StreamQuality),
    WebPages(bool),
    Language(String),
    /// The audio (0) or subtitle (1) languages, as typed.
    Languages(usize, String),
    ChooseFolder(Folder),
    FolderChosen(Folder, Result<Option<PathBuf>, String>),
    /// The page phones send files from: on or off, a new address for it,
    /// and one of its addresses copied.
    PhoneSending(bool),
    PhoneNewAddress,
    CopyPhoneAddress(String),
    /// A slider was let go: save what it set.
    SliderReleased,
    /// The interface plaa goes on the AVB network on, or none.
    AvbInterface(Option<String>),
    AvbTalker(bool),
    AvbVideoInput(bool),
    AvbWake(bool),
    /// Network settings look again at how sharing stands.
    #[cfg(target_os = "linux")]
    SharingLook,
    /// Shares the camera with everyone on the network, or stops.
    #[cfg(target_os = "linux")]
    ShareCamera(bool),
    /// The camera sharing and calls send, by its by-id path.
    #[cfg(target_os = "linux")]
    SharingCamera(String),
    /// Shares a microphone with everyone on the network, or stops.
    #[cfg(target_os = "linux")]
    ShareMic(bool),
    /// The microphone sharing sends, by the name the daemon takes.
    #[cfg(target_os = "linux")]
    SharingMicrophone(String),
    /// The sound input recordings come from, by id; the system's default
    /// when none.
    Microphone(Option<String>),
    /// The camera recordings take pictures from, by id.
    Camera(String),
    CameraFull(bool),
    /// The sound inputs and cameras there are, as listed off the window's
    /// thread.
    CaptureDevices(
        Vec<scramble_media::record::InputDevice>,
        Vec<scramble_media::capture::Camera>,
    ),
    /// The entity's name as typed, and Enter.
    OutsideControl(bool),
    /// The allowed agents are asked about again.
    ForgetAgents,
    AskBefore(crate::app::tools::Kind, bool),
    /// What the Assistant tab asks of the models.
    Model(crate::app::assistant::ModelMessage),
    /// Make Default, and what it did.
    MakeDefaultApp,
    DefaultAppDone(Result<default_app::Outcome, default_app::Failure>),
    /// How many file types plaa opens, read again.
    DefaultAppStatus(Option<default_app::Status>),
    /// The system's sound output devices, listed again.
    AudioDevices(Vec<scramble_media::OutputDevice>),
}

/// The colors offered when the system's accent is not used.
const ACCENT_SWATCHES: [Color; 11] = [
    scramble_ui::scheme::DEFAULT_SEED,
    Color::from_rgb8(0x00, 0x89, 0x7b),
    Color::from_rgb8(0x43, 0xa0, 0x47),
    Color::from_rgb8(0xf9, 0xa8, 0x25),
    Color::from_rgb8(0xf5, 0x7c, 0x00),
    Color::from_rgb8(0xe5, 0x39, 0x35),
    Color::from_rgb8(0xd8, 0x1b, 0x60),
    Color::from_rgb8(0x8e, 0x24, 0xaa),
    Color::from_rgb8(0x39, 0x49, 0xab),
    Color::from_rgb8(0x6d, 0x4c, 0x41),
    Color::from_rgb8(0x75, 0x75, 0x75),
];

/// plaa's own color, a violet like its icon.
pub const PLAA_SEED: Color = Color::from_rgb8(0x70, 0x48, 0xe8);

/// The color picked in Settings, else plaa's own.
pub fn chosen_accent(settings: &Settings) -> Color {
    settings
        .accent_color
        .as_deref()
        .and_then(scramble_ui::appearance::hex_to_color)
        .unwrap_or(PLAA_SEED)
}

/// How tall the dialog is at most, so it keeps one height across tabs.
const DIALOG_HEIGHT: f32 = 640.0;
/// How wide it is at most.
const DIALOG_WIDTH: f32 = 720.0;

fn note<'a>(text: String) -> Element<'a, SettingsMessage> {
    scramble_ui::aligned(
        scramble_ui::styled(text, Type::BodyMedium).style(style::on_surface_variant),
    )
}

/// A setting with a title, a note under it and a switch.
fn switch_row<'a>(
    title: String,
    explanation: String,
    on: bool,
    toggled: fn(bool) -> SettingsMessage,
) -> Element<'a, SettingsMessage> {
    row![
        column![
            scramble_ui::styled(title, Type::BodyLarge),
            note(explanation)
        ]
        .spacing(2)
        .width(Fill),
        toggler(on).on_toggle(toggled).size(28).style(style::switch),
    ]
    .spacing(16)
    .align_y(Center)
    .into()
}

/// A menu of the cameras or microphones the daemon can share, showing
/// `chosen` by its id, or `missing` where it isn't plugged in.
#[cfg(target_os = "linux")]
fn device_pick<'a>(
    devices: &[crate::sharing::Device],
    chosen: Option<&str>,
    missing: String,
    picked: fn(String) -> SettingsMessage,
) -> Element<'a, SettingsMessage> {
    let names: Vec<String> = devices.iter().map(|device| device.name.clone()).collect();
    let selected = chosen.map(|id| {
        devices
            .iter()
            .find(|device| device.id == id)
            .map_or(missing, |device| device.name.clone())
    });
    let devices = devices.to_vec();
    dropdown::pick(names, selected, move |name| {
        picked(
            devices
                .iter()
                .find(|device| device.name == name)
                .map(|device| device.id.clone())
                .unwrap_or_default(),
        )
    })
    .width(Fill)
    .into()
}

/// A setting with a title, a note, its value and a slider.
#[allow(clippy::too_many_arguments)]
fn slider_row<'a>(
    title: String,
    explanation: String,
    value_label: String,
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    step: f32,
    changed: fn(f32) -> SettingsMessage,
) -> Element<'a, SettingsMessage> {
    row![
        column![
            scramble_ui::styled(title, Type::BodyLarge),
            note(explanation)
        ]
        .spacing(2)
        .width(Fill),
        scramble_ui::styled(value_label, Type::LabelLarge).style(style::on_surface_variant),
        iced::widget::slider(range, value, changed)
            .step(step)
            .on_release(SettingsMessage::SliderReleased)
            .width(160)
            .height(style::SLIDER_HEIGHT)
            .style(|theme: &Theme, status| {
                style::slider(Backdrop::ContainerHigh.color(&Scheme::of(theme)))(theme, status)
            }),
    ]
    .spacing(16)
    .align_y(Center)
    .into()
}

/// A round button that picks `color` for the scheme, ringed when chosen.
fn accent_swatch<'a>(color: Color, selected: bool) -> Element<'a, SettingsMessage> {
    let dot = container(space().width(24).height(24)).style(move |theme: &Theme| {
        let scheme = Scheme::of(theme);
        container::Style {
            background: Some(color.into()),
            border: iced::Border {
                color: if selected {
                    scheme.on_surface
                } else {
                    scheme.outline_variant
                },
                width: if selected { 3.0 } else { 1.0 },
                radius: scramble_ui::shape::FULL.into(),
            },
            ..container::Style::default()
        }
    });
    let hex = scramble_ui::appearance::color_to_hex(color);
    component::tip(
        button::custom(Kind::Standard, dot)
            .size(button::Size::ExtraSmall)
            .width(36)
            .on_press(SettingsMessage::Accent(hex.clone())),
        hex,
    )
}

/// Reads again how many file types plaa opens.
pub(crate) fn refresh_default_app_status() -> Task<Message> {
    Task::perform(default_app::status(), |status| {
        Message::Settings(SettingsMessage::DefaultAppStatus(status))
    })
}

/// Lists the sound output devices again, on a thread of its own: asking
/// the system can wait on its sound server, which may never answer, as
/// macOS's coreaudiod sometimes does not. While one list is still being
/// made, another is not started; that one arrives when it is done.
pub(crate) fn refresh_audio_devices() -> Task<Message> {
    static LISTING: AtomicBool = AtomicBool::new(false);
    /// Held by the thread making the list; a new one may start once it
    /// is dropped, even when that thread panicked or never started.
    struct Listing;
    impl Drop for Listing {
        fn drop(&mut self) {
            LISTING.store(false, Ordering::Release);
        }
    }
    if LISTING.swap(true, Ordering::AcqRel) {
        return Task::none();
    }
    let listing = Listing;
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let started = std::thread::Builder::new()
        .name("plaa-sound-devices".into())
        .spawn(move || {
            let devices = scramble_media::output_devices();
            drop(listing);
            let _ = sender.send(devices);
        });
    if started.is_err() {
        return Task::none();
    }
    // A thread that panicked sends nothing, and the list stays as it was.
    Task::future(async move { receiver.await.ok() })
        .and_then(|devices| Task::done(Message::Settings(SettingsMessage::AudioDevices(devices))))
}

/// Lists the sound inputs and cameras off the window's thread, as some
/// systems take a while to answer, for the General tab to offer.
pub(crate) fn refresh_capture_devices() -> Task<Message> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let started = std::thread::Builder::new()
        .name("plaa-capture-devices".into())
        .spawn(move || {
            let inputs = scramble_media::record::input_devices();
            let cameras = scramble_media::capture::cameras();
            let _ = sender.send((inputs, cameras));
        });
    if started.is_err() {
        return Task::none();
    }
    Task::future(async move { receiver.await.ok() }).and_then(|(inputs, cameras)| {
        Task::done(Message::Settings(SettingsMessage::CaptureDevices(
            inputs, cameras,
        )))
    })
}

/// A dot for how many file types plaa opens: red for none, amber for
/// some, green for all. The same in every theme, as traffic lights are.
fn status_dot<'a>(status: default_app::Status) -> Element<'a, SettingsMessage> {
    let color = if status.set == 0 {
        Color::from_rgb8(0xd9, 0x30, 0x25)
    } else if status.set < status.total {
        Color::from_rgb8(0xf2, 0xa9, 0x00)
    } else {
        Color::from_rgb8(0x1e, 0x8e, 0x3e)
    };
    container(space().width(12).height(12))
        .style(move |_: &Theme| container::Style {
            background: Some(color.into()),
            border: iced::border::rounded(6),
            ..container::Style::default()
        })
        .into()
}

/// A folder setting: where it is, and a button to choose another.
fn folder_row<'a>(
    title: String,
    path: &std::path::Path,
    folder: Folder,
) -> Element<'a, SettingsMessage> {
    let choose = (!cfg!(target_os = "android")).then(|| {
        scramble_ui::button(Kind::Outlined, crate::fl!("settings-choose"))
            .on_press(SettingsMessage::ChooseFolder(folder))
    });
    row![
        column![
            scramble_ui::styled(title, Type::BodyLarge),
            note(plaa_store::paths::shown(path).display().to_string()),
        ]
        .spacing(2)
        .width(Fill),
        choose,
    ]
    .spacing(16)
    .align_y(Center)
    .into()
}

impl Plaa {
    pub(crate) fn settings_dialog(&self, id: window::Id) -> Element<'_, SettingsMessage> {
        // Icons, named in their tooltips.
        let tab = |icon: Icon, label: String, which: SettingsTab| component::Tab {
            label: crate::i18n::lasting(label),
            icon: Some(icon),
            selected: self.settings_tab == which,
            on_press: SettingsMessage::Tab(which),
        };
        let mut tabs = vec![
            tab(
                Icon::DarkMode,
                crate::fl!("settings-tab-appearance"),
                SettingsTab::Appearance,
            ),
            tab(
                Icon::PlayArrow,
                crate::fl!("settings-tab-playback"),
                SettingsTab::Playback,
            ),
            tab(
                Icon::FolderOpen,
                crate::fl!("settings-tab-storage"),
                SettingsTab::Storage,
            ),
        ];
        // Windows has no AVB yet, nor the App Store's plaa, so no Network tab.
        if !cfg!(target_os = "windows") && !APP_STORE {
            tabs.push(tab(
                Icon::Lan,
                crate::fl!("settings-tab-network"),
                SettingsTab::Network,
            ));
        }
        tabs.push(tab(
            Icon::Tune,
            crate::fl!("settings-tab-general"),
            SettingsTab::General,
        ));
        if !cfg!(mobile) {
            tabs.push(tab(
                Icon::Hub,
                crate::fl!("settings-tab-agents"),
                SettingsTab::Agents,
            ));
        }
        tabs.push(tab(
            Icon::SmartToy,
            crate::fl!("settings-tab-assistant"),
            SettingsTab::Assistant,
        ));
        let tabs = component::tabs(tabs);
        let header = column![
            row![
                scramble_ui::aligned(scramble_ui::styled(
                    crate::fl!("settings-title"),
                    Type::HeadlineSmall
                )),
                component::tip(
                    scramble_ui::icon_button(Icon::Close).on_press(SettingsMessage::Close(id)),
                    crate::fl!("common-close")
                ),
            ]
            .align_y(Center),
            tabs,
        ]
        .spacing(12);
        let mut content = match self.settings_tab {
            SettingsTab::Appearance => self.appearance_settings(),
            SettingsTab::Playback => self.playback_settings(),
            SettingsTab::Storage => self.storage_settings(),
            SettingsTab::Network => self.network_settings(),
            SettingsTab::General => self.general_settings(),
            SettingsTab::Agents => self.agent_settings(),
            SettingsTab::Assistant => self.assistant_settings(),
        };
        if let Some(error) = &self.settings_error {
            content = content.push(scramble_ui::aligned(
                scramble_ui::styled(error, Type::BodyMedium).style(style::error_text),
            ));
        }
        let version = env!("CARGO_PKG_VERSION");
        let build = if plaa_store::paths::PRODUCTION {
            crate::fl!(
                "settings-version",
                version = version,
                build = env!("PLAA_COMMIT")
            )
        } else {
            let build = concat!(env!("PLAA_COMMIT"), ", ", env!("PLAA_BUILT"), " UTC");
            crate::fl!(
                "settings-version-development",
                version = version,
                build = build
            )
        };
        let footer = container(
            column![
                scramble_ui::styled(
                    format!("{build} · FFmpeg {}", scramble_media::ffmpeg_version()),
                    Type::BodySmall,
                )
                .style(style::on_surface_variant),
                scramble_ui::button(Kind::Text, crate::fl!("settings-privacy")).on_press(
                    SettingsMessage::Model(crate::app::assistant::ModelMessage::OpenLink(PRIVACY))
                ),
            ]
            .align_x(Center),
        )
        .padding(iced::Padding {
            top: 12.0,
            right: 24.0,
            bottom: 16.0,
            left: 24.0,
        })
        .center_x(Fill);
        let window_size = self
            .windows
            .get(&id)
            .map_or(iced::Size::new(DIALOG_WIDTH, DIALOG_HEIGHT), |window| {
                window.size
            });
        let height = (window_size.height - 48.0).clamp(240.0, DIALOG_HEIGHT);
        let width = (window_size.width - 48.0).clamp(320.0, DIALOG_WIDTH);
        let card = container(column![
            container(header).padding(iced::Padding {
                top: 24.0,
                right: 24.0,
                bottom: 0.0,
                left: 24.0,
            }),
            container(component::scroll(container(content).padding(
                iced::Padding {
                    top: 16.0,
                    right: 24.0,
                    bottom: 8.0,
                    left: 24.0,
                }
            )))
            .height(Fill),
            footer,
        ])
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .style(style::dialog);
        // A click on the dimmed window around the dialog closes it.
        mouse_area(
            container(opaque(card))
                .padding(24)
                .center(Fill)
                .style(style::scrim),
        )
        .on_press(SettingsMessage::Close(id))
        .into()
    }

    /// Light or dark, colors, and how the controls float and move.
    fn appearance_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let appearance = self.settings.appearance;
        let choice = |glyph: Icon, label: String, value: Appearance| {
            scramble_ui::with_icon(Kind::Tonal, glyph, label)
                .selected(appearance == value)
                .on_press(SettingsMessage::Appearance(value))
        };
        let accent_note = match (
            self.settings.system_accent,
            &self.omarchy,
            self.system_accent,
        ) {
            (false, _, _) => crate::fl!("settings-accent-chosen-note"),
            (true, Some(palette), _) => {
                crate::fl!("settings-omarchy-note", theme = palette.name.as_str())
            }
            (true, None, Some(_)) => crate::fl!("settings-system-accent-note"),
            (true, None, None) => crate::fl!("settings-system-accent-none"),
        };
        let picking = !self.settings.system_accent
            || (self.omarchy.is_none() && self.system_accent.is_none());
        let chosen = scramble_ui::appearance::color_to_hex(chosen_accent(&self.settings));
        let swatches = picking.then(|| {
            let swatches = ACCENT_SWATCHES.iter().map(|&swatch| {
                accent_swatch(
                    swatch,
                    scramble_ui::appearance::color_to_hex(swatch) == chosen,
                )
            });
            scramble_ui::dir::wrapping(swatches, 4.0)
        });
        // iOS has no accent color of its own to follow.
        let system_accent = cfg!(not(target_os = "ios")).then(|| {
            switch_row(
                crate::fl!("settings-system-accent"),
                accent_note,
                self.settings.system_accent,
                SettingsMessage::SystemAccent,
            )
        });
        let animations_note = if self.system_animations {
            crate::fl!("settings-animations-note")
        } else {
            crate::fl!("settings-animations-reduced")
        };
        column![
            component::connected(vec![
                choice(
                    Icon::Settings,
                    crate::fl!("settings-appearance-system"),
                    Appearance::System
                ),
                choice(
                    Icon::LightMode,
                    crate::fl!("settings-appearance-light"),
                    Appearance::Light
                ),
                choice(
                    Icon::DarkMode,
                    crate::fl!("settings-appearance-dark"),
                    Appearance::Dark
                ),
            ]),
            component::section(crate::fl!("settings-colors")),
            system_accent.map_or_else(|| Element::from(space()), Element::from),
            swatches.map_or_else(|| Element::from(space()), Element::from),
            component::section(crate::fl!("settings-controls")),
            switch_row(
                crate::fl!("settings-overlay"),
                crate::fl!("settings-overlay-note"),
                self.settings.overlay,
                SettingsMessage::Overlay,
            ),
            slider_row(
                crate::fl!("settings-overlay-delay"),
                crate::fl!("settings-overlay-delay-note"),
                crate::fl!(
                    "settings-seconds",
                    seconds = format!("{:.1}", self.settings.overlay_delay().as_secs_f32())
                ),
                1.0..=10.0,
                self.settings.overlay_delay().as_secs_f32(),
                0.5,
                SettingsMessage::OverlayDelay,
            ),
            slider_row(
                crate::fl!("settings-transparency"),
                crate::fl!("settings-transparency-note"),
                crate::fl!(
                    "settings-percent",
                    percent = format!("{:.0}", self.settings.overlay_transparency)
                ),
                0.0..=90.0,
                self.settings.overlay_transparency,
                5.0,
                SettingsMessage::OverlayTransparency,
            ),
            slider_row(
                crate::fl!("settings-corner-radius"),
                crate::fl!("settings-corner-radius-note"),
                crate::fl!(
                    "settings-pixels",
                    pixels = format!("{:.0}", self.settings.corner_radius)
                ),
                0.0..=32.0,
                self.settings.corner_radius,
                1.0,
                SettingsMessage::CornerRadius,
            ),
            switch_row(
                crate::fl!("settings-animations"),
                animations_note,
                self.settings.animations,
                SettingsMessage::Animations,
            ),
        ]
        .spacing(12)
    }

    /// Decoding, resuming, folders played as lists, and streams.
    fn playback_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let mut content = column![
            switch_row(
                crate::fl!("settings-hardware"),
                crate::fl!("settings-hardware-note"),
                self.settings.hardware_decoding,
                SettingsMessage::Hardware,
            ),
            self.audio_device_row(),
            switch_row(
                crate::fl!("settings-resume"),
                crate::fl!("settings-resume-note"),
                self.settings.resume,
                SettingsMessage::Resume,
            ),
            switch_row(
                crate::fl!("settings-folder-playlists"),
                crate::fl!("settings-folder-playlists-note"),
                self.settings.folder_playlists,
                SettingsMessage::FolderPlaylists,
            ),
            component::section(crate::fl!("settings-streams")),
            self.stream_quality_row(),
        ]
        .spacing(12);
        // The App Store's plaa runs no other program, and macOS lets no
        // app in its sandbox change the default apps.
        if !APP_STORE {
            content = content
                .push(switch_row(
                    crate::fl!("settings-web-pages"),
                    if self.yt_dlp_found {
                        crate::fl!("settings-web-pages-found")
                    } else {
                        crate::fl!("settings-web-pages-missing")
                    },
                    self.settings.web_pages,
                    SettingsMessage::WebPages,
                ))
                .push(component::section(crate::fl!("settings-default-app")))
                .push(self.default_app_view());
        }
        content
    }

    /// The button that makes plaa the system's default app, and how the
    /// last try went. Windows lets only the user choose, in its Settings.
    fn default_app_view(&self) -> Element<'_, SettingsMessage> {
        let (explanation, button) = if cfg!(windows) {
            (
                crate::fl!("settings-default-app-note-windows"),
                crate::fl!("settings-default-app-button-windows"),
            )
        } else if cfg!(target_os = "macos") {
            (
                crate::fl!("settings-default-app-note-macos"),
                crate::fl!("settings-default-app-button"),
            )
        } else {
            (
                crate::fl!("settings-default-app-note"),
                crate::fl!("settings-default-app-button"),
            )
        };
        let summary = self.default_app_status.map(|status| {
            crate::fl!(
                "settings-default-app-status",
                set = status.set,
                total = status.total
            )
        });
        let mut action = row![].spacing(12).align_y(Center);
        if let (Some(status), Some(summary)) = (self.default_app_status, &summary) {
            action = action.push(component::tip(status_dot(status), summary.clone()));
        }
        action = action.push(
            scramble_ui::button(Kind::Tonal, button).on_press(SettingsMessage::MakeDefaultApp),
        );
        let mut rows = column![
            row![
                column![
                    scramble_ui::styled(crate::fl!("settings-default-app-label"), Type::BodyLarge),
                    note(explanation),
                ]
                .spacing(2)
                .width(Fill),
                action,
            ]
            .spacing(16)
            .align_y(Center)
        ]
        .spacing(8);
        let problem = match &self.default_app {
            Some(Err(default_app::Failure::NoDesktopEntry)) => {
                Some(crate::fl!("settings-default-app-no-entry"))
            }
            Some(Err(default_app::Failure::NoBundle)) => {
                Some(crate::fl!("settings-default-app-no-bundle"))
            }
            Some(Err(default_app::Failure::Other(error))) => Some(crate::fl!(
                "settings-default-app-failed",
                error = error.as_str()
            )),
            _ => None,
        };
        if let Some(problem) = problem {
            rows = rows.push(scramble_ui::aligned(
                scramble_ui::styled(problem, Type::BodySmall).style(style::error_text),
            ));
        } else if let Some(summary) = summary {
            rows = rows.push(scramble_ui::aligned(
                scramble_ui::styled(summary, Type::BodySmall).style(style::on_surface_variant),
            ));
        }
        rows.into()
    }

    /// Where new recordings and screenshots go.
    fn storage_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        column![
            component::section(crate::fl!("settings-folders")),
            folder_row(
                crate::fl!("settings-sound-recordings"),
                &self.settings.sound_recordings,
                Folder::SoundRecordings
            ),
            folder_row(
                crate::fl!("settings-video-recordings"),
                &self.settings.video_recordings,
                Folder::VideoRecordings
            ),
            folder_row(
                crate::fl!("settings-screenshots"),
                &self.settings.screenshots,
                Folder::Screenshots
            ),
            self.phone_settings(),
        ]
        .spacing(12)
    }

    /// The page phones send files from: its switch, and while it runs,
    /// where a phone opens it and what came last.
    fn phone_settings(&self) -> Element<'_, SettingsMessage> {
        let mut content = column![
            component::section(crate::fl!("settings-phone")),
            switch_row(
                crate::fl!("settings-phone-sending"),
                crate::fl!("settings-phone-sending-note"),
                self.settings.phone_sending,
                SettingsMessage::PhoneSending,
            ),
        ]
        .spacing(12);
        if !self.settings.phone_sending {
            return content.into();
        }
        if let Some(reason) = &self.phone_error {
            return content
                .push(note(crate::fl!(
                    "settings-phone-not-started",
                    port = self.settings.phone_port,
                    reason = reason.clone()
                )))
                .into();
        }
        content = content.push(note(crate::fl!("settings-phone-open")));
        for address in self.phone_addresses() {
            content = content.push(
                row![
                    container(
                        scramble_ui::styled(address.clone(), Type::BodyMedium)
                            .wrapping(iced::widget::text::Wrapping::Glyph)
                    )
                    .width(Fill),
                    scramble_ui::button(Kind::Text, crate::fl!("settings-phone-copy"))
                        .on_press(SettingsMessage::CopyPhoneAddress(address)),
                ]
                .spacing(16)
                .align_y(Center),
            );
        }
        if let Some(code) = &self.phone_code {
            let picture = qr_code(code).total_size(176).style(|_| qr_code::Style {
                cell: Color::BLACK,
                background: Color::WHITE,
            });
            content = content.push(
                row![
                    container(picture)
                        .padding(8)
                        .style(|_| container::background(Color::WHITE)),
                    container(note(crate::fl!("settings-phone-certificate"))).width(Fill),
                ]
                .spacing(16)
                .align_y(Center),
            );
        }
        if self.phone_blocked {
            content = content.push(note(crate::fl!(
                "settings-phone-firewall",
                port = self.settings.phone_port
            )));
        }
        if let Some(status) = &self.phone_status {
            let line = match status {
                crate::phone::Status::Receiving { name, percent } => crate::fl!(
                    "settings-phone-receiving",
                    name = name.clone(),
                    percent = percent.to_string()
                ),
                crate::phone::Status::Received(name) => {
                    crate::fl!("settings-phone-received", name = name.clone())
                }
                crate::phone::Status::Incomplete(name) => {
                    crate::fl!("settings-phone-incomplete", name = name.clone())
                }
            };
            content = content.push(scramble_ui::styled(line, Type::BodyMedium));
        }
        content
            .push(
                row![
                    container(note(crate::fl!("settings-phone-new-address-note"))).width(Fill),
                    scramble_ui::button(Kind::Outlined, crate::fl!("settings-phone-new-address"))
                        .on_press(SettingsMessage::PhoneNewAddress),
                ]
                .spacing(16)
                .align_y(Center),
            )
            .into()
    }

    /// The AVB network: the interface plaa goes on, and plaa's own talker.
    fn network_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        #[cfg(target_os = "linux")]
        if self.avb_missing {
            return column![note(crate::fl!("settings-avb-missing"))];
        }
        let off = crate::fl!("settings-avb-off");
        let label = |interface: &avb_media::Interface| {
            if interface.can_send {
                interface.name.clone()
            } else if cfg!(target_os = "macos") {
                crate::fl!("settings-avb-off-mac", interface = interface.name.clone())
            } else {
                crate::fl!("settings-avb-no-clock", interface = interface.name.clone())
            }
        };
        let mut options = vec![off.clone()];
        options.extend(self.avb_interfaces.iter().map(label));
        let chosen = self.settings.avb_interface.as_ref();
        let selected = chosen.map_or(off, |name| {
            self.avb_interfaces
                .iter()
                .find(|interface| &interface.name == name)
                .map_or_else(|| name.clone(), label)
        });
        let interfaces = self.avb_interfaces.clone();
        let pick = dropdown::pick(options, Some(selected), move |picked| {
            SettingsMessage::AvbInterface(
                interfaces
                    .iter()
                    .find(|interface| label(interface) == picked)
                    .map(|interface| interface.name.clone()),
            )
        })
        .width(Fill);
        let idle_note = if cfg!(target_os = "macos") {
            crate::fl!("settings-avb-talker-note-mac")
        } else {
            crate::fl!("settings-avb-talker-note")
        };
        let talker_note = match &self.avb_snapshot.talker {
            _ if self.settings.avb_interface.is_none() => idle_note,
            avb_media::TalkerState::Blocked(why) => {
                crate::fl!("network-blocked", reason = why.clone())
            }
            avb_media::TalkerState::Waiting => crate::fl!("network-waiting"),
            avb_media::TalkerState::Streaming => crate::fl!("network-sending"),
            avb_media::TalkerState::Off => idle_note,
        };
        let mut content = column![
            column![
                scramble_ui::styled(crate::fl!("settings-avb-interface"), Type::BodyLarge),
                note(if cfg!(target_os = "macos") {
                    crate::fl!("settings-avb-interface-note-mac")
                } else {
                    crate::fl!("settings-avb-interface-note")
                }),
                pick,
            ]
            .spacing(8),
        ]
        .spacing(12);
        if let Some(error) = &self.avb_error {
            content = content.push(scramble_ui::aligned(
                scramble_ui::styled(error, Type::BodyMedium).style(style::error_text),
            ));
        }
        // This computer's streams that avb-endpointd keeps from their
        // sound devices, and pipewire-alsa where that is why.
        let snapshot = &self.avb_snapshot;
        for kept in &snapshot.audio_errors {
            let (stream, error) = (kept.stream.clone(), kept.error.clone());
            let said = if kept.output {
                crate::fl!(
                    "settings-avb-audio-error-output",
                    stream = stream,
                    error = error
                )
            } else {
                crate::fl!(
                    "settings-avb-audio-error-input",
                    stream = stream,
                    error = error
                )
            };
            content = content.push(scramble_ui::aligned(
                scramble_ui::styled(said, Type::BodyMedium).style(style::error_text),
            ));
        }
        if !snapshot.audio_errors.is_empty() && snapshot.pipewire_alsa_missing {
            content = content.push(note(crate::fl!("avb-pipewire-alsa")));
        }
        content = content.push(switch_row(
            crate::fl!("settings-avb-talker"),
            talker_note,
            self.settings.avb_talker,
            SettingsMessage::AvbTalker,
        ));
        // Video comes from the network on Linux alone.
        if cfg!(target_os = "linux") {
            content = content.push(switch_row(
                crate::fl!("settings-avb-video-input"),
                crate::fl!("settings-avb-video-input-note"),
                self.settings.avb_video_input,
                SettingsMessage::AvbVideoInput,
            ));
            content = content.push(switch_row(
                crate::fl!("settings-avb-wake"),
                crate::fl!("settings-avb-wake-note"),
                self.settings.avb_wake,
                SettingsMessage::AvbWake,
            ));
        }
        #[cfg(target_os = "linux")]
        {
            content = content.push(self.sharing_sections());
        }
        // The entity's name is its own: macOS's on a Mac, the computer's on
        // Linux, which controllers can change.
        content
    }

    /// Camera Sharing and Mic Sharing: whether everyone on the network
    /// may watch this computer's camera and hear its microphone, and which
    /// ones sharing and calls send, as avb-endpointd keeps them.
    #[cfg(target_os = "linux")]
    fn sharing_sections(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let sharing = &self.sharing;
        let camera_head = [
            component::section(crate::fl!("settings-camera-sharing")),
            note(crate::fl!("settings-camera-sharing-note")),
        ];
        let mic_head = [
            component::section(crate::fl!("settings-mic-sharing")),
            note(crate::fl!("settings-mic-sharing-note")),
        ];
        let unable = match &self.settings.avb_interface {
            None => Some(crate::fl!("settings-sharing-no-interface")),
            Some(interface) if !sharing.running => Some(crate::fl!(
                "settings-sharing-not-running",
                interface = interface.clone()
            )),
            Some(_) => None,
        };
        let sections = iced::widget::Column::new().spacing(12);
        if let Some(unable) = unable {
            return sections
                .extend(camera_head)
                .extend(mic_head)
                .push(note(unable));
        }
        sections
            .extend(camera_head)
            .extend(self.camera_sharing())
            .extend(mic_head)
            .extend(self.mic_sharing())
    }

    /// Camera Sharing's switch and camera, under its heading.
    #[cfg(target_os = "linux")]
    fn camera_sharing(&self) -> Vec<Element<'_, SettingsMessage>> {
        let sharing = &self.sharing;
        let interface = self.settings.avb_interface.clone().unwrap_or_default();
        if !sharing.cameras_able {
            return vec![note(crate::fl!(
                "settings-camera-sharing-old",
                interface = interface
            ))];
        }
        if sharing.cameras.is_empty() && sharing.camera.is_none() {
            return vec![note(crate::fl!("settings-camera-sharing-none"))];
        }
        let watchers = self.camera_watchers();
        let state = if !sharing.camera_on {
            crate::fl!("settings-camera-share-off")
        } else if sharing.camera_held {
            crate::fl!("settings-camera-share-held")
        } else if watchers.is_empty() {
            crate::fl!("settings-camera-share-on")
        } else {
            crate::fl!("settings-camera-share-watched", names = watchers.join(", "))
        };
        let chosen = sharing
            .camera
            .clone()
            .or_else(|| sharing.cameras.first().map(|camera| camera.id.clone()));
        let mut rows = vec![
            switch_row(
                crate::fl!("settings-camera-share"),
                state,
                sharing.camera_on,
                SettingsMessage::ShareCamera,
            ),
            device_pick(
                &sharing.cameras,
                chosen.as_deref(),
                crate::fl!("settings-camera-sharing-unplugged"),
                SettingsMessage::SharingCamera,
            ),
        ];
        if let Some(error) = &sharing.camera_error {
            rows.push(scramble_ui::aligned(
                scramble_ui::styled(error, Type::BodyMedium).style(style::error_text),
            ));
        }
        rows
    }

    /// Mic Sharing's switch and microphone, under its heading.
    #[cfg(target_os = "linux")]
    fn mic_sharing(&self) -> Vec<Element<'_, SettingsMessage>> {
        let sharing = &self.sharing;
        if !sharing.mics_able {
            let interface = self.settings.avb_interface.clone().unwrap_or_default();
            return vec![note(crate::fl!(
                "settings-mic-sharing-old",
                interface = interface
            ))];
        }
        let listeners = self.mic_listeners();
        let state = if !sharing.mic_on {
            crate::fl!("settings-mic-share-off")
        } else if sharing.mic_held {
            crate::fl!("settings-mic-share-held")
        } else if listeners.is_empty() {
            crate::fl!("settings-mic-share-on")
        } else {
            crate::fl!("settings-mic-share-heard", names = listeners.join(", "))
        };
        // The system's microphone reads as plaa names it elsewhere.
        let system = crate::fl!("settings-audio-device-system");
        let microphones: Vec<crate::sharing::Device> = sharing
            .microphones
            .iter()
            .map(|microphone| crate::sharing::Device {
                id: microphone.id.clone(),
                name: if microphone.id == crate::sharing::DEFAULT {
                    system.clone()
                } else {
                    microphone.name.clone()
                },
            })
            .collect();
        let chosen = sharing
            .microphone
            .clone()
            .or_else(|| self.mic_picked.clone())
            .unwrap_or_else(|| crate::sharing::DEFAULT.into());
        vec![
            switch_row(
                crate::fl!("settings-mic-share"),
                state,
                sharing.mic_on,
                SettingsMessage::ShareMic,
            ),
            device_pick(
                &microphones,
                Some(&chosen),
                crate::fl!("settings-mic-sharing-unplugged"),
                SettingsMessage::SharingMicrophone,
            ),
        ]
    }

    /// Looks at how sharing stands in the daemon on plaa's interface.
    #[cfg(target_os = "linux")]
    pub(crate) fn look_at_sharing(&mut self) {
        self.look_for_avb();
        self.sharing = match &self.settings.avb_interface {
            Some(interface) => crate::sharing::read(interface),
            None => crate::sharing::Sharing::default(),
        };
    }

    /// The sound input recordings come from: the system's default, or
    /// one chosen.
    fn microphone_row(&self) -> Element<'_, SettingsMessage> {
        let system = crate::fl!("settings-audio-device-system");
        let mut options = vec![system.clone()];
        options.extend(self.input_devices.iter().map(|device| device.name.clone()));
        let selected = self
            .settings
            .microphone
            .as_ref()
            .and_then(|id| self.input_devices.iter().find(|device| &device.id == id))
            .map_or(system, |device| device.name.clone());
        let devices = self.input_devices.clone();
        let pick = dropdown::pick(options, Some(selected), move |name| {
            SettingsMessage::Microphone(
                devices
                    .iter()
                    .find(|device| device.name == name)
                    .map(|device| device.id.clone()),
            )
        })
        .width(Fill);
        column![
            component::section(crate::fl!("record-microphone")),
            note(crate::fl!("settings-microphone-note")),
            pick,
        ]
        .spacing(12)
        .into()
    }

    /// The camera recordings take pictures from:
    /// the one chosen, or the first there is.
    fn camera_row(&self) -> Element<'_, SettingsMessage> {
        let names: Vec<String> = self
            .cameras
            .iter()
            .map(|camera| camera.name.clone())
            .collect();
        let chosen = self
            .settings
            .camera
            .as_ref()
            .and_then(|id| self.cameras.iter().find(|camera| &camera.id == id))
            .or(self.cameras.first())
            .map(|camera| camera.name.clone());
        let cameras = self.cameras.clone();
        let pick = dropdown::pick(names, chosen, move |name| {
            let id = cameras
                .iter()
                .find(|camera| camera.name == name)
                .map(|camera| camera.id.clone())
                .unwrap_or_default();
            SettingsMessage::Camera(id)
        })
        .width(Fill);
        column![
            component::section(crate::fl!("record-camera")),
            note(crate::fl!("settings-camera-note")),
            pick,
            switch_row(
                crate::fl!("settings-camera-full"),
                crate::fl!("settings-camera-full-note"),
                self.settings.camera_full,
                SettingsMessage::CameraFull,
            ),
        ]
        .spacing(12)
        .into()
    }

    /// The quality streams play in: as tall as the screen, the best, or
    /// at most a height.
    fn stream_quality_row(&self) -> Element<'_, SettingsMessage> {
        let label = |quality: StreamQuality| match quality {
            StreamQuality::Auto => crate::fl!("settings-quality-auto"),
            StreamQuality::Best => crate::fl!("settings-quality-best"),
            StreamQuality::AtMost(lines) => crate::fl!("quality-lines", lines = lines.to_string()),
        };
        let choices: Vec<StreamQuality> = [StreamQuality::Auto, StreamQuality::Best]
            .into_iter()
            .chain(
                [2160, 1440, 1080, 720, 480, 360]
                    .into_iter()
                    .map(StreamQuality::AtMost),
            )
            .collect();
        let options: Vec<String> = choices.iter().copied().map(label).collect();
        let selected = label(self.settings.stream_quality);
        let pick = dropdown::pick(options.clone(), Some(selected), move |name| {
            let at = options.iter().position(|option| *option == name);
            SettingsMessage::StreamQuality(at.map_or(StreamQuality::Auto, |at| choices[at]))
        })
        .width(Fill);
        column![
            scramble_ui::styled(crate::fl!("settings-stream-quality"), Type::BodyLarge),
            note(crate::fl!("settings-stream-quality-note")),
            pick,
        ]
        .spacing(8)
        .into()
    }

    /// The sound output device: the system's default, or one of those it
    /// had when Settings opened.
    fn audio_device_row(&self) -> Element<'_, SettingsMessage> {
        let system = crate::fl!("settings-audio-device-system");
        let mut options = vec![system.clone()];
        options.extend(self.audio_devices.iter().map(|device| device.name.clone()));
        let selected = self
            .settings
            .audio_device
            .as_ref()
            .and_then(|id| self.audio_devices.iter().find(|device| &device.id == id))
            .map_or(system, |device| device.name.clone());
        let devices = self.audio_devices.clone();
        let pick = dropdown::pick(options, Some(selected), move |name| {
            SettingsMessage::AudioDevice(
                devices
                    .iter()
                    .find(|device| device.name == name)
                    .map(|device| device.id.clone()),
            )
        })
        .width(Fill);
        column![
            scramble_ui::styled(crate::fl!("settings-audio-device"), Type::BodyLarge),
            pick,
        ]
        .spacing(8)
        .into()
    }

    /// The microphone and camera plaa uses, then its languages.
    fn general_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let mut general = column![self.microphone_row()].spacing(28);
        if !self.cameras.is_empty() {
            general = general.push(self.camera_row());
        }
        general = general.push(self.language_settings());
        // A store updates the plaa it sells.
        if self.updater.shown() && !APP_STORE && !crate::from_store() {
            general = general.push(
                column![
                    component::section(self.updater.title()),
                    self.updater.view(SettingsMessage::Update),
                ]
                .spacing(12),
            );
        }
        general
    }

    /// The interface's language, and the languages of tracks to pick.
    fn language_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let system = crate::fl!("settings-language-system");
        let mut options = vec![system.clone()];
        options.extend(
            crate::i18n::languages()
                .iter()
                .map(|(_, name)| name.clone()),
        );
        let selected = match self.settings.chosen_language() {
            None => system.clone(),
            Some(tag) => crate::i18n::languages()
                .iter()
                .find(|(candidate, _)| candidate == tag)
                .map_or(system.clone(), |(_, name)| name.clone()),
        };
        let language = dropdown::pick(options, Some(selected), move |name| {
            let tag = crate::i18n::languages()
                .iter()
                .find(|(_, candidate)| *candidate == name)
                .map_or_else(
                    || plaa_store::settings::SYSTEM_LANGUAGE.to_owned(),
                    |(tag, _)| tag.clone(),
                );
            SettingsMessage::Language(tag)
        })
        .width(Fill);
        let field = |index: usize, label: String| {
            component::text_field(
                label,
                &self.language_drafts[index],
                Backdrop::ContainerHigh,
                move |input| input.on_input(move |text| SettingsMessage::Languages(index, text)),
            )
        };
        column![
            component::section(crate::fl!("settings-interface-language")),
            language,
            component::section(crate::fl!("settings-track-languages")),
            note(crate::fl!("settings-track-languages-note")),
            field(0, crate::fl!("settings-audio-languages")),
            field(1, crate::fl!("settings-subtitle-languages")),
        ]
        .spacing(12)
    }

    /// Outside control: whether agents may control plaa, those allowed,
    /// and what plaa asks about first.
    fn agent_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        use crate::app::tools::Kind as ToolKind;
        let mut content = column![switch_row(
            crate::fl!("settings-allow-outside-control"),
            crate::fl!("settings-allow-outside-control-note"),
            self.settings.outside_control,
            SettingsMessage::OutsideControl,
        )]
        .spacing(12);
        if !self.settings.allowed_agents.is_empty() {
            content = content.push(
                row![
                    container(note(crate::fl!(
                        "settings-allowed-agents",
                        agents = self.settings.allowed_agents.join(", ")
                    )))
                    .width(Fill),
                    scramble_ui::button(Kind::Text, crate::fl!("settings-forget-agents"))
                        .on_press(SettingsMessage::ForgetAgents),
                ]
                .spacing(16)
                .align_y(Center),
            );
        }
        let mut asks = column![note(crate::fl!("settings-ask-before-note"))].spacing(4);
        for kind in ToolKind::ALL {
            let label = match kind {
                ToolKind::Read => crate::fl!("settings-ask-reading"),
                ToolKind::Play => crate::fl!("settings-ask-playing"),
                ToolKind::Open => crate::fl!("settings-ask-opening"),
                ToolKind::Edit => crate::fl!("settings-ask-editing"),
            };
            asks = asks.push(
                row![
                    container(scramble_ui::styled(label, Type::BodyLarge)).width(Fill),
                    toggler(kind.asks(&self.settings.ask_before))
                        .on_toggle(move |on| SettingsMessage::AskBefore(kind, on))
                        .size(28)
                        .style(style::switch),
                ]
                .spacing(16)
                .align_y(Center),
            );
        }
        content.push(asks)
    }

    /// The models the assistant panel can use, and adding one.
    fn assistant_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        use crate::app::assistant::{
            ContextSize, Found, ModelMessage, ProviderChoice, choice_of, context_sizes,
            provider_label, shown_name,
        };
        let send = |message: ModelMessage| SettingsMessage::Model(message);
        let note = |text: String| {
            scramble_ui::aligned(
                scramble_ui::styled(text, Type::BodyMedium).style(style::on_surface_variant),
            )
        };
        let small = |text: String| {
            scramble_ui::aligned(
                scramble_ui::styled(text, Type::BodySmall).style(style::on_surface_variant),
            )
        };
        let context_menu = |size: u32, on_pick: Box<dyn Fn(ContextSize) -> SettingsMessage>| {
            scramble_ui::dropdown::pick(context_sizes(), Some(ContextSize(size)), on_pick)
                .size(button::Size::ExtraSmall)
        };
        let mut models = column![note(crate::fl!("settings-assistant-note"))].spacing(8);
        if self.assistant_models.is_empty() {
            models = models.push(note(crate::fl!("settings-assistant-none")));
        }
        for model in &self.assistant_models {
            let used = self.settings.assistant_model.as_deref() == Some(model.id.as_str());
            let choice = choice_of(model);
            let provider = choice.as_ref().map_or_else(
                || model.provider.clone(),
                |choice| provider_label(choice.provider),
            );
            let detail = match &model.address {
                Some(address) => format!("{provider} · {address}"),
                None => provider,
            };
            let context: Element<'_, SettingsMessage> = match &choice {
                Some(choice) if choice.provider.sets_context() => {
                    let id = model.id.clone();
                    component::tip(
                        context_menu(
                            model.context.unwrap_or(plaa_assist::DEFAULT_CONTEXT),
                            Box::new(move |size| send(ModelMessage::Context(id.clone(), size))),
                        ),
                        crate::fl!("settings-assistant-context"),
                    )
                }
                _ => space().into(),
            };
            let action: Element<'_, SettingsMessage> = if used {
                scramble_ui::styled(crate::fl!("settings-assistant-in-use"), Type::LabelLarge)
                    .style(style::on_surface_variant)
                    .into()
            } else {
                scramble_ui::button(Kind::Text, crate::fl!("settings-assistant-use"))
                    .on_press(send(ModelMessage::Use(model.id.clone())))
                    .into()
            };
            // One width, so the context menus line up.
            let action = container(action)
                .width(72)
                .align_x(iced::alignment::Horizontal::Center);
            models = models.push(
                row![
                    column![
                        scramble_ui::styled(shown_name(model), Type::BodyLarge),
                        scramble_ui::styled(detail, Type::BodyMedium)
                            .style(style::on_surface_variant),
                    ]
                    .spacing(2)
                    .width(Fill),
                    context,
                    action,
                    component::tip(
                        scramble_ui::icon_button(Icon::Delete)
                            .on_press(send(ModelMessage::Remove(model.id.clone()))),
                        crate::fl!("settings-assistant-remove")
                    ),
                ]
                .spacing(8)
                .align_y(Center),
            );
        }

        let form = &self.model_form;
        let provider = form.provider;
        let label = provider_label(provider);
        let provider_menu = scramble_ui::dropdown::pick(
            plaa_assist::Provider::ALL.map(ProviderChoice),
            Some(ProviderChoice(provider)),
            |choice| SettingsMessage::Model(ModelMessage::Provider(choice)),
        )
        .width(Fill);
        let mut add = column![
            component::section(crate::fl!("settings-assistant-add")),
            provider_menu,
        ]
        .spacing(12);

        // How plaa reaches the provider: its key, or its server.
        if provider.needs_key() {
            if form.asks_for_key() {
                add = add.push(
                    row![
                        container(component::text_field(
                            crate::fl!("settings-assistant-key"),
                            &form.key,
                            Backdrop::ContainerHigh,
                            |input| {
                                input
                                    .secure(true)
                                    .on_input(move |key| send(ModelMessage::Key(key)))
                                    .on_submit(send(ModelMessage::UseKey))
                            },
                        ))
                        .width(Fill),
                        component::beside_field(
                            scramble_ui::button(
                                Kind::Filled,
                                crate::fl!("settings-assistant-use-key")
                            )
                            .on_press(send(ModelMessage::UseKey))
                        ),
                    ]
                    .spacing(8)
                    .align_y(Center),
                );
                if let Some(page) = plaa_assist::key_page(provider) {
                    add = add.push(
                        row![
                            container(small(crate::fl!(
                                "settings-assistant-key-where",
                                provider = label.clone()
                            )))
                            .width(Fill),
                            scramble_ui::button(
                                Kind::Text,
                                crate::fl!("settings-assistant-get-key")
                            )
                            .on_press(send(ModelMessage::OpenLink(page))),
                        ]
                        .spacing(8)
                        .align_y(Center),
                    );
                }
            } else if form.key_kept == Some(true) {
                add = add.push(
                    row![
                        container(note(crate::fl!(
                            "settings-assistant-key-kept",
                            provider = label.clone()
                        )))
                        .width(Fill),
                        scramble_ui::button(
                            Kind::Text,
                            crate::fl!("settings-assistant-change-key")
                        )
                        .on_press(send(ModelMessage::ChangeKey)),
                    ]
                    .spacing(8)
                    .align_y(Center),
                );
            }
        } else {
            // The address field shows when no server answered, or one was
            // found at the address typed; it has its own Look again.
            let found = matches!(form.found, Found::Models(..) | Found::Looking);
            let field_shown = !(found && form.address.is_empty()) || form.other_address;
            let server: Element<'_, SettingsMessage> = match &form.found {
                Found::Models(Some(address), _) => {
                    let mut line = row![
                        container(small(crate::fl!(
                            "settings-assistant-found-at",
                            provider = label.clone(),
                            // Without the scheme, which would wrap alone.
                            address = address
                                .split_once("://")
                                .map_or(address.as_str(), |(_, rest)| rest)
                                .to_owned()
                        )))
                        .width(Fill),
                    ]
                    .spacing(8)
                    .align_y(Center);
                    if !field_shown {
                        line = line
                            .push(
                                scramble_ui::button(
                                    Kind::Text,
                                    crate::fl!("settings-assistant-other-address"),
                                )
                                .on_press(send(ModelMessage::OtherAddress)),
                            )
                            .push(
                                scramble_ui::button(
                                    Kind::Text,
                                    crate::fl!("settings-assistant-look-again"),
                                )
                                .on_press(send(ModelMessage::Search)),
                            );
                    }
                    line.into()
                }
                Found::NoServer => {
                    let mut lines = column![note(if plaa_assist::HTTPS_ONLY {
                        crate::fl!("settings-assistant-https", provider = label.clone())
                    } else {
                        crate::fl!("settings-assistant-no-server", provider = label.clone())
                    })]
                    .spacing(8);
                    if let Some(page) = plaa_assist::server_page(provider) {
                        lines = lines.push(
                            scramble_ui::button(
                                Kind::Tonal,
                                crate::fl!(
                                    "settings-assistant-get-server",
                                    provider = label.clone()
                                ),
                            )
                            .on_press(send(ModelMessage::OpenLink(page))),
                        );
                    }
                    lines.into()
                }
                _ => space().into(),
            };
            add = add.push(server);
            if field_shown {
                add = add.push(
                    row![
                        container(component::text_field(
                            crate::fl!(
                                "settings-assistant-address",
                                example = provider.example_address().unwrap_or_default()
                            ),
                            &form.address,
                            Backdrop::ContainerHigh,
                            |input| {
                                input
                                    .on_input(move |address| send(ModelMessage::Address(address)))
                                    .on_submit(send(ModelMessage::Search))
                            },
                        ))
                        .width(Fill),
                        component::beside_field(
                            scramble_ui::button(
                                Kind::Text,
                                crate::fl!("settings-assistant-look-again")
                            )
                            .on_press_maybe(
                                (!matches!(form.found, Found::Looking))
                                    .then_some(send(ModelMessage::Search)),
                            )
                        ),
                    ]
                    .spacing(8)
                    .align_y(Center),
                );
            }
        }
        if provider.sets_context() && matches!(form.found, Found::Models(..)) {
            add = add.push(
                column![
                    row![
                        container(scramble_ui::aligned(scramble_ui::styled(
                            crate::fl!("settings-assistant-context"),
                            Type::BodyLarge
                        )))
                        .width(Fill),
                        context_menu(
                            form.context,
                            Box::new(move |size| send(ModelMessage::FormContext(size))),
                        ),
                    ]
                    .spacing(8)
                    .align_y(Center),
                    small(crate::fl!("settings-assistant-context-note")),
                ]
                .spacing(4),
            );
        }

        // The models found, to add with one click.
        match &form.found {
            Found::Looking => add = add.push(note(crate::fl!("settings-assistant-looking"))),
            Found::Failed(problem) => {
                add = add.push(scramble_ui::aligned(
                    scramble_ui::styled(problem.clone(), Type::BodyMedium).style(style::error_text),
                ));
            }
            Found::Models(address, found) => {
                if found.is_empty() {
                    add = add.push(note(crate::fl!(
                        "settings-assistant-found-none",
                        provider = label.clone()
                    )));
                }
                for info in found {
                    // Ollama answers to a name with or without `:latest`.
                    let bare = info.id.strip_suffix(":latest").unwrap_or(&info.id);
                    let added = self.assistant_models.iter().any(|model| {
                        let saved = model.model.strip_suffix(":latest").unwrap_or(&model.model);
                        saved == bare
                            && choice_of(model).is_some_and(|choice| choice.provider == provider)
                            && (model.address == *address
                                || model.address.is_none()
                                    && address.as_deref() == provider.default_address())
                    });
                    let mut tags = Vec::new();
                    if info.recommended {
                        tags.push(crate::fl!("settings-assistant-recommended"));
                    }
                    match info.tools {
                        Some(false) => tags.push(crate::fl!("settings-assistant-no-tools")),
                        Some(true) if !provider.needs_key() => {
                            tags.push(crate::fl!("settings-assistant-uses-tools"));
                        }
                        _ => {}
                    }
                    if info.vision == Some(true) && !provider.needs_key() {
                        tags.push(crate::fl!("settings-assistant-sees"));
                    }
                    let mut detail = info.id.clone();
                    if !tags.is_empty() {
                        detail = format!("{detail} · {}", tags.join(" · "));
                    }
                    let usable = info.tools != Some(false);
                    let button: Element<'_, SettingsMessage> = if added {
                        scramble_ui::styled(
                            crate::fl!("settings-assistant-added-tag"),
                            Type::LabelLarge,
                        )
                        .style(style::on_surface_variant)
                        .into()
                    } else if form.adding.as_deref() == Some(info.id.as_str()) {
                        scramble_ui::styled(
                            crate::fl!("settings-assistant-trying"),
                            Type::LabelLarge,
                        )
                        .style(style::on_surface_variant)
                        .into()
                    } else {
                        scramble_ui::button(
                            Kind::Tonal,
                            crate::fl!("settings-assistant-add-button"),
                        )
                        .on_press_maybe(
                            (usable && form.adding.is_none())
                                .then(|| send(ModelMessage::Add(info.id.clone()))),
                        )
                        .into()
                    };
                    let name = scramble_ui::styled(info.name.clone(), Type::BodyLarge);
                    let name = if usable {
                        name
                    } else {
                        name.style(style::on_surface_variant)
                    };
                    add = add.push(
                        row![column![name, small(detail)].spacing(2).width(Fill), button,]
                            .spacing(8)
                            .align_y(Center),
                    );
                    // Why its trial failed, on the row tried.
                    if let Some((_, why, help)) =
                        form.failed.as_ref().filter(|(id, ..)| *id == info.id)
                    {
                        let mut line = row![
                            container(scramble_ui::aligned(
                                scramble_ui::styled(why.clone(), Type::BodySmall)
                                    .style(style::error_text)
                                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
                            ))
                            .width(Fill)
                        ]
                        .spacing(8)
                        .align_y(Center);
                        if let Some(page) = help {
                            line = line.push(
                                scramble_ui::button(
                                    Kind::Text,
                                    crate::fl!("settings-assistant-fix-it"),
                                )
                                .on_press(send(ModelMessage::OpenLink(page))),
                            );
                        }
                        add = add.push(line);
                    }
                }
            }
            Found::Nothing | Found::NoServer => {}
        }

        // A model the provider does not list, by its name.
        let reachable = match &form.found {
            Found::Models(..) => true,
            Found::NoServer | Found::Looking => false,
            Found::Nothing | Found::Failed(_) => {
                !provider.needs_key() || form.key_kept == Some(true)
            }
        };
        if reachable {
            add = add.push(
                row![
                    container(component::text_field(
                        crate::fl!(
                            "settings-assistant-model",
                            example = plaa_assist::example_model(provider)
                        ),
                        &form.typed,
                        Backdrop::ContainerHigh,
                        |input| {
                            input
                                .on_input(move |name| send(ModelMessage::Typed(name)))
                                .on_submit(send(ModelMessage::Add(form.typed.clone())))
                        },
                    ))
                    .width(Fill),
                    component::beside_field(
                        scramble_ui::button(
                            Kind::Text,
                            crate::fl!("settings-assistant-add-button")
                        )
                        .on_press_maybe(
                            (!form.typed.trim().is_empty() && form.adding.is_none())
                                .then(|| send(ModelMessage::Add(form.typed.clone()))),
                        )
                    ),
                ]
                .spacing(8)
                .align_y(Center),
            );
        }
        match &form.status {
            Some(Ok(done)) => add = add.push(note(done.clone())),
            Some(Err(problem)) => {
                add = add.push(scramble_ui::aligned(
                    scramble_ui::styled(problem.clone(), Type::BodyMedium).style(style::error_text),
                ));
            }
            None => {}
        }
        column![models, add].spacing(20)
    }

    pub(crate) fn settings_update(&mut self, message: SettingsMessage) -> Task<Message> {
        match message {
            SettingsMessage::Close(id) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.settings_open = false;
                }
                return Task::none();
            }
            SettingsMessage::Tab(tab) => {
                self.settings_tab = tab;
                #[cfg(target_os = "linux")]
                if tab == SettingsTab::Network {
                    self.look_at_sharing();
                }
                return self.assistant_tab_shown();
            }
            SettingsMessage::Model(message) => return self.model_settings(message),
            SettingsMessage::Update(event) => {
                return match self.updater.update(event) {
                    scramble_ui::update::Effect::Task(task) => {
                        task.map(|event| Message::Settings(SettingsMessage::Update(event)))
                    }
                    scramble_ui::update::Effect::Quit => self.quit(),
                };
            }
            SettingsMessage::MakeDefaultApp => {
                self.default_app = None;
                return Task::perform(default_app::make_default(), |result| {
                    Message::Settings(SettingsMessage::DefaultAppDone(result))
                });
            }
            SettingsMessage::DefaultAppDone(result) => {
                self.default_app = Some(result);
                return refresh_default_app_status();
            }
            SettingsMessage::DefaultAppStatus(status) => {
                self.default_app_status = status;
                return Task::none();
            }
            SettingsMessage::AudioDevices(devices) => {
                self.audio_devices = devices;
                return Task::none();
            }
            SettingsMessage::Appearance(appearance) => {
                self.settings.appearance = appearance;
                self.refresh_theme();
            }
            SettingsMessage::SystemAccent(on) => {
                self.settings.system_accent = on;
                self.refresh_theme();
            }
            SettingsMessage::Accent(hex) => {
                self.settings.accent_color = Some(hex);
                self.refresh_theme();
            }
            SettingsMessage::Overlay(on) => {
                self.settings.overlay = on;
                self.apply_looks();
            }
            SettingsMessage::OverlayDelay(seconds) => {
                self.settings.overlay_delay = seconds;
                return Task::none();
            }
            SettingsMessage::OverlayTransparency(percent) => {
                self.settings.overlay_transparency = percent;
                self.apply_looks();
                return Task::none();
            }
            SettingsMessage::CornerRadius(radius) => {
                self.settings.corner_radius = radius;
                self.apply_looks();
                return Task::none();
            }
            SettingsMessage::Animations(on) => {
                self.settings.animations = on;
                self.apply_looks();
            }
            SettingsMessage::Hardware(on) => {
                self.settings.hardware_decoding = on;
                // Exports choose their encoders again.
                self.forget_encoders();
            }
            SettingsMessage::AudioDevice(device) => {
                for window in self.windows.values() {
                    if let Some(player) = window.player() {
                        player.player.set_audio_device(device.clone());
                    }
                }
                self.settings.audio_device = device;
            }
            SettingsMessage::Resume(on) => self.settings.resume = on,
            SettingsMessage::FolderPlaylists(on) => self.settings.folder_playlists = on,
            SettingsMessage::StreamQuality(quality) => self.settings.stream_quality = quality,
            SettingsMessage::WebPages(on) => self.settings.web_pages = on,
            SettingsMessage::Language(tag) => {
                self.settings.language = tag;
                crate::i18n::set_language(self.settings.chosen_language());
                #[cfg(target_os = "macos")]
                crate::menu_macos::install();
            }
            SettingsMessage::Languages(index, text) => {
                let codes: Vec<String> = text
                    .split([',', ' '])
                    .map(str::trim)
                    .filter(|code| !code.is_empty())
                    .map(str::to_owned)
                    .collect();
                if index == 0 {
                    self.settings.audio_languages = codes;
                } else {
                    self.settings.subtitle_languages = codes;
                }
                self.language_drafts[index] = text;
            }
            SettingsMessage::ChooseFolder(folder) => {
                let (title, current) = match folder {
                    Folder::SoundRecordings => (
                        crate::fl!("settings-sound-recordings"),
                        self.settings.sound_recordings.clone(),
                    ),
                    Folder::VideoRecordings => (
                        crate::fl!("settings-video-recordings"),
                        self.settings.video_recordings.clone(),
                    ),
                    Folder::Screenshots => (
                        crate::fl!("settings-screenshots"),
                        self.settings.screenshots.clone(),
                    ),
                };
                return Task::perform(
                    crate::dialog::choose_folder(title, Some(current)),
                    move |result| Message::Settings(SettingsMessage::FolderChosen(folder, result)),
                );
            }
            SettingsMessage::FolderChosen(folder, result) => match result {
                Ok(Some(path)) => {
                    #[cfg(target_os = "macos")]
                    if APP_STORE {
                        crate::sandbox_macos::keep(folder.key(), &path);
                    }
                    match folder {
                        Folder::SoundRecordings => self.settings.sound_recordings = path,
                        Folder::VideoRecordings => self.settings.video_recordings = path,
                        Folder::Screenshots => self.settings.screenshots = path,
                    }
                    self.apply_phone();
                }
                Ok(None) => return Task::none(),
                Err(error) => {
                    self.settings_error = Some(error);
                    return Task::none();
                }
            },
            SettingsMessage::PhoneSending(on) => {
                self.settings.phone_sending = on;
                self.apply_phone();
            }
            SettingsMessage::PhoneNewAddress => self.phone_new_address(),
            SettingsMessage::CopyPhoneAddress(address) => {
                return iced::clipboard::write(address);
            }
            SettingsMessage::SliderReleased => {}
            SettingsMessage::AvbInterface(interface) => {
                self.settings.avb_interface = interface;
                self.apply_avb();
                #[cfg(target_os = "linux")]
                self.look_at_sharing();
            }
            #[cfg(target_os = "linux")]
            SettingsMessage::SharingLook => {
                self.look_at_sharing();
                return Task::none();
            }
            #[cfg(target_os = "linux")]
            SettingsMessage::ShareCamera(on) => {
                if let Some(interface) = &self.settings.avb_interface {
                    let camera =
                        self.sharing.camera.clone().or_else(|| {
                            self.sharing.cameras.first().map(|camera| camera.id.clone())
                        });
                    self.sharing.camera_on = on;
                    if on {
                        self.sharing.camera.clone_from(&camera);
                    }
                    crate::sharing::change(
                        interface,
                        crate::sharing::Change::ShareCamera { on, camera },
                    );
                }
                return Task::none();
            }
            #[cfg(target_os = "linux")]
            SettingsMessage::SharingCamera(camera) => {
                if let Some(interface) = &self.settings.avb_interface
                    && !camera.is_empty()
                {
                    self.sharing.camera = Some(camera.clone());
                    crate::sharing::change(interface, crate::sharing::Change::Camera(camera));
                }
                return Task::none();
            }
            #[cfg(target_os = "linux")]
            SettingsMessage::ShareMic(on) => {
                if let Some(interface) = &self.settings.avb_interface {
                    let microphone = self
                        .sharing
                        .microphone
                        .clone()
                        .or_else(|| self.mic_picked.clone());
                    self.sharing.mic_on = on;
                    if on && self.sharing.microphone.is_none() {
                        self.sharing.microphone = Some(
                            microphone
                                .clone()
                                .unwrap_or_else(|| crate::sharing::DEFAULT.into()),
                        );
                    }
                    crate::sharing::change(
                        interface,
                        crate::sharing::Change::ShareMic { on, microphone },
                    );
                }
                return Task::none();
            }
            // With no Mic output yet, the pick waits for sharing to add one.
            #[cfg(target_os = "linux")]
            SettingsMessage::SharingMicrophone(microphone) => {
                if microphone.is_empty() {
                    return Task::none();
                }
                match &self.settings.avb_interface {
                    Some(interface) if self.sharing.microphone.is_some() => {
                        self.sharing.microphone = Some(microphone.clone());
                        crate::sharing::change(
                            interface,
                            crate::sharing::Change::Microphone(microphone),
                        );
                    }
                    _ => self.mic_picked = Some(microphone),
                }
                return Task::none();
            }
            SettingsMessage::AvbTalker(on) => {
                self.settings.avb_talker = on;
                self.apply_avb();
            }
            SettingsMessage::AvbVideoInput(on) => {
                self.settings.avb_video_input = on;
                self.offer_daemon(false);
                self.save_settings();
                return self.follow_watching();
            }
            SettingsMessage::AvbWake(on) => {
                self.settings.avb_wake = on;
                self.offer_daemon(true);
            }
            SettingsMessage::Microphone(id) => self.settings.microphone = id,
            SettingsMessage::Camera(id) => self.settings.camera = Some(id),
            SettingsMessage::CameraFull(on) => {
                self.settings.camera_full = on;
                self.fit_cameras();
            }
            SettingsMessage::CaptureDevices(inputs, cameras) => {
                self.input_devices = inputs;
                self.cameras = cameras;
                return Task::none();
            }
            SettingsMessage::OutsideControl(on) => {
                self.settings.outside_control = on;
                if !on {
                    self.outside_control_off();
                }
            }
            SettingsMessage::ForgetAgents => self.settings.allowed_agents.clear(),
            SettingsMessage::AskBefore(kind, on) => {
                kind.set_asks(&mut self.settings.ask_before, on)
            }
        }
        self.save_settings();
        Task::none()
    }
}

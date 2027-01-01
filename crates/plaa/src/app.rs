//! The iced application: a window per file, a start window when there is
//! none, and Settings over whichever window asked.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Key, Modifiers};
use iced::widget::{container, image, space, stack};
use iced::window::{self, settings::PlatformSpecific};
use iced::{Center, Color, Element, Event, Fill, Size, Subscription, Task, Theme, event};
use plaa_store::positions::{self, Positions};
use plaa_store::recent::{self, Recent};
use plaa_store::settings::{self, Appearance, Settings, StreamQuality};
use scramble_media::waveform::Waveform;
use scramble_media::web::Page;
use scramble_media::{Event as PlayerEvent, Options, Player, Quality, Source, Thumbnails};
use scramble_ui::component::{self, Backdrop};
use scramble_ui::{Icon, Type, button, column, icon, omarchy, row, style};

use crate::External;
use crate::awake::{self, Awake};
use crate::editing::Mode;
use crate::playlist::{self, Playlist};
use crate::settings_view::{self, SettingsMessage, SettingsTab};
use crate::shortcuts::{self, Action};
use crate::window::{
    self as player_window, Casting, Control, Menu, PlayerWindow, QualityChoice, SPEEDS, Sheet,
};

mod agents;
pub(crate) mod assistant;
mod avb;
mod cast;
mod edits;
mod export;
mod phone;
mod recording;
pub(crate) mod tools;

/// plaa's id, reversed domain style: its desktop entry on Linux, and how
/// it names itself to the system's services everywhere.
pub const APP_ID: &str = if plaa_store::paths::PRODUCTION {
    "run.plaa"
} else {
    "run.plaa.Devel"
};

/// How long a notice shows before it goes away by itself.
const NOTICE_TIME: Duration = Duration::from_secs(6);
/// How often windows take the players' status while something plays.
const TICK: Duration = Duration::from_millis(100);
/// How often recording windows' meters move.
const METER_TICK: Duration = Duration::from_millis(33);
/// How often positions are saved while playing, in case plaa stops
/// without closing its windows.
const POSITIONS_SAVE: Duration = Duration::from_secs(60);
/// Going back this far into an item starts it over rather than going to
/// the item before.
const RESTART_WITHIN: Duration = Duration::from_secs(3);
/// The most a window opens to for a picture, and in picture in picture.
const WINDOW_ROOM: Size = Size::new(1280.0, 800.0);
const PIP_ROOM: Size = Size::new(400.0, 400.0);
/// The sizes a start window and a player window open at.
const START_WINDOW: Size = Size::new(640.0, 440.0);
const PLAYER_WINDOW: Size = Size::new(960.0, 600.0);
/// How far picture in picture keeps from the screen's corner.
const PIP_MARGIN: f32 = 24.0;

/// How long the files of one drop take to arrive, at most.
const DROP_GATHER: Duration = Duration::from_millis(150);

pub struct Plaa {
    pub(crate) windows: BTreeMap<window::Id, Window>,
    pub(crate) settings: Settings,
    settings_path: Option<PathBuf>,
    pub(crate) settings_error: Option<String>,
    /// The assistant's models, as the file the apps share has them.
    pub(crate) assistant_models: Vec<assistant::AssistantModel>,
    /// A sweep up opens the inspector, as it was open last, not the assistant.
    inspector_last: bool,
    models_path: Option<PathBuf>,
    positions: Positions,
    positions_path: Option<PathBuf>,
    positions_saved: Instant,
    /// The addresses opened lately, which the Open Address dialog offers.
    recent: Recent,
    recent_path: Option<PathBuf>,
    omarchy_dir: Option<PathBuf>,
    pub(crate) omarchy: Option<omarchy::Palette>,
    /// The desktop's, Windows' or macOS's accent color, when it has one.
    pub(crate) system_accent: Option<Color>,
    system_mode: iced::theme::Mode,
    theme: Theme,
    /// Whether the system allows animations (its reduced motion setting).
    pub(crate) system_animations: bool,
    pub(crate) settings_tab: SettingsTab,
    /// How sharing the camera stands in avb-endpointd, as Settings last looked.
    #[cfg(target_os = "linux")]
    pub(crate) sharing: crate::sharing::Sharing,
    /// The microphone picked for Mic Sharing before the daemon has a Mic output to take it.
    #[cfg(target_os = "linux")]
    pub(crate) mic_picked: Option<String>,
    /// Language lists as typed in Settings, applied as they change.
    pub(crate) language_drafts: [String; 2],
    /// Settings' Updates row and the check, download or install it runs.
    pub(crate) updater: scramble_ui::update::Updater,
    /// Whether Update and Restart waits for a recording, as last told to the updater.
    updates_held: bool,
    /// The sound output devices, as they were when Settings last opened.
    pub(crate) audio_devices: Vec<scramble_media::OutputDevice>,
    /// Whether yt-dlp was installed when Settings last opened.
    pub(crate) yt_dlp_found: bool,
    /// How the last try at making plaa the system's default app went. Not
    /// a setting: only the system's own setting changes.
    pub(crate) default_app:
        Option<Result<crate::default_app::Outcome, crate::default_app::Failure>>,
    /// How many of the file types plaa opens now, as last read.
    pub(crate) default_app_status: Option<crate::default_app::Status>,
    /// The encoder each format and size of export would use, once found,
    /// and those being looked for.
    encoders: HashMap<export::Encoding, Option<scramble_media::export::Encoder>>,
    probing: HashSet<export::Encoding>,
    /// What the Export dialog chose last, which it starts with next.
    export_choice: Option<export::Choice>,
    /// The sound input devices, as they were when last looked at.
    pub(crate) input_devices: Vec<scramble_media::record::InputDevice>,
    /// A screen recording whose window closed so as not to be in it.
    hidden: Option<recording::Hidden>,
    /// The screens and windows plaa offers to record, where it lists them,
    /// as when last looked at.
    offers: Vec<crate::recorder::Offered>,
    /// The cameras, as when last looked at.
    pub(crate) cameras: Vec<scramble_media::capture::Camera>,
    /// The page phones send files from, while it is on, or why it couldn't
    /// start; its address as a QR code; whether the firewall keeps phones
    /// out; and what it told last.
    phone: Option<crate::phone::Server>,
    pub(crate) phone_error: Option<String>,
    pub(crate) phone_code: Option<iced::widget::qr_code::Data>,
    pub(crate) phone_blocked: bool,
    pub(crate) phone_status: Option<crate::phone::Status>,
    /// The files the page sent together last: its batch, and the first
    /// one's path, whose window the rest play on to.
    phone_batch: Option<(String, PathBuf)>,
    /// plaa on the AVB network, while Settings name an interface.
    avb: Option<avb_media::Network>,
    /// Why it could not start there.
    pub(crate) avb_error: Option<String>,
    /// avb-endpointd, without which plaa has no AVB, is not installed.
    #[cfg(target_os = "linux")]
    pub(crate) avb_missing: bool,
    /// The talkers and listeners its controller found, and how plaa's own
    /// talker stands.
    pub(crate) avb_snapshot: std::sync::Arc<avb_media::Snapshot>,
    /// The window whose sound plaa's talker sends, and its player's
    /// surface, as a window's player changes when its list moves on.
    avb_feeding: Option<(window::Id, u64)>,
    /// What the windows were last said to show of the network: whether
    /// any lists the talkers and listeners, and the listeners chosen there.
    avb_watched: (bool, Vec<(avb_media::EntityId, u16)>),
    /// The start window whose Connect menu is open.
    start_connect: Option<window::Id>,
    /// The window plaa's input was last connected from, to play the
    /// stream in where it is a start window.
    connect_window: Option<window::Id>,
    /// Windows playing a stream that were paused, which stops listening,
    /// while plaa's input still takes it.
    listen_paused: HashSet<window::Id>,
    /// The talker this computer's video input was last seen connected
    /// to, whose video a window shows.
    video_followed: Option<(avb_media::EntityId, u16)>,
    /// The other side's video a call bound this computer's video input
    /// to, kept until the input lets it go, as the Call input may be let
    /// go first.
    call_video_bound: Option<(avb_media::EntityId, u16)>,
    /// The wired interfaces, as when Settings last opened.
    pub(crate) avb_interfaces: Vec<avb_media::Interface>,
    /// What is kept awake while something plays, and the hold on it when
    /// the system gave one.
    awake: Option<(Awake, Option<awake::Hold>)>,
    /// The window media keys and the desktop's controls act on: the one
    /// last played or used.
    media_window: Option<window::Id>,
    media: Option<crate::media::Service>,
    /// The window last focused, which the menu bar's items and agents'
    /// tools act on.
    focused: Option<window::Id>,
    /// Agents waiting for the user to allow them or their tools.
    agents: agents::Agents,
    /// The renderers to cast to, as last found, and whether a search for
    /// them runs.
    renderers: Option<std::sync::Arc<Vec<plaa_cast::Renderer>>>,
    cast_looking: bool,
    /// The search under way goes on from one in the same menu.
    cast_again: bool,
    /// Counts the casts, to tell a cast's events from an earlier one's.
    next_cast: u64,
    /// The model being added in Settings' Assistant tab.
    pub(crate) model_form: assistant::ModelForm,
    next_surface: u64,
}

pub(crate) struct Window {
    content: Content,
    pub(crate) size: Size,
    scale: f32,
    fullscreen: bool,
    pub(crate) settings_open: bool,
    notice: Option<(String, Instant)>,
    /// The address being typed in the Open Address dialog, while it shows.
    address: Option<String>,
    /// Files dropped on the window, gathering while a drop arrives.
    dropped: Vec<Source>,
    /// In picture in picture: the size to go back to.
    pip: Option<Size>,
    /// In picture in picture: where the window stood before, once known.
    pip_from: Option<iced::Point>,
    /// The height of the window's screen in its pixels, once known.
    screen_lines: Option<u32>,
    /// The Export dialog's choices, while it shows.
    export: Option<export::Choice>,
    /// An export under way from the window.
    exporting: Option<export::Exporting>,
    /// An agent's call working in the window.
    work: Option<tools::Work>,
    /// Closing waits for an answer, as it would lose changes.
    closing: Option<export::Closing>,
    /// The window's Wayland surface, which drops name it by, or its
    /// AppKit view.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    surface: Option<usize>,
    /// The transparent title bar's height on macOS, which plaa's chrome
    /// fills; zero in full screen.
    #[cfg(target_os = "macos")]
    title_bar: f32,
    /// The assistant's chat beside the window, kept while it is closed.
    assistant: Option<assistant::Panel>,
}

enum Content {
    Start,
    Player(Box<PlayerWindow>),
    Recorder(Box<crate::recorder::Recorder>),
}

#[derive(Debug, Clone)]
pub enum Message {
    External(External),
    WindowOpened,
    WindowClosed(window::Id),
    CloseRequested(window::Id),
    Resized(window::Id, Size),
    Rescaled(window::Id, f32),
    PipFrom(window::Id, Option<iced::Point>),
    /// The height of a window's screen in its pixels, if the system says.
    Screen(window::Id, Option<u32>),
    /// A window's Wayland surface or AppKit view, once it shows.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    Surface(window::Id, Option<usize>),
    Focused(window::Id),
    #[cfg(target_os = "macos")]
    TitleBarDoubleClicked(window::Id),
    Key(window::Id, Key, Modifiers),
    Pointer(window::Id, bool),
    FileDropped(window::Id, PathBuf),
    Tick,
    Control(window::Id, Control),
    Perform(window::Id, Action),
    /// The open dialog closed, with the files chosen in it.
    Chosen(window::Id, Result<Vec<PathBuf>, String>),
    AddressChanged(window::Id, String),
    AddressSubmitted(window::Id),
    AddressCancelled(window::Id),
    /// A recent address was chosen in the Open Address dialog.
    AddressChosen(window::Id, String),
    /// A recent address is to be forgotten.
    AddressForgotten(String),
    DismissNotice(window::Id),
    /// What a recording window's controls send.
    Recorder(window::Id, crate::recorder::RecorderControl),
    /// Time for the recording windows' meters to move.
    MeterTick,
    #[cfg(target_os = "android")]
    Answered(window::Id, Action),
    ExportFormat(window::Id, scramble_media::export::Format),
    /// The Export dialog's size: the picture's shorter side, or its own.
    ExportSize(window::Id, Option<u32>),
    /// The Export dialog's format for the sound alone.
    ExportSound(window::Id, scramble_media::export::Sound),
    /// The sound's quality: kb/s, or bits for lossless sound.
    ExportQuality(window::Id, u32),
    ExportDismissed(window::Id),
    /// Export was chosen in the dialog: on to where to save it.
    ExportChosen(window::Id),
    /// Where to export to, or none when the save dialog was cancelled.
    ExportTo(window::Id, Result<Option<PathBuf>, String>),
    ExportStop(window::Id),
    CloseConfirmed(window::Id),
    CloseDismissed(window::Id),
    ScreenshotSaved(window::Id, Result<PathBuf, String>),
    SystemTheme(iced::theme::Mode),
    /// The system's theme as plaa asked for it, which a change can overtake.
    FirstTheme(iced::theme::Mode),
    SystemAccent(Option<(u8, u8, u8)>),
    AnimationsEnabled(Option<bool>),
    Settings(SettingsMessage),
    /// The assistant's models, saved again by plaa or another app.
    Models(Result<Vec<assistant::AssistantModel>, String>),
    /// Nothing to do, as when the portal had no answer.
    Nothing,
    /// What the system shared for a screen recording, if anything.
    #[cfg(target_os = "linux")]
    ScreenShared(
        window::Id,
        Result<Option<crate::screen_share::Shared>, String>,
    ),
    #[cfg(target_os = "android")]
    ScreenShared(window::Id, bool),
    /// The user answered an agent asking to control plaa.
    AgentAnswered(bool),
    /// The user answered a tool call shown over a window.
    RunAnswered(window::Id, bool),
    /// A prompt's buttons take clicks now.
    AgentPromptReady,
    /// A tool's answer, once what it waited on is done.
    ToolAnswer(tools::Answer, Result<tools::Output, crate::control::Error>),
    /// What another file holds, read for a change a tool makes with it.
    ToolFile(
        tools::Answer,
        tools::FileChange,
        std::path::PathBuf,
        Box<Result<scramble_media::MediaInfo, String>>,
    ),
    /// What a window's assistant panel asks for.
    Assistant(window::Id, assistant::PanelMessage),
    ToggleAssistant(window::Id),
    /// A sweep up, or else down, over a phone's window.
    Swept(window::Id, bool),
}

fn window_icon() -> Option<window::Icon> {
    let png = include_bytes!("../../../data/icons/hicolor/64x64/apps/run.plaa.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(&png[..]));
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut pixels).ok()?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return None;
    }
    pixels.truncate(frame.buffer_size());
    window::icon::from_rgba(pixels, frame.width, frame.height).ok()
}

pub(crate) fn can_record_screen() -> bool {
    cfg!(target_os = "android") || !one_window()
}

/// The system can show a picture in a small window over others.
pub(crate) fn can_float() -> bool {
    #[cfg(target_os = "android")]
    return crate::android::can_float();
    #[cfg(target_os = "ios")]
    return crate::pip_ios::can_float();
    #[cfg(not(mobile))]
    !one_window()
}

/// `PLAA_ONE_WINDOW` asks a development build for the phone's one window on a computer.
pub(crate) fn one_window() -> bool {
    static ASKED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        !plaa_store::paths::PRODUCTION && std::env::var_os("PLAA_ONE_WINDOW").is_some()
    });
    cfg!(mobile) || *ASKED
}

const PHONE_MOST: f32 = 600.0;
/// The share of a phone's height the picture keeps above a panel.
const PICTURE_ABOVE: f32 = 0.4;
/// How far down a panel a sweep can start, before its content scrolls instead.
const SWEPT_FROM: f32 = 72.0;

pub(crate) fn phone(width: f32) -> bool {
    one_window() && width < PHONE_MOST
}

impl Window {
    /// A panel is beside the window's content, or under it on a phone.
    fn panel_open(&self) -> bool {
        self.assistant.as_ref().is_some_and(|panel| panel.open)
            || match &self.content {
                Content::Player(player) => player.sheet.is_some() && self.pip.is_none(),
                Content::Recorder(recorder) => recorder.network,
                Content::Start => false,
            }
    }
}

fn resize(id: window::Id, size: Size) -> Task<Message> {
    if one_window() {
        return Task::none();
    }
    window::resize(id, size)
}

impl Plaa {
    /// plaa as it starts, with what it was asked to play. `woken` by the
    /// bus to show a stream connected to this computer, or started in the
    /// background at login on a Mac, it opens no window of its own.
    pub fn boot(
        sources: Vec<Source>,
        omarchy_dir: Option<PathBuf>,
        woken: bool,
    ) -> (Self, Task<Message>) {
        let mut settings_path = settings::default_path();
        let (settings, settings_error) =
            match settings_path.as_deref().map(Settings::load_or_create) {
                Some(Ok(settings)) => (settings, None),
                Some(Err(error)) => {
                    if matches!(error, settings::LoadError::Io(_)) {
                        // What can't be read must not be written over.
                        settings_path = None;
                    }
                    (Settings::default(), Some(error.to_string()))
                }
                None => (Settings::default(), None),
            };
        let key_problems = shortcuts::configure(&settings.keys);
        for problem in &key_problems {
            eprintln!("plaa: {problem}");
        }
        let settings_error =
            settings_error.or_else(|| (!key_problems.is_empty()).then(|| key_problems.join("\n")));
        crate::i18n::set_language(settings.chosen_language());
        let positions_path = positions::default_path();
        let positions = positions_path
            .as_deref()
            .map(Positions::load)
            .unwrap_or_default();
        let recent_path = recent::default_path();
        let recent = recent_path.as_deref().map(Recent::load).unwrap_or_default();
        let language_drafts = [
            settings.audio_languages.join(", "),
            settings.subtitle_languages.join(", "),
        ];
        let mut plaa = Self {
            windows: BTreeMap::new(),
            settings,
            settings_path,
            settings_error,
            assistant_models: Vec::new(),
            inspector_last: false,
            models_path: scramble_ui::assistant::file(plaa_store::paths::PRODUCTION),
            positions,
            positions_path,
            positions_saved: Instant::now(),
            recent,
            recent_path,
            omarchy_dir,
            omarchy: None,
            system_accent: None,
            system_mode: iced::theme::Mode::None,
            theme: Theme::Dark,
            system_animations: true,
            settings_tab: SettingsTab::default(),
            #[cfg(target_os = "linux")]
            sharing: crate::sharing::Sharing::default(),
            #[cfg(target_os = "linux")]
            mic_picked: None,
            language_drafts,
            updater: scramble_ui::update::Updater::new(crate::update::APP),
            updates_held: false,
            audio_devices: Vec::new(),
            yt_dlp_found: false,
            default_app: None,
            default_app_status: None,
            encoders: HashMap::new(),
            probing: HashSet::new(),
            export_choice: None,
            input_devices: Vec::new(),
            hidden: None,
            offers: Vec::new(),
            cameras: Vec::new(),
            phone: None,
            phone_error: None,
            phone_code: None,
            phone_blocked: false,
            phone_status: None,
            phone_batch: None,
            avb: None,
            avb_error: None,
            #[cfg(target_os = "linux")]
            avb_missing: false,
            avb_snapshot: std::sync::Arc::default(),
            avb_feeding: None,
            avb_watched: (false, Vec::new()),
            start_connect: None,
            connect_window: None,
            listen_paused: HashSet::new(),
            video_followed: None,
            call_video_bound: None,
            avb_interfaces: Vec::new(),
            awake: None,
            media_window: None,
            media: crate::media::Service::start("plaa", |command| {
                crate::post(External::Media(command));
            }),
            focused: None,
            agents: agents::Agents::default(),
            renderers: None,
            cast_looking: false,
            cast_again: false,
            next_cast: 0,
            model_form: assistant::ModelForm::default(),
            next_surface: 1,
        };
        let models = plaa.load_models();
        plaa.apply_looks();
        plaa.apply_avb();
        plaa.apply_phone();
        plaa.reload_omarchy();
        #[cfg(target_os = "macos")]
        crate::menu_macos::install();
        let task = if woken && sources.is_empty() {
            Task::none()
        } else {
            plaa.open_sources(sources, None)
        };
        let system = iced::system::theme().map(Message::FirstTheme);
        #[cfg(target_os = "linux")]
        let system = Task::batch([
            system,
            Task::perform(scramble_ui::desktop::color_scheme(), |mode| {
                mode.map_or(Message::Nothing, Message::SystemTheme)
            }),
        ]);
        let motion = Task::perform(
            scramble_ui::desktop::animations_enabled(),
            Message::AnimationsEnabled,
        );
        #[cfg(not(target_os = "android"))]
        let accent = Task::perform(scramble_ui::desktop::accent_color(), Message::SystemAccent);
        #[cfg(target_os = "android")]
        let accent = Task::done(Message::External(External::Accent));
        (
            plaa,
            Task::batch([task, system, motion, accent, models, crate::redraws()]),
        )
    }

    /// Hands the settings that change how components look to scramble-ui.
    pub(crate) fn apply_looks(&self) {
        component::set_floating_bars(self.settings.overlay);
        component::set_floating_transparency(self.settings.overlay_transparency);
        scramble_ui::shape::set_surface(self.settings.corner_radius);
        scramble_ui::motion::set_reduced(!self.settings.animations || !self.system_animations);
    }

    fn reload_omarchy(&mut self) {
        self.omarchy = self.omarchy_dir.as_deref().and_then(omarchy::load);
        self.refresh_theme();
    }

    /// Rebuilds the M3 scheme after a setting, the system mode or the
    /// Omarchy theme changed.
    pub(crate) fn refresh_theme(&mut self) {
        let (seed, dark) = scramble_ui::appearance::choose(scramble_ui::appearance::Inputs {
            appearance: match self.settings.appearance {
                Appearance::System => scramble_ui::appearance::Appearance::System,
                Appearance::Light => scramble_ui::appearance::Appearance::Light,
                Appearance::Dark => scramble_ui::appearance::Appearance::Dark,
            },
            system_accent: self.settings.system_accent,
            omarchy: self.omarchy.as_ref(),
            system_accent_color: self.system_accent,
            system_dark: self.system_mode == iced::theme::Mode::Dark,
            chosen_accent: settings_view::chosen_accent(&self.settings),
        });
        let name = match (&self.omarchy, self.settings.system_accent) {
            (Some(palette), true) => format!("plaa ({})", palette.name),
            _ => "plaa".to_owned(),
        };
        self.theme = scramble_ui::scheme::theme(name, seed, dark);
        self.phone_look();
    }

    pub(crate) fn save_settings(&mut self) {
        if let Some(path) = &self.settings_path
            && let Err(error) = self.settings.save_to(path)
        {
            self.settings_error = Some(error.to_string());
        }
    }

    fn save_positions(&mut self) {
        for window in self.windows.values() {
            if let Content::Player(player) = &window.content {
                remember_position(&mut self.positions, player);
            }
        }
        if let Some(path) = &self.positions_path {
            let _ = self.positions.save(path);
        }
        self.positions_saved = Instant::now();
    }

    /// The start window plaa opened to, when it is the only window, which
    /// gives way to what opens next.
    fn lone_start(&self) -> Option<window::Id> {
        match self.windows.iter().collect::<Vec<_>>().as_slice() {
            [(id, window)] if matches!(window.content, Content::Start) => Some(**id),
            _ => None,
        }
    }

    /// Opens a window per source, going to the window already playing one
    /// where there is one; `into` is a start window the first one's window
    /// takes the place of.
    fn open_sources(&mut self, sources: Vec<Source>, into: Option<window::Id>) -> Task<Message> {
        self.remember_addresses(&sources);
        if sources.is_empty() {
            if into.is_some() {
                return Task::none();
            }
            return self.open_window(None);
        }
        let sources: Vec<Source> = sources.into_iter().map(canonical).collect();
        // A file playing already: its window comes forward.
        if let [source] = sources.as_slice()
            && let Some(id) = self.window_playing(source)
        {
            return window::gain_focus(id);
        }
        let Some(list) = self.playlist_for(sources) else {
            return Task::none();
        };
        if one_window()
            && let Some(id) = self.windows.keys().next().copied()
            && self.ask_before_closing(id, export::Closing::Window)
        {
            return Task::none();
        }
        let into = into.filter(|id| {
            self.windows
                .get(id)
                .is_some_and(|window| matches!(window.content, Content::Start))
        });
        match into {
            Some(id) => self.play_from(id, list),
            None => self.open_window(Some(list)),
        }
    }

    /// Plays what was dropped on a window on Wayland: its files, or the
    /// addresses of streams, as one list.
    #[cfg(target_os = "linux")]
    fn dragged(&mut self, event: smithay_clipboard::dnd::DragEvent) -> Task<Message> {
        use smithay_clipboard::dnd::{DragEvent, URI_LIST_MIME, parse_uri_list};
        let DragEvent::Dropped {
            surface,
            mime,
            data,
            ..
        } = event
        else {
            return Task::none();
        };
        let Some(id) = self
            .windows
            .iter()
            .find_map(|(id, window)| (window.surface == Some(surface)).then_some(*id))
        else {
            return Task::none();
        };
        if mime != URI_LIST_MIME {
            return Task::none();
        }
        let sources: Vec<Source> = parse_uri_list(&String::from_utf8_lossy(&data))
            .iter()
            .map(|uri| match crate::dialog::file_uri_to_path(uri) {
                Some(path) => canonical(Source::File(path)),
                None => Source::parse(uri),
            })
            .collect();
        self.remember_addresses(&sources);
        match self.playlist_for(sources) {
            Some(list) => self.play_from(id, list),
            None => window::gain_focus(id),
        }
    }

    /// Puts the addresses among `sources` first among the recent ones.
    fn remember_addresses(&mut self, sources: &[Source]) {
        let mut changed = false;
        for source in sources.iter().rev() {
            if let Source::Url(url) = source {
                self.recent.add(url);
                changed = true;
            }
        }
        if changed {
            self.save_recent();
        }
    }

    /// Names a recent address, once what it is called is known.
    fn name_address(&mut self, source: &Source, title: Option<&str>) {
        if let (Source::Url(url), Some(title)) = (source, title)
            && title != url
            && self.recent.name(url, title)
        {
            self.save_recent();
        }
    }

    fn save_recent(&self) {
        if let Some(path) = &self.recent_path
            && let Err(error) = self.recent.save(path)
        {
            eprintln!("plaa: keeping recent addresses: {error}");
        }
    }

    /// The list `sources` make together: list files' entries in their
    /// place, or for one file alone, the files in its folder when Settings
    /// asks for them.
    fn playlist_for(&self, sources: Vec<Source>) -> Option<Playlist> {
        let items: Vec<Source> = playlist::expand(sources)
            .into_iter()
            .map(canonical)
            .collect();
        if self.settings.folder_playlists
            && let [Source::File(path)] = items.as_slice()
            && let Some((files, at)) = playlist::folder(path)
        {
            return Playlist::new(files.into_iter().map(Source::File).collect(), at);
        }
        Playlist::new(items, 0)
    }

    /// The system moves the picture over other apps, and says so with `External::Floating`.
    fn float_picture(&mut self, _id: window::Id, _aspect: f32) {
        #[cfg(target_os = "android")]
        crate::android::float(_aspect);
        #[cfg(target_os = "ios")]
        if let Some(player) = self.player_mut(_id) {
            crate::pip_ios::float(&player.player, player.transform());
        }
    }

    /// Shrinks a video's window to a corner and keeps it over others, or
    /// brings it back. Wayland lets apps do neither of the last two: there
    /// it only shrinks, and a compositor rule can pin it.
    fn toggle_pip(&mut self, id: window::Id) -> Task<Message> {
        let overlay = self.settings.overlay;
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        if let Some(size) = window.pip.take() {
            let back = window.pip_from.take().map(|at| window::move_to(id, at));
            return Task::batch(
                [
                    window::set_level(id, window::Level::Normal),
                    window::resize(id, size),
                ]
                .into_iter()
                .chain(back),
            );
        }
        let Some(video) = window.player().and_then(|player| {
            let track = player.picture()?;
            let turns = player.transform().after_turns(track.quarter_turns).turns;
            Some((track.width, track.height, track.aspect, turns))
        }) else {
            return Task::none();
        };
        if one_window() {
            let (width, height, aspect, turns) = video;
            if let Some((width, height)) = shown_size(width, height, aspect, turns) {
                self.float_picture(id, width / height);
            }
            return Task::none();
        }
        window.pip = Some(window.size);
        let (leave_fullscreen, place) = if window.fullscreen {
            (self.set_fullscreen(id, false), Task::done(None))
        } else {
            (Task::none(), window::position(id))
        };
        let (width, height, aspect, turns) = video;
        let size = fitted_window(width, height, aspect, turns, overlay, PIP_ROOM);
        let to_corner = move |from: Option<iced::Point>| {
            let corner = window::monitor_size(id).then(move |monitor| match monitor {
                Some(monitor) => window::move_to(
                    id,
                    iced::Point::new(
                        monitor.width - size.width - PIP_MARGIN,
                        monitor.height - size.height - 2.0 * PIP_MARGIN,
                    ),
                ),
                None => Task::none(),
            });
            Task::batch([
                Task::done(Message::PipFrom(id, from)),
                window::set_level(id, window::Level::AlwaysOnTop),
                window::resize(id, size),
                corner,
            ])
        };
        Task::batch([leave_fullscreen, place.then(to_corner)])
    }

    /// Plays item `index` of window `id`'s list.
    fn play_item(&mut self, id: window::Id, index: usize) -> Task<Message> {
        let Some(player) = self.player_mut(id) else {
            return Task::none();
        };
        let mut list = player.playlist.clone();
        if list.select(index) {
            self.play_in(id, list, true);
        }
        Task::none()
    }

    fn next(&mut self, id: window::Id) -> Task<Message> {
        match self
            .player_mut(id)
            .and_then(|player| player.playlist.next())
        {
            Some(next) => self.play_item(id, next),
            None => Task::none(),
        }
    }

    /// The previous item, or the start of this one once it has played a
    /// few seconds.
    fn previous(&mut self, id: window::Id) -> Task<Message> {
        let Some(player) = self.player_mut(id) else {
            return Task::none();
        };
        match player.playlist.previous() {
            Some(previous) if player.player.position() < RESTART_WITHIN => {
                self.play_item(id, previous)
            }
            _ => {
                player.player.seek(Duration::ZERO, true);
                Task::none()
            }
        }
    }

    fn window_playing(&self, source: &Source) -> Option<window::Id> {
        self.windows
            .iter()
            .find_map(|(id, window)| match &window.content {
                Content::Player(player) if player.source() == source => Some(*id),
                _ => None,
            })
    }

    fn open_window(&mut self, list: Option<Playlist>) -> Task<Message> {
        let size = match list {
            None => START_WINDOW,
            Some(_) => PLAYER_WINDOW,
        };
        let (id, task) = self.new_window(size);
        if let Some(list) = list {
            self.play_in(id, list, false);
        }
        task
    }

    /// Plays `list` in window `id`, or, where `id` shows the start view,
    /// in a window of its own that takes the start window's place, as
    /// triib and prev open what they show at its own size rather than
    /// resize a window to it.
    fn play_from(&mut self, id: window::Id, list: Playlist) -> Task<Message> {
        let start = self
            .windows
            .get(&id)
            .is_some_and(|window| matches!(window.content, Content::Start));
        if !start {
            self.play_in(id, list, false);
            return window::gain_focus(id);
        }
        let (opened, task) = self.new_window(PLAYER_WINDOW);
        self.play_in(opened, list, false);
        let close = self.close_replaced(id, opened);
        Task::batch([task, close, window::gain_focus(opened)])
    }

    fn put_away(&mut self, id: window::Id, content: Content) {
        match content {
            Content::Player(player) => {
                remember_position(&mut self.positions, &player);
                if let Some(path) = &self.positions_path {
                    let _ = self.positions.save(path);
                }
            }
            Content::Recorder(recorder) if recorder.hiding => self.hide_recording(id, recorder),
            Content::Start | Content::Recorder(_) => {}
        }
    }

    fn back_to_start(&mut self, id: window::Id) -> bool {
        let Some(window) = self.windows.get_mut(&id) else {
            return false;
        };
        let content = std::mem::replace(&mut window.content, Content::Start);
        if matches!(content, Content::Start) {
            return false;
        }
        window.export = None;
        window.closing = None;
        window.work = None;
        window.assistant = None;
        self.avb_window_closed(id);
        self.agents_window_gone(id);
        self.put_away(id, content);
        true
    }

    fn close_window(&mut self, id: window::Id) -> Task<Message> {
        if one_window() && self.back_to_start(id) {
            return Task::none();
        }
        window::close(id)
    }

    fn close_replaced(&mut self, id: window::Id, opened: window::Id) -> Task<Message> {
        if id == opened {
            return Task::none();
        }
        window::close(id)
    }

    /// Where plaa has one window, that one shows the start view instead.
    fn new_window(&mut self, size: Size) -> (window::Id, Task<Message>) {
        if one_window()
            && let Some(id) = self.windows.keys().next().copied()
        {
            self.back_to_start(id);
            return (id, Task::none());
        }
        let (id, opened) = window::open(window::Settings {
            size,
            min_size: Some(Size::new(360.0, 240.0)),
            platform_specific: platform_settings(),
            exit_on_close_request: false,
            icon: window_icon(),
            ..window::Settings::default()
        });
        self.windows.insert(
            id,
            Window {
                content: Content::Start,
                size,
                scale: 1.0,
                fullscreen: false,
                settings_open: false,
                notice: None,
                address: None,
                dropped: Vec::new(),
                pip: None,
                pip_from: None,
                screen_lines: None,
                export: None,
                exporting: None,
                work: None,
                closing: None,
                assistant: None,
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                surface: None,
                #[cfg(target_os = "macos")]
                title_bar: 0.0,
            },
        );
        let task = opened.then(move |_| {
            Task::batch([
                Task::done(Message::WindowOpened),
                window::scale_factor(id).map(move |scale| Message::Rescaled(id, scale)),
                screen_lines(id),
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                window::run(id, window_surface).map(move |surface| Message::Surface(id, surface)),
            ])
        });
        (id, task)
    }

    /// Plays `list`'s current item in window `id`, in place of what it
    /// showed. Moving on through a list keeps the window's size and modes.
    fn play_in(&mut self, id: window::Id, list: Playlist, moving_on: bool) {
        let start = self
            .settings
            .resume
            .then(|| self.positions.get(&position_key(list.source())))
            .flatten();
        let lines = self.windows.get(&id).and_then(|window| window.screen_lines);
        self.open_player(
            id,
            list,
            Opening {
                quality: self.quality(lines),
                page: None,
                start,
                paused: false,
                moving_on,
            },
        );
    }

    /// Opens window `id`'s web page again in `quality`, where it was, as
    /// it was, playing or paused.
    fn reopen(&mut self, id: window::Id, quality: Quality) {
        let Some(player) = self.player_mut(id) else {
            return;
        };
        let Some(page) = player.page.clone() else {
            return;
        };
        let opening = Opening {
            quality,
            page: Some(page),
            start: Some(player.player.position()),
            paused: player.status.paused,
            moving_on: true,
        };
        let (list, ab_loop, zoom) = (player.playlist.clone(), player.ab_loop, player.zoom);
        self.open_player(id, list, opening);
        if let Some(player) = self.player_mut(id) {
            player.ab_loop = ab_loop;
            player.zoom = zoom;
            if let Some((from, Some(to))) = ab_loop {
                player.player.set_ab_loop(Some((
                    Duration::from_secs_f64(from),
                    Duration::from_secs_f64(to),
                )));
            }
        }
    }

    /// Starts a player for `list`'s current item in window `id`.
    fn open_player(&mut self, id: window::Id, list: Playlist, opening: Opening) {
        self.media_window = Some(id);
        // A stream plaa listens to plays from the network's side, and the
        // video of one it watches comes from there.
        let watched = match list.source() {
            scramble_media::Source::Live { id, .. } => crate::network::video_talker_of(id),
            _ => None,
        };
        let live = list
            .source()
            .is_live()
            .then_some(())
            .filter(|()| watched.is_none())
            .and_then(|()| self.avb.as_ref().map(avb_media::Network::listened))
            .map(|listened| {
                scramble_media::LiveSound(std::sync::Arc::new(move |rate| listened.open(rate)))
            });
        let live_video = watched
            .zip(self.avb.as_ref())
            .map(|(talker, network)| avb::live_pictures(network.watch_video(talker), || {}));
        let options = Options {
            live,
            live_video,
            hardware: self.settings.hardware_decoding,
            volume: self.settings.volume,
            muted: self.settings.muted,
            start: opening.start,
            paused: opening.paused,
            audio_languages: self.settings.audio_languages.clone(),
            subtitle_languages: self.settings.subtitle_languages.clone(),
            audio_device: self.settings.audio_device.clone(),
            quality: opening.quality,
            web: self.settings.web_pages && !plaa_store::paths::APP_STORE,
            page: opening.page.clone(),
            live_wake: None,
        };
        let player = Player::open(list.source().clone(), options, move |event| {
            crate::post(External::Player(id, event));
        });
        let surface = self.next_surface;
        self.next_surface += 1;
        if let Some(window) = self.windows.get_mut(&id) {
            let mut playing = PlayerWindow::new(
                std::sync::Arc::new(player),
                list,
                surface,
                self.settings.volume,
                self.settings.muted,
            );
            playing.fit_window = !opening.moving_on;
            playing.quality = opening.quality;
            playing.visualizer = self.settings.visualizer;
            playing.page = opening.page;
            // A GIF opened alone loops, as GIFs are made to.
            playing.looping =
                !playing.playlist.is_list() && crate::playlist::is_gif(playing.source());
            if let Content::Player(previous) = &window.content {
                remember_position(&mut self.positions, previous);
                if opening.moving_on {
                    playing.looping = previous.looping;
                    playing.sheet = previous.sheet;
                }
            }
            window.content = Content::Player(Box::new(playing));
        }
    }

    /// The quality to ask for: Settings' choice; the automatic one is the
    /// height of the window's screen, `lines` tall when known.
    fn quality(&self, lines: Option<u32>) -> Quality {
        match self.settings.stream_quality {
            StreamQuality::Best => Quality::Best,
            StreamQuality::AtMost(lines) => Quality::AtMost(lines),
            StreamQuality::Auto => Quality::AtMost(lines.unwrap_or(1080).max(360)),
        }
    }

    fn player_mut(&mut self, id: window::Id) -> Option<&mut PlayerWindow> {
        match &mut self.windows.get_mut(&id)?.content {
            Content::Player(player) => Some(player),
            Content::Start | Content::Recorder(_) => None,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.handle(message);
        self.keep_awake();
        #[cfg(target_os = "ios")]
        crate::pip_ios::follow(self.windows.values().find_map(|window| {
            let player = window.player()?;
            Some((&player.player, player.transform()))
        }));
        #[cfg(mobile)]
        self.dress_screen();
        self.hold_updates();
        self.tell_desktop();
        self.watch_avb();
        task
    }

    /// Whether a recording runs, in a window or hidden; with `saving`, also one still saving.
    fn recording(&self, saving: bool) -> bool {
        self.hidden.is_some()
            || self.windows.values().any(|window| {
                matches!(&window.content, Content::Recorder(recorder)
                    if recorder.is_recording() || (saving && recorder.saving))
            })
    }

    /// Keeps Update and Restart from quitting plaa while a recording runs or saves.
    fn hold_updates(&mut self) {
        let held = self.recording(true);
        if held != self.updates_held {
            self.updates_held = held;
            self.updater
                .hold(held.then(|| crate::fl!("settings-update-held")));
        }
    }

    /// The window media keys act on: the one last played or used, or any
    /// that plays.
    fn media_window(&self) -> Option<window::Id> {
        self.media_window
            .filter(|id| {
                self.windows
                    .get(id)
                    .is_some_and(|window| window.player().is_some())
            })
            .or_else(|| {
                self.windows
                    .iter()
                    .find_map(|(id, window)| window.player().map(|_| *id))
            })
    }

    /// Tells the system what the media window plays.
    fn tell_desktop(&self) {
        use crate::media::{NowPlaying, Playback};
        let Some(service) = &self.media else {
            return;
        };
        let now = self
            .media_window()
            .and_then(|id| self.windows.get(&id)?.player())
            .map(|player| {
                let info = player.info.as_deref();
                let status = &player.status;
                NowPlaying {
                    playback: if status.ended {
                        Playback::Stopped
                    } else if status.paused {
                        Playback::Paused
                    } else {
                        Playback::Playing
                    },
                    track: player.surface,
                    title: player.title(),
                    artist: info.and_then(|info| info.artist.clone()),
                    album: info.and_then(|info| info.album.clone()),
                    length: status.duration,
                    #[cfg(target_os = "linux")]
                    url: match player.source() {
                        Source::File(path) => Some(crate::mpris::file_uri(path)),
                        Source::Url(url) => Some(url.clone()),
                        Source::Live { .. } => None,
                    },
                    art: player.art.clone(),
                    position: status.position,
                    rate: status.speed,
                    can_previous: player.playlist.is_list(),
                    can_next: player.playlist.next().is_some(),
                    can_seek: info.is_some_and(|info| info.seekable),
                }
            })
            .unwrap_or_default();
        service.update(now);
    }

    /// Does what media keys or the system asked of the media window.
    fn media(&mut self, command: crate::media::Command) -> Task<Message> {
        use crate::media::Command;
        let Some(id) = self.media_window() else {
            return Task::none();
        };
        // A window that casts plays on the renderer.
        if let Some(playing) = self
            .player_mut(id)
            .and_then(|player| player.casting.as_ref())
            .map(Casting::playing)
        {
            let control = match command {
                Command::PlayPause => Some(Control::TogglePlay),
                Command::Play if !playing => Some(Control::TogglePlay),
                Command::Pause if playing => Some(Control::TogglePlay),
                Command::Stop => Some(Control::StopCasting),
                Command::SeekBy(seconds) => Some(Control::SkipBy(seconds)),
                Command::SeekTo(seconds) => Some(Control::SeekTo(seconds)),
                _ => None,
            };
            if let Some(control) = control {
                return self.control(id, control);
            }
        }
        match command {
            Command::Next => return self.next(id),
            Command::Previous => return self.previous(id),
            #[cfg(target_os = "linux")]
            Command::Raise => return window::gain_focus(id),
            #[cfg(target_os = "linux")]
            Command::Quit => return self.perform(id, Action::Quit),
            Command::SeekTo(seconds) => return self.control(id, Control::SeekTo(seconds)),
            _ => {}
        }
        if let Some(player) = self.player_mut(id) {
            match command {
                Command::PlayPause => player.player.toggle(),
                Command::Play => player.player.play(),
                Command::Pause => player.player.pause(),
                Command::Stop => {
                    player.player.pause();
                    player.player.seek(Duration::ZERO, true);
                }
                Command::SeekBy(seconds) => player.player.seek_by(seconds),
                _ => {}
            }
            player.refresh();
        }
        Task::none()
    }

    #[cfg(mobile)]
    fn dress_screen(&self) {
        let Some(window) = self.windows.values().next() else {
            return;
        };
        let player = window.player().filter(|player| player.fills_window());
        let wide = player.and_then(|player| {
            let track = player.picture()?;
            let turns = player.transform().after_turns(track.quarter_turns).turns;
            let aspect = if turns % 2 == 1 {
                1.0 / track.aspect
            } else {
                track.aspect
            };
            Some(aspect > 1.0)
        });
        crate::safe_area::dress_screen(crate::safe_area::Screen {
            full: window.fullscreen,
            sideways: window.fullscreen && wide == Some(true),
            // Docked, the bars are behind the clock, not the picture.
            dark: (player.is_some() && component::floating_bars_enabled())
                || self.theme.extended_palette().is_dark,
        });
    }

    /// Keeps the screen on while video or the prism plays, and the computer
    /// from sleeping while sound does; lets go once nothing plays.
    fn keep_awake(&mut self) {
        let playing = |video: bool| {
            self.windows.values().any(|window| {
                window.player().is_some_and(|player| {
                    !player.status.paused && !player.status.ended && player.fills_window() == video
                })
            })
        };
        let recording = self.recording(false);
        // iOS would stop plaa from serving the file to the TV once the screen is off.
        let casting = cfg!(target_os = "ios")
            && self.windows.values().any(|window| {
                window
                    .player()
                    .and_then(|player| player.casting.as_ref())
                    .is_some_and(|casting| casting.playing())
            });
        let wanted = if playing(true) || casting {
            Some(Awake::Screen)
        } else if playing(false) || recording {
            Some(Awake::Computer)
        } else {
            None
        };
        if self.awake.as_ref().map(|(kind, _)| *kind) == wanted {
            return;
        }
        // Tried once for each change, held or not, so a system without the
        // services is not asked again on every message.
        self.awake = wanted.map(|kind| (kind, awake::hold(kind)));
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::External(External::OpenSources(sources)) => {
                // Opening plaa again stops a recording that hides: its
                // window shows once it is saved.
                if self.stop_hidden() && sources.is_empty() {
                    return Task::none();
                }
                let start = self.lone_start();
                self.open_sources(sources, start)
            }
            Message::External(External::Phone(event)) => self.phone_event(event),
            Message::External(External::StopHidden) => {
                self.stop_hidden();
                Task::none()
            }
            Message::External(External::OmarchyThemeChanged) => {
                self.reload_omarchy();
                Task::none()
            }
            Message::External(External::Player(id, event)) => self.player_event(id, event),
            Message::WindowOpened => Task::none(),
            Message::WindowClosed(id) => {
                self.avb_window_closed(id);
                self.agents_window_gone(id);
                if let Some(window) = self.windows.remove(&id) {
                    self.put_away(id, window.content);
                }
                if self.windows.is_empty() && self.hidden.is_none() {
                    return exit();
                }
                Task::none()
            }
            Message::CloseRequested(id) => {
                if self.ask_before_closing(id, export::Closing::Window) {
                    Task::none()
                } else {
                    self.close_window(id)
                }
            }
            Message::External(External::Work(id, share)) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    match share {
                        Some(share) => {
                            if let Some(work) = &mut window.work {
                                work.set_share(share);
                            }
                        }
                        None => window.work = None,
                    }
                }
                Task::none()
            }
            Message::External(External::Export(id, event)) => {
                self.export_event(id, event);
                Task::none()
            }
            Message::External(External::Encoder(encoding, found)) => {
                self.probing.remove(&encoding);
                self.encoders.insert(encoding, found);
                Task::none()
            }
            #[cfg(target_os = "android")]
            Message::Answered(id, Action::RecordCamera) => self.show_camera_recorder(id),
            #[cfg(target_os = "android")]
            Message::Answered(id, Action::RecordScreen) => self.share_screen(id),
            #[cfg(target_os = "android")]
            Message::Answered(id, _) => self.open_sound_recorder(id),
            Message::ExportFormat(id, format) => {
                self.choose_format(id, format);
                self.find_encoder(id);
                Task::none()
            }
            Message::ExportSize(id, lines) => {
                if let Some(choice) = self
                    .windows
                    .get_mut(&id)
                    .and_then(|window| window.export.as_mut())
                {
                    choice.lines = lines;
                }
                self.find_encoder(id);
                Task::none()
            }
            Message::ExportSound(id, sound) => {
                self.choose_sound(id, sound);
                Task::none()
            }
            Message::ExportQuality(id, quality) => {
                if let Some(choice) = self
                    .windows
                    .get_mut(&id)
                    .and_then(|window| window.export.as_mut())
                {
                    choice.quality = quality;
                }
                Task::none()
            }
            Message::ExportDismissed(id) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.export = None;
                }
                Task::none()
            }
            Message::ExportChosen(id) => self.choose_export_file(id),
            Message::ExportTo(id, result) => {
                match result {
                    Ok(Some(destination)) => self.start_export(id, destination),
                    // Cancelled: back to the dialog.
                    Ok(None) => {}
                    Err(error) => {
                        self.notify(id, crate::fl!("notice-dialog-failed", error = error));
                    }
                }
                Task::none()
            }
            Message::ExportStop(id) => {
                self.stop_export(id);
                Task::none()
            }
            Message::CloseConfirmed(id) => self.confirm_close(id),
            Message::CloseDismissed(id) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.closing = None;
                }
                Task::none()
            }
            Message::Resized(id, size) => {
                // A window shows on its screen only once it has a size, so
                // the screen may only now be known.
                let screen = match self.windows.get(&id) {
                    Some(window) if window.screen_lines.is_none() => screen_lines(id),
                    _ => Task::none(),
                };
                if let Some(window) = self.windows.get_mut(&id) {
                    window.size = size;
                    // Entering or leaving full screen resizes the window,
                    // and the bar leaves or comes back.
                    #[cfg(target_os = "macos")]
                    {
                        window.title_bar =
                            crate::title_bar_macos::height(window.surface.unwrap_or(0));
                    }
                }
                screen
            }
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            Message::Surface(id, surface) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.surface = surface;
                    #[cfg(target_os = "macos")]
                    {
                        window.title_bar = crate::title_bar_macos::height(surface.unwrap_or(0));
                    }
                }
                Task::none()
            }
            Message::Focused(id) => {
                self.focused = Some(id);
                // Back from the system's own settings, where the default
                // app may have changed.
                if self
                    .windows
                    .get(&id)
                    .is_some_and(|window| window.settings_open)
                {
                    crate::settings_view::refresh_default_app_status()
                } else {
                    Task::none()
                }
            }
            Message::External(External::Control(call)) => self.control_call(call),
            Message::Assistant(id, message) => self.panel_update(id, message),
            // A recording window narrows again as its panel closes.
            Message::ToggleAssistant(id)
                if self
                    .windows
                    .get(&id)
                    .is_some_and(|window| matches!(window.content, Content::Recorder(_))) =>
            {
                self.recorder_control(
                    id,
                    crate::recorder::RecorderControl::Window(Control::ToggleAssistant),
                )
            }
            Message::ToggleAssistant(id) => self.toggle_assistant(id),
            Message::Swept(id, up) => self.swept(id, up),
            Message::External(External::Assistant(id, heard)) => self.panel_heard(id, heard),
            Message::External(External::CastFound(found)) => {
                self.renderers_found(found);
                Task::none()
            }
            Message::External(External::Cast(id, generation, event)) => {
                self.cast_event(id, generation, event)
            }
            Message::AgentAnswered(allow) => self.agent_answered(allow),
            Message::RunAnswered(id, allow) => self.run_answered(id, allow),
            Message::AgentPromptReady => Task::none(),
            Message::ToolAnswer(answer, result) => {
                answer.send(result);
                Task::none()
            }
            Message::ToolFile(answer, change, path, info) => {
                self.file_change(answer, change, path, *info)
            }
            #[cfg(target_os = "macos")]
            Message::TitleBarDoubleClicked(id) => {
                if let Some(view) = self.windows.get(&id).and_then(|window| window.surface) {
                    crate::title_bar_macos::double_clicked(view);
                }
                Task::none()
            }
            #[cfg(target_os = "macos")]
            Message::External(External::Menu(action)) => {
                let target = self
                    .focused
                    .filter(|id| self.windows.contains_key(id))
                    .or_else(|| self.windows.keys().next().copied());
                match (target, action) {
                    (Some(id), action) => self.perform(id, action),
                    (None, Action::Quit) => exit(),
                    (
                        None,
                        Action::Settings
                        | Action::Open
                        | Action::OpenLibrary
                        | Action::OpenAddress
                        | Action::RecordSound
                        | Action::RecordScreen
                        | Action::RecordCamera,
                    ) => {
                        let (id, opened) = self.new_window(START_WINDOW);
                        // A file dialog asked for before its window is up never shows.
                        let then = self.perform(id, action);
                        opened.chain(then)
                    }
                    (None, _) => Task::none(),
                }
            }
            #[cfg(target_os = "linux")]
            Message::External(External::Drag(event)) => self.dragged(event),
            Message::PipFrom(id, from) => {
                if let Some(window) = self.windows.get_mut(&id)
                    && window.pip.is_some()
                {
                    window.pip_from = from;
                }
                Task::none()
            }
            Message::Rescaled(id, scale) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.scale = scale;
                }
                // Sliding bars and sheets step by whole pixels of it.
                scramble_ui::motion::set_scale_factor(scale);
                Task::none()
            }
            Message::Screen(id, lines) => {
                let quality = self.quality(lines);
                if let Some(window) = self.windows.get_mut(&id) {
                    window.screen_lines = lines;
                    // A player still opening chooses for this screen.
                    if let Content::Player(player) = &mut window.content
                        && player.info.is_none()
                        && player.quality != quality
                        && self.settings.stream_quality == StreamQuality::Auto
                    {
                        player.quality = quality;
                        player.player.prefer(quality);
                    }
                }
                Task::none()
            }
            Message::Key(id, key, modifiers) => self.key(id, key, modifiers),
            Message::Pointer(id, inside) => {
                let delay = self.settings.overlay_delay();
                if let Some(player) = self.player_mut(id) {
                    player.pointer_inside = inside || cfg!(mobile);
                    if inside {
                        player.activity.touch();
                    }
                    player.refresh_overlay(delay);
                }
                Task::none()
            }
            Message::FileDropped(id, path) => {
                // A drop of several files arrives a file at a time; they
                // play as one list once the last has come.
                if let Some(window) = self.windows.get_mut(&id) {
                    if window.dropped.is_empty() {
                        std::thread::spawn(move || {
                            std::thread::sleep(DROP_GATHER);
                            crate::post(External::DropsGathered(id));
                        });
                    }
                    window.dropped.push(Source::File(path));
                }
                Task::none()
            }
            Message::External(External::Waveform(id, shape)) => {
                if let Some(player) = self.player_mut(id) {
                    player.shape = Some(shape);
                }
                Task::none()
            }
            Message::External(External::Avb) => {
                self.avb_changed();
                let listening = self.follow_listening();
                Task::batch([listening, self.follow_watching()])
            }
            #[cfg(target_os = "linux")]
            Message::External(External::Sharing) => {
                self.look_at_sharing();
                Task::none()
            }
            #[cfg(unix)]
            Message::External(External::Terminate) => self.quit(),
            #[cfg(mobile)]
            Message::External(External::Leaving) => {
                self.save_positions();
                Task::none()
            }
            #[cfg(mobile)]
            Message::External(External::Floating { floating, closed }) => {
                for window in self.windows.values_mut() {
                    window.pip = floating.then_some(window.size);
                    if closed && let Content::Player(player) = &window.content {
                        player.player.pause();
                    }
                }
                Task::none()
            }
            #[cfg(target_os = "linux")]
            Message::External(External::Activate) => match self.windows.keys().last() {
                Some(id) => window::gain_focus(*id),
                None => self.open_window(None),
            },
            #[cfg(target_os = "android")]
            Message::External(External::Accent) => {
                self.handle(Message::SystemAccent(crate::android::accent_color()))
            }
            #[cfg(target_os = "macos")]
            Message::External(External::Reopen) => match self.windows.keys().last() {
                Some(id) => Task::batch([window::minimize(*id, false), window::gain_focus(*id)]),
                None => self.handle(Message::External(External::OpenSources(Vec::new()))),
            },
            Message::External(External::WokenIdle) => {
                if self.windows.is_empty() && self.hidden.is_none() {
                    return exit();
                }
                Task::none()
            }
            Message::External(External::Thumbnail(id, file, thumbnail)) => {
                if let Some(player) = self.player_mut(id) {
                    if thumbnail.strip {
                        player.add_still(file, thumbnail.asked, thumbnail.picture);
                    } else {
                        let picture = (*thumbnail.picture).clone().transformed(player.transform());
                        let aspect = picture.width as f32 / picture.height.max(1) as f32;
                        player.thumbnail = Some((
                            image::Handle::from_rgba(picture.width, picture.height, picture.rgba),
                            aspect,
                        ));
                    }
                }
                Task::none()
            }
            Message::External(External::Media(command)) => self.media(command),
            Message::External(External::DropsGathered(id)) => {
                let Some(window) = self.windows.get_mut(&id) else {
                    return Task::none();
                };
                let dropped = std::mem::take(&mut window.dropped);
                let sources = dropped.into_iter().map(canonical).collect();
                match self.playlist_for(sources) {
                    Some(list) => self.play_from(id, list),
                    None => Task::none(),
                }
            }
            Message::Tick => {
                self.tick();
                Task::none()
            }
            Message::Control(id, control) => self.control(id, control),
            Message::Perform(id, action) => self.perform(id, action),
            Message::Chosen(id, result) => match result {
                Ok(paths) => {
                    let sources = paths.into_iter().map(Source::File).collect();
                    self.open_sources(sources, Some(id))
                }
                Err(error) => {
                    self.notify(id, crate::fl!("notice-dialog-failed", error = error));
                    Task::none()
                }
            },
            Message::AddressChanged(id, text) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.address = Some(text);
                }
                Task::none()
            }
            Message::AddressSubmitted(id) => {
                let Some(text) = self
                    .windows
                    .get_mut(&id)
                    .and_then(|window| window.address.take())
                else {
                    return Task::none();
                };
                let text = text.trim();
                if text.is_empty() {
                    return Task::none();
                }
                // Into this window when it shows nothing yet.
                self.open_sources(vec![Source::parse(text)], Some(id))
            }
            Message::AddressCancelled(id) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.address = None;
                }
                Task::none()
            }
            Message::AddressChosen(id, url) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.address = None;
                }
                self.open_sources(vec![Source::parse(&url)], Some(id))
            }
            Message::AddressForgotten(url) => {
                self.recent.remove(&url);
                self.save_recent();
                Task::none()
            }
            Message::Recorder(id, control) => self.recorder_control(id, control),
            #[cfg(any(target_os = "linux", target_os = "android"))]
            Message::ScreenShared(id, result) => self.screen_shared(id, result),
            Message::MeterTick => {
                let gain = self.gain();
                let device = self.settings.microphone.as_deref();
                for window in self.windows.values_mut() {
                    if let Content::Recorder(recorder) = &mut window.content {
                        if recorder.open_again(device)
                            && let Some(microphone) = recorder.microphone()
                        {
                            microphone.set_gain(gain);
                            microphone.set_leveled(self.settings.level_automatically);
                            self.input_devices = scramble_media::record::input_devices();
                        }
                        recorder.tick();
                    }
                }
                if let Some(recorder) = self.hidden_recorder() {
                    recorder.tick();
                }
                Task::none()
            }
            Message::External(External::Recorded(id, event)) => self.recorded(id, event),
            Message::DismissNotice(id) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.notice = None;
                }
                Task::none()
            }
            Message::ScreenshotSaved(id, result) => {
                let notice = match result {
                    Ok(path) => crate::fl!(
                        "notice-screenshot-saved",
                        name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    ),
                    Err(error) => crate::fl!("notice-screenshot-failed", error = error),
                };
                self.notify(id, notice);
                Task::none()
            }
            Message::SystemTheme(mode) => {
                self.system_mode = mode;
                self.refresh_theme();
                Task::none()
            }
            Message::FirstTheme(mode) => {
                if self.system_mode == iced::theme::Mode::None {
                    self.system_mode = mode;
                    self.refresh_theme();
                }
                Task::none()
            }
            Message::SystemAccent(accent) => {
                self.system_accent =
                    accent.map(|(red, green, blue)| Color::from_rgb8(red, green, blue));
                self.refresh_theme();
                Task::none()
            }
            Message::AnimationsEnabled(enabled) => {
                self.system_animations = enabled.unwrap_or(true);
                self.apply_looks();
                Task::none()
            }
            Message::Settings(message) => self.settings_update(message),
            Message::Models(models) => {
                self.models_loaded(models);
                Task::none()
            }
            Message::Nothing => Task::none(),
        }
    }

    fn notify(&mut self, id: window::Id, notice: String) {
        if let Some(window) = self.windows.get_mut(&id) {
            window.notice = Some((notice, Instant::now()));
        }
    }

    fn player_event(&mut self, id: window::Id, event: PlayerEvent) -> Task<Message> {
        let fullscreen = self
            .windows
            .get(&id)
            .is_some_and(|window| window.fullscreen);
        let overlay = self.settings.overlay;
        let scale = self.windows.get(&id).map_or(1.0, |window| window.scale);
        // Recent addresses take their names from what opens.
        let named = match (&event, self.player_mut(id)) {
            (PlayerEvent::Page(page), Some(player)) => {
                Some((player.source().clone(), page.title.clone()))
            }
            (PlayerEvent::List(title, _), Some(player)) => {
                Some((player.source().clone(), title.clone()))
            }
            (PlayerEvent::Opened { info, .. }, Some(player)) if player.page.is_none() => {
                Some((player.source().clone(), info.title.clone()))
            }
            _ => None,
        };
        if let Some((source, title)) = named {
            self.name_address(&source, title.as_deref());
        }
        let visualizer = self.settings.visualizer;
        let Some(player) = self.player_mut(id) else {
            return Task::none();
        };
        match event {
            PlayerEvent::Opened { info, cover } => {
                player.art = cover
                    .as_deref()
                    .and_then(|cover| save_cover(player.source(), cover));
                player.cover = cover.map(|cover| {
                    image::Handle::from_rgba(cover.width, cover.height, cover.rgba.clone())
                });
                player.refresh();
                let video = info
                    .picture(player.status.video)
                    .map(|track| (track.width, track.height, track.aspect, track.quarter_turns));
                // Pictures over the timeline, for files: a stream would be
                // read a second time over the network.
                if let Source::File(path) = player.source()
                    && info.has_video()
                    && info.seekable
                {
                    let width = (crate::timeline::THUMBNAIL_SIZE * scale).round() as u32;
                    player.thumbnails =
                        Some(Thumbnails::open(path.clone(), width, move |thumbnail| {
                            crate::post(External::Thumbnail(id, 0, thumbnail));
                        }));
                    // Other files an edit takes pictures from have their own.
                    player.open_thumbnails = Some(Box::new(move |file, path| {
                        Thumbnails::open(path, width, move |thumbnail| {
                            crate::post(External::Thumbnail(id, file, thumbnail));
                        })
                    }));
                }
                player.info = Some(info);
                read_waveform(id, player, visualizer);
                player.refresh_chapters();
                player.refresh();
                let size = match video {
                    Some((width, height, aspect, turns)) => {
                        fitted_window(width, height, aspect, turns, overlay, WINDOW_ROOM)
                    }
                    // Wide for the prism's scene, else as tall as a cover
                    // with its tags.
                    None if player.visualizer == settings::Visualizer::Prism => {
                        Size::new(960.0, 600.0)
                    }
                    None => Size::new(440.0, 600.0),
                };
                if fullscreen || !player.fit_window {
                    Task::none()
                } else {
                    resize(id, size)
                }
            }
            PlayerEvent::Failed(error) => {
                player.error = Some(error);
                Task::none()
            }
            PlayerEvent::Decoding(api) => {
                player.decoding = Some(api);
                Task::none()
            }
            PlayerEvent::NoSound(reason) => {
                player.no_sound = Some(reason.clone());
                self.notify(id, crate::fl!("notice-no-sound", reason = reason));
                Task::none()
            }
            PlayerEvent::Page(page) => {
                player.page = Some(page);
                Task::none()
            }
            PlayerEvent::List(_, entries) => {
                let items = entries
                    .into_iter()
                    .map(|entry| (Source::Url(entry.url), entry.title))
                    .collect();
                match Playlist::titled(items, 0) {
                    Some(list) => self.play_in(id, list, false),
                    None => player.error = Some(crate::fl!("error-empty-list")),
                }
                Task::none()
            }
            PlayerEvent::NeedsYtDlp => {
                player.error = Some(crate::fl!("error-needs-yt-dlp"));
                Task::none()
            }
            PlayerEvent::Ended => {
                if player.looping {
                    player.player.play();
                }
                player.refresh();
                if !player.looping && player.playlist.next().is_some() {
                    return self.next(id);
                }
                Task::none()
            }
        }
    }

    /// Takes each player's status, hides overlays that rested long enough
    /// and lets old notices go.
    fn tick(&mut self) {
        let delay = self.settings.overlay_delay();
        for window in self.windows.values_mut() {
            if let Content::Player(player) = &mut window.content {
                player.refresh();
                if player.status.ended && player.looping {
                    player.player.play();
                }
                player.refresh_overlay(delay);
            }
            if window
                .notice
                .as_ref()
                .is_some_and(|(_, shown)| shown.elapsed() > NOTICE_TIME)
            {
                window.notice = None;
            }
        }
        if self.positions_saved.elapsed() > POSITIONS_SAVE {
            self.save_positions();
        }
        self.feed_avb();
    }

    fn go_back(&mut self, id: window::Id) -> Task<Message> {
        let asked = self.shows_agent_prompt(id);
        let Some(window) = self.windows.get(&id) else {
            return Task::none();
        };
        let leaves = asked
            || window.settings_open
            || window.address.is_some()
            || window.closing.is_some()
            || window.export.is_some()
            || window.fullscreen
            || match &window.content {
                Content::Start => false,
                Content::Player(player) => {
                    player.menu.is_some()
                        || player.overflow_open
                        || player.sheet.is_some()
                        || player.editor.mode.is_some()
                }
                Content::Recorder(recorder) => recorder.menu.is_some() || recorder.naming.is_some(),
            };
        if leaves {
            let escape = Key::Named(keyboard::key::Named::Escape);
            return self.key(id, escape, Modifiers::empty());
        }
        if window.assistant.as_ref().is_some_and(|panel| panel.open) {
            return self.swept(id, false);
        }
        if matches!(window.content, Content::Start) {
            #[cfg(target_os = "android")]
            crate::android::move_to_background();
            return Task::none();
        }
        if self.ask_before_closing(id, export::Closing::Window) {
            return Task::none();
        }
        self.close_window(id)
    }

    fn key(&mut self, id: window::Id, key: Key, modifiers: Modifiers) -> Task<Message> {
        if one_window() && matches!(key, Key::Named(keyboard::key::Named::BrowserBack)) {
            return self.go_back(id);
        }
        // An agent's prompt takes the keys: Escape turns it down.
        if self.shows_agent_prompt(id) {
            if shortcuts::is_escape(&key) {
                return self.answer_prompt(id, false).unwrap_or_else(Task::none);
            }
            return Task::none();
        }
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        // A finished recording's name is being typed: Escape keeps the
        // name it was saved with.
        if let Content::Recorder(recorder) = &mut window.content
            && recorder.naming.is_some()
            && !window.settings_open
        {
            if shortcuts::is_escape(&key) {
                return self.recorder_control(id, crate::recorder::RecorderControl::KeepName);
            }
            return Task::none();
        }
        if shortcuts::is_escape(&key) {
            if window.settings_open {
                window.settings_open = false;
                return Task::none();
            }
            if window.address.is_some() {
                window.address = None;
                return Task::none();
            }
            if window.closing.take().is_some() || window.export.take().is_some() {
                return Task::none();
            }
            if let Content::Player(player) = &mut window.content
                && (player.menu.is_some() || player.overflow_open || player.sheet.is_some())
            {
                player.menu = None;
                player.overflow_open = false;
                player.sheet = None;
                return Task::none();
            }
            if let Content::Recorder(recorder) = &mut window.content
                && recorder.menu.take().is_some()
            {
                return Task::none();
            }
            if let Some(mode) = window.player().and_then(|player| player.editor.mode) {
                let control = match mode {
                    Mode::Trim { .. } => Control::CancelTrim,
                    Mode::Clips { .. } => Control::DoneEditing,
                };
                return self.control(id, control);
            }
            if window.fullscreen {
                return self.set_fullscreen(id, false);
            }
            return Task::none();
        }
        if window.settings_open
            || window.address.is_some()
            || window.export.is_some()
            || window.closing.is_some()
        {
            return Task::none();
        }
        // Keys of their own while editing.
        if let Some(player) = window.player()
            && let Some(mode) = player.editor.mode
            && !modifiers.command()
        {
            let position = player.player.position().as_secs_f64();
            let control = match (mode, &key) {
                (Mode::Trim { .. }, Key::Named(keyboard::key::Named::Enter)) => {
                    Some(Control::ApplyTrim)
                }
                (Mode::Clips { .. }, Key::Named(keyboard::key::Named::Enter)) => {
                    Some(Control::DoneEditing)
                }
                (
                    Mode::Clips {
                        selected: Some(clip),
                    },
                    Key::Named(keyboard::key::Named::Delete | keyboard::key::Named::Backspace),
                ) => Some(Control::RemoveClip(clip)),
                // The part kept starts or ends where the playhead is.
                (Mode::Trim { to, .. }, Key::Character(character))
                    if character.eq_ignore_ascii_case("i") && position < to =>
                {
                    Some(Control::TrimTo(position, to, position))
                }
                (Mode::Trim { from, .. }, Key::Character(character))
                    if character.eq_ignore_ascii_case("o") && position > from =>
                {
                    Some(Control::TrimTo(from, position, position))
                }
                _ => None,
            };
            if let Some(control) = control {
                return self
                    .control(id, control)
                    .chain(Task::done(Message::Control(id, Control::ScrubEnded)));
            }
        }
        match shortcuts::action_for(&key, modifiers) {
            // Play and pause starts and stops a recording.
            Some(Action::PlayPause) if matches!(window.content, Content::Recorder(_)) => {
                self.recorder_control(id, crate::recorder::RecorderControl::Toggle)
            }
            Some(action) => self.perform(id, action),
            None => Task::none(),
        }
    }

    fn perform(&mut self, id: window::Id, action: Action) -> Task<Message> {
        match action {
            Action::Open => {
                return Task::perform(crate::dialog::open_files(), move |result| {
                    Message::Chosen(id, result)
                });
            }
            #[cfg(target_os = "macos")]
            Action::OpenLibrary => {
                return Task::perform(crate::library_macos::open(), move |result| {
                    Message::Chosen(id, result)
                });
            }
            Action::OpenAddress => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.address = Some(String::new());
                }
                return iced::widget::operation::focus(ADDRESS_FIELD);
            }
            Action::CloseWindow => {
                if self.ask_before_closing(id, export::Closing::Window) {
                    return Task::none();
                }
                return self.close_window(id);
            }
            Action::Quit => {
                // Asked in the window that would lose something, if any.
                let losing = self
                    .windows
                    .keys()
                    .copied()
                    .find(|window| self.would_lose(*window));
                if let Some(losing) = losing
                    && self.ask_before_closing(losing, export::Closing::Quit)
                {
                    return window::gain_focus(losing);
                }
                return self.quit();
            }
            Action::Settings => {
                if !plaa_store::paths::APP_STORE {
                    self.avb_interfaces = avb_media::interfaces();
                    self.yt_dlp_found = scramble_media::web::program().is_some();
                }
                if let Some(window) = self.windows.get_mut(&id) {
                    window.settings_open = true;
                }
                #[cfg(target_os = "linux")]
                self.look_at_sharing();
                return Task::batch([
                    crate::settings_view::refresh_default_app_status(),
                    crate::settings_view::refresh_audio_devices(),
                    crate::settings_view::refresh_capture_devices(),
                ]);
            }
            Action::PictureInPicture => return self.toggle_pip(id),
            Action::Info => {
                self.toggle_sheet(id, Sheet::Inspector);
                return Task::none();
            }
            Action::Playlist => {
                self.toggle_sheet(id, Sheet::Playlist);
                return Task::none();
            }
            Action::RecordSound => return self.open_recorder(id),
            Action::RecordScreen => return self.open_screen_recorder(id),
            Action::RecordCamera => return self.open_camera_recorder(id),
            Action::Previous => return self.previous(id),
            Action::Next => return self.next(id),
            Action::FullScreen => {
                let fullscreen = self
                    .windows
                    .get(&id)
                    .is_some_and(|window| window.fullscreen);
                return self.set_fullscreen(id, !fullscreen);
            }
            Action::Trim
            | Action::Split
            | Action::RotateLeft
            | Action::RotateRight
            | Action::FlipHorizontal
            | Action::FlipVertical
            | Action::Undo
            | Action::Redo
            | Action::Revert
            | Action::Export => {
                let task = self.edit_action(id, action);
                self.touch(id);
                return task;
            }
            Action::PlayPause if self.plays_live(id) => {
                self.toggle_listening(id);
                return Task::none();
            }
            _ => {}
        }
        let delay = self.settings.overlay_delay();
        let volume = self.settings.volume;
        let Some(player) = self.player_mut(id) else {
            return Task::none();
        };
        let frame = player
            .picture()
            .and_then(|track| track.frame_rate)
            .map_or(1.0 / 25.0, |rate| 1.0 / rate);
        match action {
            Action::PlayPause => player.player.toggle(),
            Action::Back => player.player.seek_by(-player_window::SKIP_SHORT),
            Action::Forward => player.player.seek_by(player_window::SKIP_SHORT),
            Action::BackMore => player.player.seek_by(-player_window::SKIP),
            Action::ForwardMore => player.player.seek_by(player_window::SKIP),
            Action::PreviousFrame => {
                player.player.pause();
                player.player.seek_by(-frame);
            }
            Action::NextFrame => {
                player.player.pause();
                player.player.seek_by(frame);
            }
            Action::VolumeUp | Action::VolumeDown => {
                let change = if action == Action::VolumeUp {
                    0.05
                } else {
                    -0.05
                };
                let volume = (volume + change).clamp(0.0, 1.0);
                return self
                    .control(id, Control::Volume(volume))
                    .chain(Task::done(Message::Control(id, Control::VolumeReleased)));
            }
            Action::Mute => return self.control(id, Control::ToggleMute),
            Action::Faster | Action::Slower => {
                let current = player.status.speed;
                let next = if action == Action::Faster {
                    SPEEDS.iter().copied().find(|speed| *speed > current + 1e-6)
                } else {
                    SPEEDS
                        .iter()
                        .rev()
                        .copied()
                        .find(|speed| *speed < current - 1e-6)
                };
                if let Some(speed) = next {
                    player.player.set_speed(speed);
                }
            }
            Action::NormalSpeed => player.player.set_speed(1.0),
            Action::Loop => player.looping = !player.looping,
            Action::Screenshot => return self.control(id, Control::Screenshot),
            Action::Subtitles => {
                let Some(info) = &player.info else {
                    return Task::none();
                };
                let tracks: Vec<usize> = info
                    .subtitles
                    .iter()
                    .map(|track| track.track.index)
                    .collect();
                let next = match player.status.subtitles {
                    None => tracks.first().copied(),
                    Some(current) => tracks
                        .iter()
                        .position(|index| *index == current)
                        .and_then(|at| tracks.get(at + 1).copied()),
                };
                player.player.select_subtitles(next);
            }
            Action::AudioTrack => {
                let Some(info) = &player.info else {
                    return Task::none();
                };
                let tracks: Vec<usize> = info
                    .audio_with(player.status.video)
                    .iter()
                    .map(|track| track.track.index)
                    .collect();
                if tracks.len() > 1 {
                    let at = player
                        .status
                        .audio
                        .and_then(|current| tracks.iter().position(|index| *index == current))
                        .map_or(0, |at| (at + 1) % tracks.len());
                    player.player.select_audio(Some(tracks[at]));
                }
            }
            Action::ToStart => player.player.seek(Duration::ZERO, true),
            Action::AbLoop => {
                let position = player.player.position().as_secs_f64();
                let long = player
                    .status
                    .duration
                    .is_some_and(|duration| duration.as_secs() >= 3600);
                let time = |seconds: f64| crate::format::time(seconds, long);
                let notice = match player.ab_loop {
                    Some((from, None)) if position > from + 0.1 => {
                        player.player.set_ab_loop(Some((
                            Duration::from_secs_f64(from),
                            Duration::from_secs_f64(position),
                        )));
                        player.ab_loop = Some((from, Some(position)));
                        crate::fl!(
                            "notice-loop-between",
                            from = time(from),
                            to = time(position)
                        )
                    }
                    Some((_, Some(_))) => {
                        player.player.set_ab_loop(None);
                        player.ab_loop = None;
                        crate::fl!("notice-loop-off")
                    }
                    // A start, or a new one before the last.
                    _ => {
                        player.ab_loop = Some((position, None));
                        crate::fl!("notice-loop-from", time = time(position))
                    }
                };
                self.notify(id, notice);
                return Task::none();
            }
            Action::PreviousChapter | Action::NextChapter => {
                if let Some(info) = &player.info
                    && let Some(target) = crate::timeline::chapter_step(
                        &info.chapters,
                        player.player.position().as_secs_f64(),
                        action == Action::NextChapter,
                        RESTART_WITHIN.as_secs_f64(),
                    )
                {
                    player.player.seek(Duration::from_secs_f64(target), true);
                }
            }
            _ => {}
        }
        player.refresh();
        player.activity.touch();
        player.refresh_overlay(delay);
        Task::none()
    }

    /// Keeps where each file was left, and lets plaa go.
    pub(crate) fn quit(&mut self) -> Task<Message> {
        self.save_positions();
        exit()
    }

    /// Takes window `id`'s status after a change, its overlay showing.
    fn touch(&mut self, id: window::Id) {
        let delay = self.settings.overlay_delay();
        if let Some(player) = self.player_mut(id) {
            player.refresh();
            player.activity.touch();
            player.refresh_overlay(delay);
        }
    }

    fn set_fullscreen(&mut self, id: window::Id, fullscreen: bool) -> Task<Message> {
        if let Some(window) = self.windows.get_mut(&id) {
            window.fullscreen = fullscreen;
        }
        window::set_mode(
            id,
            if fullscreen {
                window::Mode::Fullscreen
            } else {
                window::Mode::Windowed
            },
        )
    }

    /// Opens sheet `sheet` beside window `id`, or closes it. The side has
    /// room for one panel, so the assistant's closes as a sheet opens.
    fn toggle_sheet(&mut self, id: window::Id, sheet: Sheet) {
        let Some(window) = self.windows.get_mut(&id) else {
            return;
        };
        let Content::Player(player) = &mut window.content else {
            return;
        };
        if sheet == Sheet::Playlist && !player.playlist.is_list() {
            return;
        }
        player.toggle_sheet(sheet);
        if player.sheet.is_some() {
            self.inspector_last = sheet == Sheet::Inspector;
        }
        if player.sheet.is_some()
            && let Some(panel) = &mut window.assistant
        {
            panel.open = false;
        }
    }

    /// Opens the panel last open under window `id`'s picture, or closes the one there.
    fn swept(&mut self, id: window::Id, up: bool) -> Task<Message> {
        let inspector = self.inspector_last;
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        if !up {
            if let Some(panel) = &mut window.assistant {
                panel.open = false;
            }
            if let Content::Player(player) = &mut window.content {
                player.sheet = None;
            }
            return Task::none();
        }
        if window.panel_open() {
            return Task::none();
        }
        if inspector {
            self.toggle_sheet(id, Sheet::Inspector);
            Task::none()
        } else {
            self.toggle_assistant(id)
        }
    }

    fn control(&mut self, id: window::Id, control: Control) -> Task<Message> {
        let sheet = match control {
            Control::ToggleInspector => Some(Sheet::Inspector),
            Control::TogglePlaylist => Some(Sheet::Playlist),
            Control::ToggleNetwork => Some(Sheet::Network),
            _ => None,
        };
        if let Some(sheet) = sheet {
            self.toggle_sheet(id, sheet);
            return Task::none();
        }
        // Media keys go on acting on the player last used, not on a start
        // or recording window's menus.
        if !matches!(control, Control::Hover(_) | Control::Activity)
            && self
                .windows
                .get(&id)
                .is_some_and(|window| window.player().is_some())
        {
            self.media_window = Some(id);
        }
        // What a menu chose closes it.
        if matches!(control, Control::Open | Control::Action(_))
            && let Some(player) = self.player_mut(id)
        {
            player.menu = None;
        }
        let delay = self.settings.overlay_delay();
        // A window that casts plays on the renderer.
        if self.cast_control(id, &control) {
            return Task::none();
        }
        match control {
            Control::ToggleAssistant => return self.toggle_assistant(id),
            Control::CastTo(renderer) => return self.cast_to(id, &renderer),
            Control::StopCasting => return self.stop_casting(id),
            Control::Menu(Menu::Cast, true) => self.look_for_renderers(),
            // The start window's, which has no player to keep it.
            Control::Menu(Menu::Connect, open)
                if self
                    .windows
                    .get(&id)
                    .is_some_and(|window| matches!(window.content, Content::Start)) =>
            {
                self.start_connect = open.then_some(id);
                return Task::none();
            }
            Control::Open => return self.perform(id, Action::Open),
            Control::Settings => return self.perform(id, Action::Settings),
            Control::Close => return self.close_window(id),
            Control::ToggleFullScreen => return self.perform(id, Action::FullScreen),
            Control::Action(action) => return self.perform(id, action),
            Control::TrimTo(..)
            | Control::ApplyTrim
            | Control::CancelTrim
            | Control::SelectClip(_)
            | Control::MoveClip(..)
            | Control::RemoveClip(_)
            | Control::TrimClip(_)
            | Control::DoneEditing => {
                let task = self.edit_control(id, control);
                self.touch(id);
                return task;
            }
            Control::PlayItem(index) => return self.play_item(id, index),
            Control::TogglePip => return self.toggle_pip(id),
            Control::Previous => return self.previous(id),
            Control::Next => return self.next(id),
            Control::TogglePlay if self.plays_live(id) => {
                self.toggle_listening(id);
                return Task::none();
            }
            Control::AvbConnect(talker, listener, format) => {
                if self.own_input().is_some_and(|(ours, _)| ours == listener) {
                    self.connect_window = Some(id);
                }
                self.avb_connect(talker, listener, format);
                if let Some(player) = self.player_mut(id) {
                    player.menu = None;
                }
                return Task::none();
            }
            Control::AvbDisconnect(listener) => {
                self.avb_disconnect(listener);
                if let Some(player) = self.player_mut(id) {
                    player.menu = None;
                }
                return Task::none();
            }
            Control::AvbWatch(talker) => {
                if let Some(player) = self.player_mut(id) {
                    player.menu = None;
                }
                return self.watch_video(id, talker);
            }
            Control::AvbWatchIn(talker, format) => {
                if let Some(player) = self.player_mut(id) {
                    player.menu = None;
                }
                if let Some(network) = &self.avb {
                    network.set_talker_format(talker, format);
                }
                return self.watch_video(id, talker);
            }
            Control::Visualizer(visualizer) => {
                self.settings.visualizer = visualizer;
                for (window_id, window) in &mut self.windows {
                    if let Content::Player(player) = &mut window.content {
                        player.menu = None;
                        player.visualizer = visualizer;
                        player.refresh_overlay(self.settings.overlay_delay());
                        read_waveform(*window_id, player, visualizer);
                    }
                }
                self.save_settings();
                return Task::none();
            }
            Control::ToggleOverlay => {
                self.settings.overlay = !self.settings.overlay;
                self.apply_looks();
                self.save_settings();
                return Task::none();
            }
            Control::Volume(volume) => {
                self.settings.volume = volume;
                if volume > 0.0 {
                    self.settings.muted = false;
                }
                let muted = self.settings.muted;
                for window in self.windows.values_mut() {
                    if let Content::Player(player) = &mut window.content {
                        player.volume = volume;
                        player.muted = muted;
                        player.player.set_volume(volume);
                        player.player.set_muted(muted);
                    }
                }
                return Task::none();
            }
            Control::VolumeReleased => {
                self.save_settings();
                return Task::none();
            }
            Control::ToggleMute => {
                self.settings.muted = !self.settings.muted;
                let muted = self.settings.muted;
                for window in self.windows.values_mut() {
                    if let Content::Player(player) = &mut window.content {
                        player.muted = muted;
                        player.player.set_muted(muted);
                    }
                }
                self.save_settings();
                return Task::none();
            }
            Control::Zoom(change) => {
                if let Some(player) = self.player_mut(id) {
                    player.zoom = player.zoom.changed(change);
                }
                return Task::none();
            }
            Control::Wheel(lines) => {
                let volume = (self.settings.volume + lines * 0.05).clamp(0.0, 1.0);
                return self
                    .control(id, Control::Volume(volume))
                    .chain(Task::done(Message::Control(id, Control::VolumeReleased)));
            }
            Control::Screenshot => {
                let folder = self.settings.screenshots.clone();
                let Some(player) = self.player_mut(id) else {
                    return Task::none();
                };
                let Some((width, height, rgba)) = player.player.snapshot() else {
                    return Task::none();
                };
                // As it shows: upright, and as edited.
                let own = player.picture().map_or(0, |track| track.quarter_turns);
                let shown = scramble_media::Picture {
                    width,
                    height,
                    rgba,
                }
                .transformed(player.transform().after_turns(own));
                let picture = (shown.width, shown.height, shown.rgba);
                let name = screenshot_name(&player.source().name(), player.status.position);
                return Task::perform(
                    crate::screenshot::save(picture, folder.join(name)),
                    move |result| Message::ScreenshotSaved(id, result),
                );
            }
            _ => {}
        }
        let Some(player) = self.player_mut(id) else {
            return Task::none();
        };
        match control {
            Control::TogglePlay => player.player.toggle(),
            Control::Scrub(position) => {
                player.dragging = Some(position);
                player
                    .player
                    .scrub(Duration::from_secs_f64(position.max(0.0)));
            }
            Control::ScrubEnded => {
                if player.dragging.take().is_some() {
                    player.player.end_scrub();
                }
            }
            Control::SkipBy(seconds) => player.player.seek_by(seconds),
            Control::Hover(seconds) => {
                match seconds {
                    Some(seconds) if player.thumbnails.is_some() => {
                        // The picture of the file that shows there, if any.
                        match player.editor.picture_at(seconds) {
                            Some((source, time)) => {
                                if let Some(file) = player.still_file(source)
                                    && let Some(thumbnails) = player.thumbnails_of(file)
                                {
                                    thumbnails.request(time);
                                }
                            }
                            None => player.thumbnail = None,
                        }
                    }
                    // Gone, so pointing again shows no picture from before.
                    None => player.thumbnail = None,
                    Some(_) => {}
                }
                // The overlay stays while the timeline is pointed at.
                return Task::none();
            }
            Control::SeekTo(seconds) => {
                player
                    .player
                    .seek(Duration::from_secs_f64(seconds.max(0.0)), true);
                player.menu = None;
            }
            Control::Speed(speed) => {
                player.player.set_speed(speed);
                player.menu = None;
            }
            Control::Quality(choice) => {
                player.menu = None;
                match choice {
                    QualityChoice::Variant(video) => player.player.select_video(video),
                    QualityChoice::Lines(lines) => self.reopen(id, Quality::AtMost(lines)),
                    QualityChoice::AudioOnly => self.reopen(id, Quality::AudioOnly),
                }
                return Task::none();
            }
            Control::Audio(index) => {
                player.player.select_audio(index);
                player.menu = None;
            }
            Control::Subtitles(index) => {
                player.player.select_subtitles(index);
                player.menu = None;
            }
            Control::Menu(menu, open) => {
                player.menu = if open { Some(menu) } else { None::<Menu> };
            }
            Control::Overflow(open) => player.overflow_open = open,
            Control::AvbChoose(listener) => player.listener = Some(listener),
            Control::ToggleLoop => player.looping = !player.looping,
            Control::Activity => {}
            _ => {}
        }
        player.refresh();
        player.activity.touch();
        player.refresh_overlay(delay);
        Task::none()
    }

    pub fn title(&self, id: window::Id) -> String {
        let base = match self.windows.get(&id).map(|window| &window.content) {
            Some(Content::Player(player)) => player.window_title(),
            Some(Content::Recorder(recorder))
                if recorder
                    .screen
                    .as_ref()
                    .is_some_and(|screen| screen.camera.is_some()) =>
            {
                crate::fl!("record-camera-title")
            }
            Some(Content::Recorder(recorder)) if recorder.screen.is_some() => {
                crate::fl!("record-screen-title")
            }
            Some(Content::Recorder(_)) => crate::fl!("record-title"),
            _ => crate::fl!("app-name"),
        };
        if plaa_store::paths::PRODUCTION {
            base
        } else {
            format!("{base} (dev)")
        }
    }

    pub fn theme(&self, _id: window::Id) -> Option<Theme> {
        Some(self.theme.clone())
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // Status and overlays need looking at while something plays, an
        // overlay or notice waits to go, or a seek is about to land.
        let ticking = self.windows.values().any(|window| {
            window.notice.is_some()
                || matches!(&window.content, Content::Player(player)
                    if !player.status.paused
                        || player.status.seeking
                        || player.overlay_shown != !player.fills_window()
                        || player.info.is_none())
        });
        let ticks = if ticking {
            Subscription::run(ticks).map(|_| Message::Tick)
        } else {
            Subscription::none()
        };
        let metering = self.hidden.is_some()
            || self
                .windows
                .values()
                .any(|window| matches!(window.content, Content::Recorder(_)));
        let meter_ticks = if metering {
            Subscription::run(meter_ticks).map(|_| Message::MeterTick)
        } else {
            Subscription::none()
        };
        // Sharing shows how the daemon stands while Network settings show.
        #[cfg(target_os = "linux")]
        let sharing_looks = if self.settings_tab == SettingsTab::Network
            && self.windows.values().any(|window| window.settings_open)
        {
            Subscription::run(sharing_looks)
                .map(|_| Message::Settings(crate::settings_view::SettingsMessage::SharingLook))
        } else {
            Subscription::none()
        };
        #[cfg(not(target_os = "linux"))]
        let sharing_looks = Subscription::none();
        #[cfg(target_os = "android")]
        let safe_area = crate::android::safe_area_changes().map(|()| Message::Nothing);
        #[cfg(not(target_os = "android"))]
        let safe_area = Subscription::none();
        Subscription::batch([
            safe_area,
            ticks,
            meter_ticks,
            sharing_looks,
            iced::system::theme_changes().map(Message::SystemTheme),
            Subscription::run(scramble_ui::desktop::accent_changes).map(Message::SystemAccent),
            Subscription::run(crate::external_events).map(Message::External),
            match &self.models_path {
                Some(path) => Subscription::run_with(path.clone(), |path| {
                    scramble_ui::assistant::changes(path.clone())
                })
                .map(Message::Models),
                None => Subscription::none(),
            },
            window::close_events().map(Message::WindowClosed),
            window::close_requests().map(Message::CloseRequested),
            event::listen_with(|event, status, id| match (event, status) {
                (
                    Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }),
                    event::Status::Ignored,
                ) => Some(Message::Key(id, key, modifiers)),
                (Event::Touch(iced::touch::Event::FingerPressed { .. }), _) => {
                    Some(Message::Pointer(id, true))
                }
                (Event::Mouse(iced::mouse::Event::CursorEntered), _) => {
                    Some(Message::Pointer(id, true))
                }
                (Event::Mouse(iced::mouse::Event::CursorLeft), _) => {
                    Some(Message::Pointer(id, false))
                }
                (Event::Window(window::Event::Resized(size)), _) => {
                    Some(Message::Resized(id, size))
                }
                (Event::Window(window::Event::Rescaled(scale)), _) => {
                    Some(Message::Rescaled(id, scale))
                }
                (Event::Window(window::Event::FileDropped(path)), _) => {
                    Some(Message::FileDropped(id, path))
                }
                (Event::Window(window::Event::Focused), _) => Some(Message::Focused(id)),
                _ => None,
            }),
        ])
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        let Some(window) = self.windows.get(&id) else {
            return space().into();
        };
        let close_button = if one_window() {
            !matches!(window.content, Content::Start)
        } else {
            !scramble_ui::desktop::draws_title_bars()
        };
        let safe = crate::safe_area::safe_area();
        #[cfg(mobile)]
        scramble_ui::dropdown::set_clear(safe.top, safe.bottom);
        // A small window over other apps has the picture alone.
        let small = cfg!(target_os = "android") && window.pip.is_some();
        let panel_open = window.panel_open() && !small;
        let panel_below = panel_open && phone(window.size.width);
        let panel_beside = panel_open && !panel_below;
        // The panel takes the edges it is at.
        let body_safe = iced::Padding {
            right: if panel_beside { 0.0 } else { safe.right },
            bottom: if panel_below { 0.0 } else { safe.bottom },
            ..safe
        };
        let player_context = player_window::Context {
            fullscreen: window.fullscreen,
            pip: window.pip.is_some(),
            width: window.size.width,
            phone: phone(window.size.width),
            scale: window.scale,
            close_button,
            avb: self.avb.as_ref().map(|_| self.avb_snapshot.clone()),
            renderers: self.renderers.clone(),
            assistant_open: window.assistant.as_ref().is_some_and(|panel| panel.open),
            panel_below,
            safe: body_safe,
        };
        let body: Element<'_, Message> = match &window.content {
            Content::Start => {
                let connect = self
                    .avb
                    .as_ref()
                    .map(|_| (self.avb_snapshot.clone(), self.start_connect == Some(id)));
                start_view(id, close_button, window.size.width, connect)
            }
            Content::Recorder(recorder) => self.recorder_view(id, recorder, close_button),
            Content::Player(player) => player_window::view(player, &player_context)
                .map(move |control| Message::Control(id, control)),
        };
        let body: Element<'_, Message> = match &window.content {
            Content::Player(player) if phone(window.size.width) => crate::swipe::swipe(
                body,
                f32::INFINITY,
                (!player.zoom.is_zoomed()).then_some(Message::Swept(id, true)),
                panel_below.then_some(Message::Swept(id, false)),
            ),
            Content::Player(_) => body,
            _ => container(body)
                .padding(body_safe)
                .style(style::surface)
                .into(),
        };
        // Layers over the window are always in the tree, empty when not
        // shown, so opening one keeps the state underneath.
        let full = || Element::from(space().width(Fill).height(Fill));
        let notice = match &window.notice {
            Some((notice, _)) => {
                // Above the playback controls: floating over a video, or
                // docked along the bottom.
                let player = window.player().filter(|player| player.error.is_none());
                let floating = player.is_some_and(|player| player.fills_window())
                    && component::floating_bars_enabled();
                let docked = player.is_some() && !floating;
                let snackbar = component::snackbar_above_bar(
                    full(),
                    notice,
                    Message::DismissNotice(id),
                    floating,
                );
                container(snackbar)
                    .padding(iced::Padding {
                        bottom: if docked {
                            component::TOOLBAR_HEIGHT
                        } else {
                            0.0
                        } + if player.is_some() && phone(window.size.width) {
                            component::FLOATING_TOOLBAR_HEIGHT + component::FLOATING_GAP
                        } else {
                            0.0
                        },
                        ..iced::Padding::ZERO
                    })
                    .into()
            }
            None => full(),
        };
        let address = match &window.address {
            Some(text) => address_dialog(id, text, self.recent.addresses()),
            None => full(),
        };
        let settings = if window.settings_open {
            self.settings_dialog(id).map(Message::Settings)
        } else {
            full()
        };
        let exporting = match &window.exporting {
            Some(exporting) => export::progress(id, exporting),
            None => window
                .work
                .as_ref()
                .and_then(tools::work_card)
                .unwrap_or_else(full),
        };
        let export_dialog = match (window.export, window.player()) {
            (Some(choice), Some(player)) => export::dialog(id, choice, player, &self.encoders),
            _ => full(),
        };
        let closing = match window.closing {
            Some(closing) => export::close_dialog(
                id,
                closing,
                window.exporting.is_some(),
                window
                    .player()
                    .map_or_else(String::new, PlayerWindow::title),
            ),
            None => full(),
        };
        // Room for the transparent title bar on macOS, in the chrome
        // color, so the bar shows plaa's toolbar color behind its buttons.
        #[cfg(target_os = "macos")]
        let body: Element<'_, Message> = if window.title_bar > 0.0 {
            column![
                iced::widget::mouse_area(
                    container(space())
                        .width(Fill)
                        .height(window.title_bar)
                        .style(style::chrome)
                )
                .on_double_click(Message::TitleBarDoubleClicked(id)),
                body
            ]
            .into()
        } else {
            body
        };
        // The one panel at the side, the window's whole height: the
        // assistant's, or a sheet such as the inspector. Each is in the
        // same place, so one taking another's keeps its slide in.
        let panel = (!small).then(|| self.panel_view(id)).flatten();
        let side = panel.or_else(|| match &window.content {
            Content::Player(player) => Some(
                player_window::side_sheet(player, &player_context)?
                    .map(move |control| Message::Control(id, control)),
            ),
            Content::Recorder(recorder) => Some(
                crate::recorder::side_sheet(recorder, player_context.avb.clone())?
                    .map(move |control| Message::Recorder(id, control)),
            ),
            Content::Start => None,
        });
        let body: Element<'_, Message> = match side {
            Some(panel) if panel_below => {
                let shown = (window.size.height - safe.bottom) * PICTURE_ABOVE;
                let handle = container(
                    container(space())
                        .width(32)
                        .height(4)
                        .style(style::sheet_handle),
                )
                .center_x(Fill)
                .padding(iced::Padding::ZERO.top(12));
                let panel = container(column![handle, panel])
                    .padding(iced::Padding { top: 0.0, ..safe })
                    .style(style::chrome);
                column![
                    container(body).height(shown),
                    crate::swipe::swipe(panel, SWEPT_FROM, None, Some(Message::Swept(id, false))),
                ]
                .into()
            }
            Some(panel) => {
                let panel = container(panel)
                    .padding(iced::Padding { left: 0.0, ..safe })
                    .style(style::chrome);
                iced::widget::row![body, panel].into()
            }
            None => body,
        };
        let prompt = self.agent_prompt(id).unwrap_or_else(full);
        let layers = stack![
            exporting,
            notice,
            address,
            export_dialog,
            settings,
            closing,
            prompt
        ];
        let edges = if window.settings_open
            || window.address.is_some()
            || window.closing.is_some()
            || (window.export.is_some() && window.player().is_some())
            || self.shows_agent_prompt(id)
        {
            dimmed_edges(safe)
        } else {
            full()
        };
        scramble_ui::smooth::smooth(stack![body, edges, container(layers).padding(safe)])
    }
}

/// What a dialog's scrim leaves undimmed: the edges outside the safe area.
fn dimmed_edges<'a>(safe: iced::Padding) -> Element<'a, Message> {
    let across = |height: f32| {
        container(space())
            .width(Fill)
            .height(height)
            .style(style::scrim)
    };
    let along = |width: f32| {
        container(space())
            .width(width)
            .height(Fill)
            .style(style::scrim)
    };
    column![
        across(safe.top),
        iced::widget::row![along(safe.left), space().width(Fill), along(safe.right)].height(Fill),
        across(safe.bottom),
    ]
    .into()
}

/// Saves a file's cover as a picture in the cache folder, for the system
/// to show with what plays. Returns where.
fn save_cover(source: &Source, cover: &scramble_media::Picture) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    #[cfg(windows)]
    let cache = crate::store_windows::cache_dir().or_else(plaa_store::paths::cache_dir);
    #[cfg(not(windows))]
    let cache = plaa_store::paths::cache_dir();
    let folder = cache?.join("covers");
    std::fs::create_dir_all(&folder).ok()?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hasher);
    let path = folder.join(format!("{:016x}.png", hasher.finish()));
    if path.exists() {
        return Some(path);
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, cover.width, cover.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&cover.rgba).ok()?;
    }
    plaa_store::atomic::write(&path, &bytes).ok()?;
    Some(path)
}

/// The window's `wl_surface` pointer on Wayland, which drag and drop
/// events name the window by, or its `NSView` on macOS.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn window_surface(window: &dyn window::Window) -> Option<usize> {
    use raw_window_handle::RawWindowHandle;
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Wayland(handle) => Some(handle.surface.as_ptr() as usize),
        RawWindowHandle::AppKit(handle) => Some(handle.ns_view.as_ptr() as usize),
        _ => None,
    }
}

/// Lets plaa go, the clipboard's worker first, while the Wayland
/// connection it uses is still open.
fn exit() -> Task<Message> {
    #[cfg(target_os = "linux")]
    smithay_clipboard::shutdown();
    // winit cannot leave UIKit's loop, and iced panics at the next event.
    #[cfg(target_os = "ios")]
    std::process::exit(0);
    #[cfg(not(target_os = "ios"))]
    iced::exit()
}

/// A file by its canonical path, so the same file is known however it was
/// named.
fn canonical(source: Source) -> Source {
    match source {
        Source::File(path) => Source::File(plaa_store::paths::canonical(&path)),
        other => other,
    }
}

impl Window {
    /// What the window plays, if anything.
    pub(crate) fn player(&self) -> Option<&PlayerWindow> {
        match &self.content {
            Content::Player(player) => Some(player),
            Content::Start | Content::Recorder(_) => None,
        }
    }
}

/// Remembers where `player` is, for its file or stream to start there
/// next time. Live streams have nowhere to go back to.
fn remember_position(positions: &mut Positions, player: &PlayerWindow) {
    if let Some(info) = player.info.as_ref().filter(|info| info.seekable) {
        // In the file's own time, as edits are not kept.
        let position = player
            .editor
            .source_of(player.player.position().as_secs_f64());
        positions.set(
            &position_key(player.source()),
            Duration::from_secs_f64(position.max(0.0)),
            info.duration,
        );
    }
}

/// What a source's position is kept by: its path or its address.
fn position_key(source: &Source) -> String {
    match source {
        // An update of plaa moves its home on iOS.
        #[cfg(target_os = "ios")]
        Source::File(path) => plaa_store::paths::abbreviate_home(path)
            .to_string_lossy()
            .into_owned(),
        #[cfg(not(target_os = "ios"))]
        Source::File(path) => path.to_string_lossy().into_owned(),
        Source::Url(url) | Source::Live { id: url, .. } => url.clone(),
    }
}

/// How a window's player opens.
struct Opening {
    quality: Quality,
    /// The web page yt-dlp read already, when opening it again.
    page: Option<std::sync::Arc<Page>>,
    start: Option<Duration>,
    paused: bool,
    /// Moving on through a list, or to another quality: the window keeps
    /// its size and modes.
    moving_on: bool,
}

/// Asks for the height of window `id`'s screen in its own pixels.
fn screen_lines(id: window::Id) -> Task<Message> {
    window::monitor_size(id).then(move |size| {
        window::scale_factor(id).map(move |scale| {
            Message::Screen(
                id,
                size.map(|size| (size.height * scale).round() as u32)
                    .filter(|lines| *lines > 0),
            )
        })
    })
}

/// A picture's size with square pixels, turned as it shows.
fn shown_size(width: u32, height: u32, aspect: f64, turns: u8) -> Option<(f32, f32)> {
    let shown_width = if aspect.is_finite() && aspect > 0.0 {
        height as f32 * aspect as f32
    } else {
        width as f32
    };
    let size = if turns % 2 == 1 {
        (height as f32, shown_width)
    } else {
        (shown_width, height as f32)
    };
    (size.0 > 0.0 && size.1 > 0.0).then_some(size)
}

/// A window the video's size, made smaller to fit a typical screen, with
/// room for docked bars.
/// A window that shows a `width` by `height` picture whole, at most
/// `room` big, and the bars when they dock.
fn fitted_window(
    width: u32,
    height: u32,
    aspect: f64,
    turns: u8,
    overlay: bool,
    room: Size,
) -> Size {
    let Some((width, height)) = shown_size(width, height, aspect, turns) else {
        return Size::new(960.0, 600.0);
    };
    let scale = (room.width / width).min(room.height / height).min(1.0);
    let bars = if overlay {
        0.0
    } else {
        2.0 * component::TOOLBAR_HEIGHT
    };
    Size::new(
        (width * scale).round().max(360.0),
        (height * scale).round().max(240.0) + bars,
    )
}

/// "plaa <file> 0.01.02.png", without characters file systems refuse.
fn screenshot_name(name: &str, position: Duration) -> String {
    // By hand, not with `Path`, which on Windows reads "b:" as a drive.
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = match base.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => base,
    };
    let stem: String = stem
        .chars()
        .map(|character| {
            if "/\\:*?\"<>|".contains(character) {
                '_'
            } else {
                character
            }
        })
        .take(80)
        .collect();
    let seconds = position.as_secs();
    format!(
        "{stem} {}.{:02}.{:02}.png",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// A tick every `METER_TICK`, for meters, as `ticks` are.
fn meter_ticks() -> impl iced::futures::Stream<Item = ()> {
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    let _ = std::thread::Builder::new()
        .name("plaa-meter-tick".into())
        .spawn(move || {
            loop {
                std::thread::sleep(METER_TICK);
                if sender.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
    receiver
}

/// Starts reading the waveform of the sound file window `id` plays, when
/// it is to show and is not read yet: from files only, as a stream would
/// be read a second time over the network.
fn read_waveform(id: window::Id, player: &mut PlayerWindow, visualizer: settings::Visualizer) {
    if visualizer != settings::Visualizer::Waveform || player.waveform.is_some() {
        return;
    }
    let Some(info) = &player.info else {
        return;
    };
    if let Source::File(path) = player.source()
        && !info.has_video()
        && info.seekable
    {
        player.waveform = Some(Waveform::open(path.clone(), move |shape| {
            crate::post(External::Waveform(id, shape));
        }));
    }
}

/// A tick every `TICK` from a thread of its own, as iced's executor has
/// no timers; it stops once the subscription goes.
/// How often Network settings look at the daemon's sharing, which saves its status every 2 s.
#[cfg(target_os = "linux")]
const SHARING_LOOK: Duration = Duration::from_secs(2);

#[cfg(target_os = "linux")]
fn sharing_looks() -> impl iced::futures::Stream<Item = ()> {
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    let _ = std::thread::Builder::new()
        .name("plaa-sharing-look".into())
        .spawn(move || {
            loop {
                std::thread::sleep(SHARING_LOOK);
                if sender.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
    receiver
}

fn ticks() -> impl iced::futures::Stream<Item = ()> {
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    let _ = std::thread::Builder::new()
        .name("plaa-tick".into())
        .spawn(move || {
            loop {
                std::thread::sleep(TICK);
                if sender.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
    receiver
}

const ADDRESS_FIELD: &str = "address";

fn address_dialog<'a>(
    id: window::Id,
    text: &'a str,
    recent: &'a [recent::Address],
) -> Element<'a, Message> {
    let field = component::text_field(
        crate::fl!("address-label"),
        text,
        Backdrop::ContainerHigh,
        |input| {
            input
                .id(ADDRESS_FIELD)
                .on_input(move |text| Message::AddressChanged(id, text))
                .on_submit(Message::AddressSubmitted(id))
        },
    );
    let actions = vec![
        scramble_ui::button(button::Kind::Text, crate::fl!("common-cancel"))
            .on_press(Message::AddressCancelled(id))
            .into(),
        scramble_ui::button(button::Kind::Filled, crate::fl!("address-open"))
            .on_press_maybe((!text.trim().is_empty()).then_some(Message::AddressSubmitted(id)))
            .into(),
    ];
    let mut body = column![
        scramble_ui::styled(crate::fl!("address-title"), Type::HeadlineSmall),
        scramble_ui::aligned(
            scramble_ui::styled(crate::fl!("address-note"), Type::BodyMedium)
                .style(style::on_surface_variant)
        ),
        field,
    ]
    .spacing(16);
    if let Some(list) = recent_addresses(id, text, recent) {
        body = body.push(list);
    }
    let body = body.push(container(scramble_ui::dir::row(actions).spacing(8)).align_right(Fill));
    let card = container(body).padding(24).width(480).style(style::dialog);
    iced::widget::mouse_area(
        container(iced::widget::opaque(card))
            .center(Fill)
            .padding(24)
            .style(style::scrim),
    )
    .on_press(Message::AddressCancelled(id))
    .into()
}

/// How many recent addresses show before the list scrolls.
const RECENT_SHOWN: f32 = 5.0;
/// A recent address's row: its name over its address.
const RECENT_ROW_HEIGHT: f32 = 56.0;

/// The recent addresses that match what is typed, latest first, each
/// opened when chosen and forgotten by its own button. None when none
/// match.
fn recent_addresses<'a>(
    id: window::Id,
    typed: &str,
    recent: &'a [recent::Address],
) -> Option<Element<'a, Message>> {
    let typed = typed.trim().to_lowercase();
    let matching: Vec<&recent::Address> = recent
        .iter()
        .filter(|address| {
            typed.is_empty()
                || address.url.to_lowercase().contains(&typed)
                || address
                    .title
                    .as_ref()
                    .is_some_and(|title| title.to_lowercase().contains(&typed))
        })
        .collect();
    if matching.is_empty() {
        return None;
    }
    // Long names and addresses are cut at the row's end.
    let one_line = |text: &'a str, kind: Type, dim: bool| {
        let line = scramble_ui::styled(text, kind).wrapping(iced::widget::text::Wrapping::None);
        let line = if dim {
            line.style(style::on_surface_variant)
        } else {
            line
        };
        container(line).width(Fill).clip(true)
    };
    let shown = matching.len() as f32;
    let rows = matching.into_iter().map(|address| {
        let lines: Element<'a, Message> = match &address.title {
            Some(title) => column![
                one_line(title, Type::BodyLarge, false),
                one_line(&address.url, Type::BodySmall, true),
            ]
            .spacing(2)
            .width(Fill)
            .into(),
            None => one_line(&address.url, Type::BodyLarge, false).into(),
        };
        let forget = component::tip(
            scramble_ui::icon_button(Icon::Close)
                .size(button::Size::ExtraSmall)
                .on_press(Message::AddressForgotten(address.url.clone())),
            crate::fl!("address-forget"),
        );
        iced::widget::button(
            row![
                icon::icon(Icon::History, 20).style(style::on_surface_variant),
                lines,
                forget
            ]
            .spacing(12)
            .align_y(Center),
        )
        .padding([4, 8])
        .height(RECENT_ROW_HEIGHT)
        .width(Fill)
        .style(|theme, status| crate::window::list_row_style(theme, status, false))
        .on_press(Message::AddressChosen(id, address.url.clone()))
        .into()
    });
    Some(
        column![
            component::section(crate::fl!("address-recent")),
            component::scroll(iced::widget::Column::with_children(rows).spacing(2))
                .height(shown.min(RECENT_SHOWN) * (RECENT_ROW_HEIGHT + 2.0)),
        ]
        .spacing(4)
        .into(),
    )
}

/// The width a start window needs for opening and connecting in one row;
/// a narrower one puts connecting in a row below.
const START_ONE_ROW: f32 = 640.0;
const START_COLUMN: f32 = 720.0;

/// The start window, `width` wide: what it can open and record, and, on
/// an AVB network, the talkers to `connect` to, as the network stands and
/// with its menu open or not.
fn start_view(
    id: window::Id,
    close_button: bool,
    width: f32,
    connect: Option<(std::sync::Arc<avb_media::Snapshot>, bool)>,
) -> Element<'static, Message> {
    // Each action's name and shortcut, in a row.
    let hints = |actions: &[Action]| -> Element<'static, Message> {
        let shown: Vec<Element<'static, Message>> = actions
            .iter()
            .filter_map(|&action| Some((action, shortcuts::label(action)?)))
            .map(|(action, label)| {
                row![
                    scramble_ui::styled(action_name(action), Type::BodyMedium)
                        .style(style::on_surface_variant),
                    scramble_ui::styled(label, Type::LabelLarge),
                ]
                .spacing(8)
                .into()
            })
            .collect();
        scramble_ui::dir::row(shown).spacing(24).into()
    };
    let buttons = |starts: Vec<(button::Kind, Icon, String, Action)>| -> Element<'static, Message> {
        let shown: Vec<Element<'static, Message>> = starts
            .into_iter()
            .map(|(kind, glyph, label, action)| {
                scramble_ui::with_icon(kind, glyph, label)
                    .size(button::Size::Medium)
                    .on_press(Message::Perform(id, action))
                    .into()
            })
            .collect();
        if one_window() && width < START_COLUMN {
            return iced::widget::column(shown)
                .spacing(12)
                .align_x(Center)
                .into();
        }
        scramble_ui::dir::row(shown).spacing(12).into()
    };
    // Opening, then recording, each a row, so they fit a small window.
    let opening = buttons(vec![
        (
            button::Kind::Filled,
            Icon::FolderOpen,
            crate::fl!("start-open"),
            Action::Open,
        ),
        (
            button::Kind::Tonal,
            Icon::Link,
            crate::fl!("start-open-address"),
            Action::OpenAddress,
        ),
    ]);
    // Connecting, after opening, its menu below it.
    let mut network: Vec<Element<'static, Message>> = Vec::new();
    if let Some((snapshot, open)) = connect {
        let toggle = Message::Control(id, Control::Menu(Menu::Connect, !open));
        let close = Message::Control(id, Control::Menu(Menu::Connect, false));
        let anchor = scramble_ui::with_icon(
            button::Kind::Tonal,
            Icon::Cable,
            crate::fl!("start-connect"),
        )
        .size(button::Size::Medium)
        .on_press(toggle);
        let menu = open.then(|| {
            scramble_ui::dropdown::surface(crate::network::connect_entries(&snapshot), 0.0)
                .map(move |control| Message::Control(id, control))
        });
        let connect = scramble_ui::popover::popover(anchor, menu, close).close_on_choice();
        network.push(connect.into());
    }
    // Opening and the network in one row, or the network in a row of its
    // own below where the window is too narrow for both.
    let opening: Element<'static, Message> = if network.is_empty() {
        opening
    } else if width < START_ONE_ROW {
        column![opening, scramble_ui::dir::row(network).spacing(12)]
            .spacing(12)
            .align_x(Center)
            .into()
    } else {
        let mut shown = vec![opening];
        shown.extend(network);
        scramble_ui::dir::row(shown).spacing(12).into()
    };
    let mut recordings = vec![
        (
            button::Kind::Tonal,
            Icon::Mic,
            crate::fl!("start-record-sound"),
            Action::RecordSound,
        ),
        (
            button::Kind::Tonal,
            Icon::ScreenRecord,
            crate::fl!("start-record-screen"),
            Action::RecordScreen,
        ),
        (
            button::Kind::Tonal,
            Icon::Videocam,
            crate::fl!("start-record-camera"),
            Action::RecordCamera,
        ),
    ];
    if !can_record_screen() {
        recordings.retain(|(.., action)| *action != Action::RecordScreen);
    }
    let recording = buttons(recordings);
    let shortcuts: Element<'static, Message> = if one_window() {
        space().into()
    } else {
        column![
            hints(&[Action::Open, Action::OpenAddress, Action::Settings]),
            hints(&[
                Action::RecordSound,
                Action::RecordScreen,
                Action::RecordCamera
            ]),
        ]
        .spacing(8)
        .align_x(Center)
        .into()
    };
    let content = container(component::scroll(
        column![
            icon::filled(Icon::Movie, 64).style(style::primary_text),
            scramble_ui::styled(crate::fl!("app-name"), Type::DisplaySmall),
            scramble_ui::styled(crate::fl!("start-hint"), Type::BodyLarge)
                .style(style::on_surface_variant)
                .center(),
            column![opening, recording].spacing(12).align_x(Center),
            shortcuts,
        ]
        .spacing(16)
        .align_x(Center),
    ))
    .center(Fill)
    .padding([0, 24])
    .style(style::surface);
    if close_button {
        stack![
            content,
            container(row![
                component::tool(
                    Icon::Settings,
                    crate::fl!("action-settings"),
                    Some(Message::Perform(id, Action::Settings))
                ),
                component::tool(
                    Icon::Close,
                    crate::fl!("common-close"),
                    Some(Message::CloseRequested(id))
                )
            ])
            .align_right(Fill)
            .padding(8)
        ]
        .into()
    } else {
        stack![
            content,
            container(component::tool(
                Icon::Settings,
                crate::fl!("action-settings"),
                Some(Message::Perform(id, Action::Settings))
            ))
            .align_right(Fill)
            .padding(8)
        ]
        .into()
    }
}

fn action_name(action: Action) -> String {
    match action {
        Action::Open => crate::fl!("action-open"),
        #[cfg(target_os = "macos")]
        Action::OpenLibrary => crate::fl!("open-from-library"),
        Action::OpenAddress => crate::fl!("action-open-address"),
        Action::RecordSound => crate::fl!("action-record-sound"),
        Action::RecordScreen => crate::fl!("action-record-screen"),
        Action::RecordCamera => crate::fl!("action-record-camera"),
        Action::Settings => crate::fl!("action-settings"),
        _ => String::new(),
    }
}

/// On Linux, the app id desktops match windows and launchers by.
#[cfg(target_os = "linux")]
fn platform_settings() -> PlatformSpecific {
    PlatformSpecific {
        application_id: APP_ID.to_owned(),
        ..PlatformSpecific::default()
    }
}

/// On macOS, the title bar is transparent over plaa's own chrome, which
/// runs up behind it.
#[cfg(target_os = "macos")]
fn platform_settings() -> PlatformSpecific {
    PlatformSpecific {
        titlebar_transparent: true,
        fullsize_content_view: true,
        ..PlatformSpecific::default()
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[allow(clippy::default_constructed_unit_structs)]
fn platform_settings() -> PlatformSpecific {
    PlatformSpecific::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_fit_the_video_and_a_screen() {
        assert_eq!(
            fitted_window(640, 360, 16.0 / 9.0, 0, true, WINDOW_ROOM),
            Size::new(640.0, 360.0)
        );
        let big = fitted_window(3840, 2160, 16.0 / 9.0, 0, true, WINDOW_ROOM);
        assert!(big.width <= 1280.0 && big.height <= 800.0);
        let portrait = fitted_window(1920, 1080, 16.0 / 9.0, 1, true, WINDOW_ROOM);
        assert!(portrait.height > portrait.width);
        // Picture in picture is small, yet no smaller than a window gets.
        let pip = fitted_window(3840, 2160, 16.0 / 9.0, 0, true, PIP_ROOM);
        assert_eq!(pip, Size::new(400.0, 240.0));
    }

    #[test]
    fn screenshot_names_are_safe() {
        assert_eq!(
            screenshot_name("b:c?.mkv", Duration::from_secs(3723)),
            "b_c_ 1.02.03.png"
        );
        assert_eq!(
            screenshot_name("https://example.com/live.m3u8", Duration::from_secs(5)),
            "live 0.00.05.png"
        );
    }
}

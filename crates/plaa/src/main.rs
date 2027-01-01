// Release builds on Windows open no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod activation;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
mod android_media;

mod app;
mod awake;
#[cfg(target_os = "ios")]
mod awake_ios;
mod control;
mod default_app;
#[cfg(windows)]
mod desktop_windows;
mod dialog;
#[cfg(target_os = "ios")]
mod dialog_ios;
mod edit_bar;
mod editing;
#[cfg(mobile)]
mod fontconfig;
#[cfg(target_os = "ios")]
mod fonts_ios;
mod format;
mod i18n;
#[cfg(unix)]
mod instance;
#[cfg(windows)]
#[path = "instance_windows.rs"]
mod instance;
#[cfg(target_vendor = "apple")]
mod library_copies;
#[cfg(target_os = "macos")]
mod library_macos;
#[cfg(target_os = "macos")]
mod login_macos;
mod mcp;
mod media;
#[cfg(target_os = "macos")]
mod menu_macos;
#[cfg(target_os = "linux")]
mod mpris;
mod network;
#[cfg(target_vendor = "apple")]
mod now_playing_apple;
#[cfg(target_os = "ios")]
mod open_ios;
#[cfg(target_os = "macos")]
mod open_macos;
mod phone;
#[cfg_attr(target_vendor = "apple", path = "phone_tls_apple.rs")]
mod phone_tls;
#[cfg(target_os = "ios")]
mod pip_ios;
mod playlist;
mod prism;
mod recorder;
mod safe_area;
#[cfg(target_os = "ios")]
mod safe_area_ios;
#[cfg(target_os = "macos")]
mod sandbox_macos;
#[cfg(target_os = "linux")]
mod screen_share;
#[cfg(windows)]
mod screens_windows;
mod screenshot;
mod settings_view;
#[cfg(target_os = "linux")]
mod sharing;
mod shortcuts;
#[cfg(windows)]
mod smtc_windows;
mod spinner;
#[cfg(windows)]
mod store_windows;
mod swipe;
mod timeline;
#[cfg(target_os = "macos")]
mod title_bar_macos;
#[cfg(target_os = "linux")]
mod tray;
mod update;
mod video;
mod visualizer;
mod watch;
mod window;

use std::sync::{Mutex, OnceLock, PoisonError};

use iced::futures::StreamExt;
use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use scramble_media::Source;
use scramble_ui::{font, omarchy};

/// Events from other threads, delivered through a subscription.
#[derive(Debug, Clone)]
pub enum External {
    /// Another launch of plaa, or the system, asked to play these.
    OpenSources(Vec<Source>),
    OmarchyThemeChanged,
    #[cfg(target_os = "android")]
    Accent,
    /// Another app comes to the front, and the system may end plaa without a word.
    #[cfg(mobile)]
    Leaving,
    /// The picture went to a small window over other apps, or came back; `closed` there.
    #[cfg(mobile)]
    Floating {
        floating: bool,
        closed: bool,
    },
    /// What a window's player says.
    Player(iced::window::Id, scramble_media::Event),
    /// The files dropped on a window have all arrived.
    DropsGathered(iced::window::Id),
    /// A picture for a window's timeline.
    /// A picture of window's file, 0, or of another its edit takes from.
    Thumbnail(iced::window::Id, usize, scramble_media::Thumbnail),
    /// The AVB network changed, as plaa's controller sees it.
    Avb,
    /// avb-endpointd took a change to its sharing settings.
    #[cfg(target_os = "linux")]
    Sharing,
    /// The waveform of a window's sound file, as far as it is read.
    Waveform(
        iced::window::Id,
        std::sync::Arc<scramble_media::waveform::Shape>,
    ),
    /// Media keys or the desktop asked something of what plays.
    Media(media::Command),
    /// What a window's recording says.
    Recorded(iced::window::Id, scramble_media::record::RecordEvent),
    /// The dot in the tray was clicked: the recording that hides stops.
    StopHidden,
    /// What a window's export says.
    Export(iced::window::Id, scramble_media::export::ExportEvent),
    /// How far an agent's call working in a window has come, from 0 to 1;
    /// none once it is done.
    Work(iced::window::Id, Option<f64>),
    /// The encoder an export of this format, size and depth would use,
    /// once found.
    Encoder(
        (scramble_media::export::Format, (u32, u32), bool),
        Option<scramble_media::export::Encoder>,
    ),
    /// Something dragged over or dropped on a window, on Wayland.
    #[cfg(target_os = "linux")]
    Drag(smithay_clipboard::dnd::DragEvent),
    /// The system asked plaa to quit, as at logout or shutdown.
    #[cfg(unix)]
    Terminate,
    /// A launcher asked through the bus for plaa to show itself.
    #[cfg(target_os = "linux")]
    Activate,
    /// plaa was opened again as it ran, from the Dock or Finder.
    #[cfg(target_os = "macos")]
    Reopen,
    /// The bus started plaa a while ago, to show a stream connected to
    /// this computer: it quits if none came.
    WokenIdle,
    /// An item of the macOS menu bar was chosen.
    #[cfg(target_os = "macos")]
    Menu(shortcuts::Action),
    /// A request on the control channel, from `plaa --mcp` or another
    /// program.
    Control(control::Call),
    /// The renderers on the network, as a search found them.
    CastFound(Vec<plaa_cast::Renderer>),
    /// What a window's cast, of this generation, tells.
    Cast(iced::window::Id, u64, plaa_cast::Event),
    /// What a window's assistant chat, or a tool it called, says.
    Assistant(iced::window::Id, app::assistant::Heard),
    /// What the page phones send files from tells.
    Phone(phone::Event),
}

static EXTERNAL_EVENTS: Mutex<Option<UnboundedReceiver<External>>> = Mutex::new(None);
static EXTERNAL_SENDER: OnceLock<UnboundedSender<External>> = OnceLock::new();
/// plaa's name on the session bus, for as long as it runs.
#[cfg(target_os = "linux")]
static ACTIVATION: OnceLock<Option<activation::Service>> = OnceLock::new();

/// Whether plaa holds its name on the session bus, by which avb-endpointd
/// wakes it.
pub(crate) fn holds_bus_name() -> bool {
    #[cfg(target_os = "linux")]
    {
        ACTIVATION.get().is_some_and(Option::is_some)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// How long plaa, started by the bus to show a stream connected to this
/// computer, waits for one before it quits: its controller finds its
/// entity and the binding in a few seconds.
const WOKEN_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

#[cfg(target_os = "android")]
pub fn running() -> bool {
    EXTERNAL_SENDER.get().is_some()
}

/// Sends `event` to the app from any thread.
pub fn post(event: External) {
    if let Some(sender) = EXTERNAL_SENDER.get() {
        let _ = sender.unbounded_send(event);
    }
}

static REDRAW_SENDER: OnceLock<UnboundedSender<()>> = OnceLock::new();
/// A redraw is asked for and not yet made, so asks meanwhile wait for it.
static REDRAW_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Draws every window again soon, from any thread, without the interface
/// being rebuilt: a live picture is ready to show.
pub fn redraw() {
    if !REDRAW_ASKED.swap(true, std::sync::atomic::Ordering::AcqRel)
        && let Some(sender) = REDRAW_SENDER.get()
    {
        let _ = sender.unbounded_send(());
    }
}

/// The task that makes the redraws `redraw` asks for, as the app starts.
pub fn redraws<T: Send + 'static>() -> iced::Task<T> {
    let (sender, receiver) = mpsc::unbounded();
    if REDRAW_SENDER.set(sender).is_err() {
        return iced::Task::none();
    }
    iced::Task::run(receiver, |()| ()).then(|()| {
        REDRAW_ASKED.store(false, std::sync::atomic::Ordering::Release);
        iced_runtime::task::effect(iced_runtime::Action::Window(
            iced_runtime::window::Action::RedrawAll,
        ))
    })
}

/// Opens the control channel, whose calls the app answers; only the
/// plaa that owns the single-instance socket does. plaa runs without it
/// if it cannot be opened.
fn serve_control() {
    let opened = control::address()
        .and_then(|address| control::serve(address, |call| post(External::Control(call))));
    if let Err(error) = opened {
        eprintln!("plaa: running without the control channel: {error}");
    }
}

/// Hands the receiver to the subscription once.
fn external_events() -> impl iced::futures::Stream<Item = External> {
    let receiver = EXTERNAL_EVENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    iced::futures::stream::iter(receiver).flatten()
}

/// Whether the Microsoft Store installed this plaa, and so updates it.
pub(crate) fn from_store() -> bool {
    #[cfg(windows)]
    {
        store_windows::family_name().is_some()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn version() -> String {
    let build = if plaa_store::paths::PRODUCTION {
        concat!(" (", env!("PLAA_COMMIT"), ")")
    } else {
        concat!(
            " (dev build, ",
            env!("PLAA_COMMIT"),
            ", ",
            env!("PLAA_BUILT"),
            " UTC)"
        )
    };
    let libass = scramble_media::libass_version()
        .map(|version| format!(", libass {version}"))
        .unwrap_or_default();
    let store = if from_store() {
        ", Microsoft Store"
    } else {
        ""
    };
    format!(
        "plaa {}{build}, FFmpeg {}{libass}{store}",
        env!("CARGO_PKG_VERSION"),
        scramble_media::ffmpeg_version()
    )
}

/// Says whether plaa may use raw Ethernet, and which wired interfaces it
/// could send an AVB stream on, as packages are checked and for anyone
/// setting AVB up.
fn print_interfaces() {
    match avb_media::check_access() {
        Ok(()) => println!("raw Ethernet: ready"),
        Err(error) => println!("raw Ethernet: {error}"),
    }
    let interfaces = avb_media::interfaces();
    if interfaces.is_empty() {
        println!("no wired interfaces found");
    }
    let width = interfaces
        .iter()
        .map(|interface| interface.name.len())
        .max()
        .unwrap_or(0);
    let (can, cannot) = if cfg!(target_os = "macos") {
        (
            "AVB on, can send AVB streams",
            "AVB off in Audio MIDI Setup",
        )
    } else if cfg!(target_os = "linux") {
        (
            "PTP hardware clock, can send AVB streams",
            "no PTP hardware clock",
        )
    } else {
        ("can send AVB streams", "lists only")
    };
    for interface in interfaces {
        println!(
            "{:<width$}  {:<4}  {}",
            interface.name,
            if interface.up { "up" } else { "down" },
            if interface.can_send { can } else { cannot },
        );
    }
}

fn arguments() -> impl Iterator<Item = std::ffi::OsString> {
    let own = if cfg!(target_os = "android") {
        usize::MAX
    } else {
        1
    };
    std::env::args_os().skip(own)
}

#[cfg_attr(target_os = "android", allow(dead_code))]
fn main() -> iced::Result {
    #[cfg(target_os = "ios")]
    if let Some(home) = std::env::home_dir() {
        fontconfig::install(&home.join("Library/Caches"));
    }
    if let Some(code) = scramble_ui::update::run_helper(&update::APP) {
        std::process::exit(code);
    }
    #[cfg(windows)]
    attach_console();
    scramble_ui::input::remember_interface_thread();
    let mut sources = Vec::new();
    let mut options_done = false;
    // Started by the session bus, from plaa's D-Bus service file: no
    // window of its own until it is asked for one or a stream comes.
    let mut woken = false;
    // Started at login on a Mac by the agent plaa wrote while it took
    // calls, before foon: it goes at once.
    #[cfg(target_os = "macos")]
    let mut background = false;
    #[cfg(not(target_os = "macos"))]
    let background = false;
    for argument in arguments() {
        let text = argument.to_string_lossy().into_owned();
        // As a launcher passes for a field it left empty.
        if text.is_empty() {
            continue;
        }
        if !options_done {
            match text.as_str() {
                "-h" | "--help" => {
                    println!("{}", fl!("usage-help"));
                    return Ok(());
                }
                "-V" | "--version" => {
                    println!("{}", version());
                    return Ok(());
                }
                "--interfaces" => {
                    print_interfaces();
                    return Ok(());
                }
                "--mcp" => {
                    if let Err(error) = mcp::run() {
                        eprintln!("plaa: {error}");
                        std::process::exit(1);
                    }
                    return Ok(());
                }
                "--gapplication-service" => {
                    woken = true;
                    continue;
                }
                #[cfg(target_os = "macos")]
                login_macos::BACKGROUND => {
                    background = true;
                    continue;
                }
                "--" => {
                    options_done = true;
                    continue;
                }
                option if option.starts_with('-') && option.len() > 1 => {
                    eprintln!("plaa: unknown option {option}\n\n{}\n", fl!("usage-help"));
                    std::process::exit(2);
                }
                _ => {}
            }
        }
        sources.push(match argument.to_str() {
            Some(text) => Source::parse(text),
            None => Source::File(argument.into()),
        });
    }
    // Before anything looks for a sound device, so cpal reaches the sound
    // server and not ALSA behind it.
    #[cfg(target_os = "linux")]
    scramble_media::pulse_cookie::ensure();

    let (sender, receiver) = mpsc::unbounded();
    let _ = EXTERNAL_SENDER.set(sender);
    #[cfg(target_os = "android")]
    sources.extend(android::take_early());

    #[cfg(unix)]
    if let Some(socket) =
        plaa_store::paths::runtime_dir().map(|dir| dir.join(instance::SOCKET_NAME))
    {
        match instance::claim_or_forward(&socket, &sources) {
            Ok(instance::Role::Forwarded) => return Ok(()),
            Ok(instance::Role::Primary(listener)) => {
                listener.spawn(|sources| post(External::OpenSources(sources)));
                serve_control();
            }
            Err(error) => eprintln!("plaa: running without single instance: {error}"),
        }
    }
    #[cfg(windows)]
    match instance::claim_or_forward(&instance::pipe_name(), &sources) {
        Ok(instance::Role::Forwarded) => return Ok(()),
        Ok(instance::Role::Primary(listener)) => {
            listener.spawn(|sources| post(External::OpenSources(sources)));
            serve_control();
        }
        Err(error) => eprintln!("plaa: running without single instance: {error}"),
    }

    #[cfg(windows)]
    if !desktop_windows::is_visible() {
        eprintln!("plaa: there is no desktop here to open a window on");
        return Ok(());
    }

    // Files dropped on windows on Wayland, where winit gives none.
    #[cfg(target_os = "linux")]
    {
        use smithay_clipboard::dnd;
        dnd::set_accepted_mimes(vec![dnd::URI_LIST_MIME.to_owned()]);
        dnd::set_drag_handler(|event| post(External::Drag(event)));
    }

    #[cfg(target_vendor = "apple")]
    library_copies::forget();
    #[cfg(target_os = "ios")]
    {
        now_playing_apple::prepare_sound();
        safe_area_ios::watch_keyboard();
        safe_area_ios::watch_leaving();
        open_ios::install(|files| {
            post(External::OpenSources(
                files.into_iter().map(Source::File).collect(),
            ));
        });
    }
    #[cfg(target_os = "macos")]
    if plaa_store::paths::APP_STORE {
        sandbox_macos::restore();
    }
    #[cfg(target_os = "macos")]
    {
        menu_macos::leave_out_system_full_screen();
        menu_macos::set_handler(|action| post(External::Menu(action)));
        open_macos::install(
            |files| {
                post(External::OpenSources(
                    files.into_iter().map(Source::File).collect(),
                ));
            },
            || post(External::Reopen),
        );
    }

    let omarchy_dir = omarchy::current_theme_dir();
    if let Some(dir) = omarchy_dir.clone() {
        omarchy::watch(dir, || post(External::OmarchyThemeChanged));
    }
    *EXTERNAL_EVENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(receiver);
    #[cfg(unix)]
    watch_signals();

    // Under its name on the bus, which D-Bus starts it by, as
    // avb-endpointd does when a stream is connected to this computer.
    #[cfg(target_os = "linux")]
    let _ = ACTIVATION.set(activation::start(|asked| {
        post(match asked {
            activation::Asked::Activate => External::Activate,
            activation::Asked::Open(sources) => External::OpenSources(sources),
            // plaa follows what is connected to it as it runs.
            activation::Asked::Connected => External::Avb,
        });
    }));
    if woken {
        std::thread::spawn(|| {
            std::thread::sleep(WOKEN_WAIT);
            post(External::WokenIdle);
        });
    }
    #[cfg(target_os = "macos")]
    login_macos::remove();
    if background {
        post(External::WokenIdle);
    }

    iced::daemon(
        move || app::Plaa::boot(sources.clone(), omarchy_dir.clone(), woken || background),
        app::Plaa::update,
        app::Plaa::view,
    )
    .settings(iced::Settings {
        fonts: font::files().chain(system_fonts()).collect(),
        default_font: font::TEXT,
        default_text_size: font::DEFAULT_SIZE.into(),
        antialiasing: true,
        ..iced::Settings::default()
    })
    .title(app::Plaa::title)
    .theme(app::Plaa::theme)
    .subscription(app::Plaa::subscription)
    .run()
}

/// SIGTERM, SIGINT and SIGHUP, as at logout or shutdown or from the
/// terminal plaa was started in, quit it as its Quit does, without asking,
/// so its entity departs and its stream is withdrawn rather than left for
/// the network to time out. A second one ends it at once.
#[cfg(unix)]
fn watch_signals() {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
    let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT, SIGHUP]) else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("signals".into())
        .spawn(move || {
            let mut signals = signals.forever();
            if signals.next().is_some() {
                post(External::Terminate);
            }
            if let Some(signal) = signals.next() {
                std::process::exit(128 + signal);
            }
        });
}

/// Writes `--help` and `--version` output to the terminal plaa was
/// started from: an app without a console window has nowhere else to
/// print.
#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: takes no pointers; fails harmlessly when there is no parent
    // console or one is already attached.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(target_os = "android")]
use android::fonts as system_fonts;

#[cfg(not(target_os = "android"))]
fn system_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    Vec::new()
}

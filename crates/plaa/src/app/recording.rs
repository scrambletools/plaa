//! Recording sound or the screen in a window of its own: opening it, its
//! controls, and naming and playing the recording once it is saved.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::operation;
use iced::{Element, Size, Task, window};
use scramble_media::call::FULL_SIZE;
use scramble_media::capture::{Capture, VideoEncoding};
use scramble_media::export::{self, Format, Sound};
use scramble_media::record::{Microphone, RecordEvent};
use scramble_media::{Quality, Source};

use super::{Content, Message, Opening, Plaa};
use crate::External;
use crate::playlist::Playlist;
use crate::recorder::{self, Recorder, RecorderControl};
use crate::shortcuts::Action;
use crate::window::Control;

/// The recording window's size.
const RECORDER_SIZE: Size = Size::new(440.0, 460.0);
/// The screen recording window's size, with room for what is shared.
const SCREEN_RECORDER_SIZE: Size = Size::new(440.0, 540.0);
/// The camera recording window's size: the picture, and the controls
/// below it.
const CAMERA_RECORDER_SIZE: Size = Size::new(720.0, 760.0);
/// How long a window takes to close out of the way of a screen recording
/// before it begins.
const HIDING: Duration = Duration::from_millis(800);

/// A screen recording whose window closed so as not to be in it.
pub(super) struct Hidden {
    /// The window it was in, which its events name.
    window: window::Id,
    recorder: Box<Recorder>,
    /// The dot in the tray that stops it.
    #[cfg(target_os = "linux")]
    _tray: Option<crate::tray::Tray>,
}

/// The screens and windows plaa offers to record, where it lists them
/// itself, or why it cannot, as when macOS does not let it record.
#[cfg(any(windows, target_os = "macos"))]
fn offered_list() -> Result<Vec<recorder::Offered>, String> {
    #[cfg(windows)]
    return Ok(crate::screens_windows::offered());
    #[cfg(target_os = "macos")]
    {
        use scramble_media::capture::Target;
        let shareable = scramble_media::capture::shareable()?;
        let screens = shareable
            .iter()
            .filter(|shareable| matches!(shareable.target, Target::Screen(_)))
            .count();
        Ok(shareable
            .into_iter()
            .map(|shareable| match shareable.target {
                Target::Screen(number) => {
                    let shown = number + 1;
                    recorder::Offered {
                        id: u64::from(number),
                        window: false,
                        name: match (screens > 1, shareable.main) {
                            (false, _) => crate::fl!("record-screen-whole"),
                            (true, true) => crate::fl!("record-screen-main", number = shown),
                            (true, false) => crate::fl!("record-screen-number", number = shown),
                        },
                    }
                }
                Target::Window(id) => recorder::Offered {
                    id,
                    window: true,
                    name: shareable.name,
                },
            })
            .collect())
    }
}

/// What recording `offered` takes: its capture, or why it would not open.
#[cfg(any(windows, target_os = "macos"))]
fn offered_screen(offered: recorder::Offered) -> recorder::Screen {
    use scramble_media::capture::Target;
    let target = if offered.window {
        Target::Window(offered.id)
    } else {
        Target::Screen(offered.id as u32)
    };
    recorder::Screen {
        capture: Capture::open(target),
        window: offered.window,
        offered: Some(offered),
        camera: None,
        full: false,
    }
}

/// What recording `camera` takes: its pictures, the largest it has up to
/// 4K when `full`, or why they would not come.
fn camera_screen(camera: scramble_media::capture::Camera, full: bool) -> recorder::Screen {
    recorder::Screen {
        capture: if full {
            Capture::camera_up_to(&camera, FULL_SIZE)
        } else {
            Capture::camera(&camera)
        },
        window: false,
        offered: None,
        camera: Some(camera),
        full,
        #[cfg(any(target_os = "linux", target_os = "android"))]
        _sharing: None,
    }
}

/// Whether a dot in the tray can stop a hidden recording.
fn tray_shows() -> bool {
    #[cfg(target_os = "linux")]
    return crate::tray::available();
    #[cfg(not(target_os = "linux"))]
    false
}

/// Starts recording `recorder`'s screen as `encoding` says, `after` from
/// now, saving it in `folder`; window `id` hears when it is saved.
fn record_screen(
    recorder: &mut Recorder,
    id: window::Id,
    encoding: VideoEncoding,
    folder: &std::path::Path,
    after: Duration,
) -> Result<(), String> {
    let camera = recorder
        .screen
        .as_ref()
        .is_some_and(|screen| screen.camera.is_some());
    let name = if camera {
        crate::fl!("record-camera-file-name")
    } else {
        crate::fl!("record-screen-file-name")
    };
    let name = format!("{name}.mp4");
    let microphone = recorder
        .microphone
        .as_ref()
        .and_then(|microphone| microphone.as_ref().ok());
    let Some(capture) = recorder
        .screen
        .as_mut()
        .and_then(|screen| screen.capture.as_mut().ok())
    else {
        return Ok(());
    };
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let destination = crate::screenshot::unused(&folder.join(name));
    capture.record(microphone, encoding, destination, after, move |event| {
        crate::post(External::Recorded(id, event))
    })
}

#[cfg(target_os = "android")]
fn ask_first(
    id: window::Id,
    action: Action,
    permissions: &'static [&'static str],
) -> Option<Task<Message>> {
    (!crate::android::allowed(permissions)).then(|| {
        Task::perform(crate::android::ask(permissions), move |()| {
            Message::Answered(id, action)
        })
    })
}

impl Plaa {
    /// Opens a recording window: a new one, which takes the place of
    /// window `id` where that shows the start view.
    pub(super) fn open_recorder(&mut self, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "android")]
        if let Some(ask) = ask_first(id, Action::RecordSound, &[crate::android::MICROPHONE]) {
            return ask;
        }
        self.open_sound_recorder(id)
    }

    /// Closes what plays in the one window before `action` opens the microphone, as iOS may end an app that does both.
    fn quiet_first(&mut self, id: window::Id, action: Action) -> Option<Task<Message>> {
        if !super::one_window() {
            return None;
        }
        let Content::Player(playing) = &self.windows.get(&id)?.content else {
            return None;
        };
        let player = playing.player.clone();
        self.back_to_start(id);
        let (closed, closes) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            close_last(player, CLOSING);
            let _ = closed.send(());
        });
        Some(Task::perform(closes, move |_| {
            Message::Answered(id, action)
        }))
    }

    pub(super) fn open_sound_recorder(&mut self, id: window::Id) -> Task<Message> {
        if let Some(quiet) = self.quiet_first(id, Action::RecordSound) {
            return quiet;
        }
        let recorder = Recorder::open(self.settings.microphone.as_deref());
        self.show_recorder(id, recorder, RECORDER_SIZE).1
    }

    /// How much louder the recording input is taken, in decibels, as
    /// Settings keep it for that input.
    pub(super) fn gain(&self) -> f32 {
        let input = self.settings.microphone.as_deref().unwrap_or_default();
        self.settings.input_gains.get(input).copied().unwrap_or(0.0)
    }

    /// Shows `recorder` in window `id` if it shows a recorder that is not
    /// recording, else in a new window, which takes the place of `id`
    /// where that shows the start view, as triib and prev open what they
    /// show at its own size rather than resize a window to it: the
    /// window, and the task opening or resizing it.
    fn show_recorder(
        &mut self,
        id: window::Id,
        recorder: Recorder,
        size: Size,
    ) -> (window::Id, Task<Message>) {
        if let Some(microphone) = recorder.microphone() {
            microphone.set_gain(self.gain());
            microphone.set_leveled(self.settings.level_automatically);
        }
        let recorder = Box::new(recorder);
        self.input_devices = scramble_media::record::input_devices();
        if let Some(window) = self.windows.get_mut(&id)
            && match &window.content {
                Content::Recorder(shown) => !shown.is_recording() && !shown.saving,
                Content::Start | Content::Player(_) => false,
            }
        {
            window.content = Content::Recorder(recorder);
            return (id, super::resize(id, size));
        }
        let start = self
            .windows
            .get(&id)
            .is_some_and(|window| matches!(window.content, Content::Start));
        let (opened, task) = self.new_window(size);
        if let Some(window) = self.windows.get_mut(&opened) {
            window.content = Content::Recorder(recorder);
        }
        if start {
            let close = self.close_replaced(id, opened);
            return (opened, Task::batch([task, close]));
        }
        (opened, task)
    }

    /// Asks the system what screen or window to record, for window `id`;
    /// on Windows and macOS, a window opens to record the main screen,
    /// with a menu of the others and of windows.
    pub(super) fn open_screen_recorder(&mut self, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "linux")]
        return Task::perform(crate::screen_share::share(), move |result| {
            Message::ScreenShared(id, result)
        });
        #[cfg(any(windows, target_os = "macos"))]
        {
            self.offers = match offered_list() {
                Ok(offers) => offers,
                Err(error) => {
                    self.notify(id, crate::fl!("notice-record-failed", error = error));
                    return Task::none();
                }
            };
            let Some(first) = self.offers.first().cloned() else {
                return Task::none();
            };
            let sound = self
                .settings
                .screen_sound
                .then_some(self.settings.microphone.as_deref());
            let recorder = Recorder::screen(offered_screen(first), sound);
            self.show_recorder(id, recorder, SCREEN_RECORDER_SIZE).1
        }
        #[cfg(target_os = "android")]
        {
            use crate::android::{MICROPHONE, NOTIFICATIONS};
            let permissions: &'static [&'static str] = if self.settings.screen_sound {
                &[NOTIFICATIONS, MICROPHONE]
            } else {
                &[NOTIFICATIONS]
            };
            if let Some(ask) = ask_first(id, Action::RecordScreen, permissions) {
                return ask;
            }
            self.share_screen(id)
        }
        #[cfg(target_os = "ios")]
        {
            let _ = id;
            Task::none()
        }
    }

    #[cfg(target_os = "android")]
    pub(super) fn share_screen(&mut self, id: window::Id) -> Task<Message> {
        let sound =
            self.settings.screen_sound && crate::android::allowed(&[crate::android::MICROPHONE]);
        // Android shares the screen once for each time it is asked.
        if let Some(window) = self.windows.get_mut(&id)
            && let Content::Recorder(recorder) = &mut window.content
        {
            recorder.screen = None;
        }
        Task::perform(crate::android::share_screen(sound), move |shared| {
            Message::ScreenShared(id, shared)
        })
    }

    #[cfg(target_os = "android")]
    pub(super) fn screen_shared(&mut self, id: window::Id, shared: bool) -> Task<Message> {
        if !shared {
            return Task::none();
        }
        let (capture, sharing) = crate::android::shared_screen();
        let screen = recorder::Screen {
            capture: Ok(capture),
            window: false,
            offered: None,
            camera: None,
            full: false,
            _sharing: Some(sharing),
        };
        let sound = (self.settings.screen_sound
            && crate::android::allowed(&[crate::android::MICROPHONE]))
        .then_some(self.settings.microphone.as_deref());
        let recorder = Recorder::screen(screen, sound);
        self.show_recorder(id, recorder, SCREEN_RECORDER_SIZE).1
    }

    /// What the system shared for window `id` to record: a recording
    /// window opens for it.
    #[cfg(target_os = "linux")]
    pub(super) fn screen_shared(
        &mut self,
        id: window::Id,
        result: Result<Option<crate::screen_share::Shared>, String>,
    ) -> Task<Message> {
        let sharing = match result {
            Ok(Some(shared)) => shared.take(),
            Ok(None) => None,
            Err(error) => {
                self.notify(id, crate::fl!("notice-record-failed", error = error));
                None
            }
        };
        let Some(mut sharing) = sharing else {
            return Task::none();
        };
        let capture = match sharing.stream() {
            Some((fd, node)) => scramble_media::capture::Capture::open(fd, node),
            None => Err(String::new()),
        };
        let screen = recorder::Screen {
            capture,
            window: sharing.window,
            offered: None,
            camera: None,
            full: false,
            _sharing: Some(sharing),
        };
        let sound = self
            .settings
            .screen_sound
            .then_some(self.settings.microphone.as_deref());
        let recorder = Recorder::screen(screen, sound);
        self.show_recorder(id, recorder, SCREEN_RECORDER_SIZE).1
    }

    /// Opens a camera recording window: the camera Settings chose, or the
    /// first there is, showing its picture.
    pub(super) fn open_camera_recorder(&mut self, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "android")]
        {
            use crate::android::{CAMERA, MICROPHONE};
            let permissions: &'static [&'static str] = if self.settings.camera_sound {
                &[CAMERA, MICROPHONE]
            } else {
                &[CAMERA]
            };
            if let Some(ask) = ask_first(id, Action::RecordCamera, permissions) {
                return ask;
            }
        }
        self.show_camera_recorder(id)
    }

    pub(super) fn show_camera_recorder(&mut self, id: window::Id) -> Task<Message> {
        if self.settings.camera_sound
            && let Some(quiet) = self.quiet_first(id, Action::RecordCamera)
        {
            return quiet;
        }
        self.cameras = scramble_media::capture::cameras();
        let chosen = self
            .settings
            .camera
            .as_ref()
            .and_then(|wanted| self.cameras.iter().find(|camera| camera.id == *wanted))
            .or(self.cameras.first())
            .cloned();
        let Some(camera) = chosen else {
            self.notify(id, crate::fl!("notice-no-camera"));
            return Task::none();
        };
        let sound = self
            .settings
            .camera_sound
            .then_some(self.settings.microphone.as_deref());
        let recorder = Recorder::screen(camera_screen(camera, self.camera_full()), sound);
        self.show_recorder(id, recorder, CAMERA_RECORDER_SIZE).1
    }

    /// The format and quality recordings are made in, as Settings say,
    /// where this system can encode it.
    fn recording_sound(&self) -> (Sound, u32) {
        let sound = Sound::from_key(&self.settings.recording_format)
            .filter(|sound| sound.available())
            .unwrap_or(Sound::Aac);
        let quality = Some(self.settings.recording_quality)
            .filter(|quality| sound.qualities().contains(quality))
            .unwrap_or(sound.usual_quality());
        (sound, quality)
    }

    /// The format screen recordings are made in, as Settings say.
    fn recording_video(&self) -> Format {
        Format::from_key(&self.settings.screen_format)
            .filter(|format| Format::VIDEO.contains(format))
            .unwrap_or(Format::H264)
    }

    /// Whether cameras open for their largest pictures: as Settings say,
    /// where an encoder here takes pictures that large.
    fn camera_full(&self) -> bool {
        let (width, height) = FULL_SIZE;
        let takes = |size| {
            let hardware = self.settings.hardware_decoding;
            export::encoder(self.recording_video(), size, false, hardware).is_some()
        };
        // A phone held upright gives upright pictures.
        self.settings.camera_full
            && takes((width, height))
            && (!cfg!(any(target_os = "android", target_os = "ios")) || takes((height, width)))
    }

    /// Opens the cameras shown again where Settings now want another size
    /// of them; a recording keeps its own.
    pub(crate) fn fit_cameras(&mut self) {
        let full = self.camera_full();
        for window in self.windows.values_mut() {
            let Content::Recorder(recorder) = &mut window.content else {
                continue;
            };
            if recorder.is_recording() || recorder.saving {
                continue;
            }
            let Some(camera) = recorder
                .screen
                .as_ref()
                .filter(|screen| screen.full != full)
                .and_then(|screen| screen.camera.clone())
            else {
                continue;
            };
            // It closes before it opens again.
            recorder.screen = None;
            recorder.preview = None;
            recorder.screen = Some(camera_screen(camera, full));
        }
    }

    pub(super) fn recorder_view<'a>(
        &'a self,
        id: window::Id,
        recorder: &'a Recorder,
        close_button: bool,
    ) -> Element<'a, Message> {
        let (sound, quality) = self.recording_sound();
        recorder::view(
            recorder,
            &recorder::Context {
                devices: &self.input_devices,
                chosen: self.settings.microphone.as_deref(),
                sound,
                quality,
                video: self.recording_video(),
                rate: self.settings.screen_rate,
                gain: self.gain(),
                leveled: self.settings.level_automatically,
                offers: &self.offers,
                cameras: &self.cameras,
                close_button,
                avb: self.avb.as_ref().map(|_| self.avb_snapshot.clone()),
                assistant_open: self
                    .windows
                    .get(&id)
                    .and_then(|window| window.assistant.as_ref())
                    .is_some_and(|panel| panel.open),
            },
        )
        .map(move |control| Message::Recorder(id, control))
    }

    /// The toolbar tools of recording window `id`, as a player window's: a
    /// menu opening or closing, or what it chose, which closes it; the
    /// Network Audio sheet and the assistant's panel, the window widening
    /// for them.
    fn recorder_menu(&mut self, id: window::Id, control: Control) -> Task<Message> {
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        let Content::Recorder(recorder) = &mut window.content else {
            return Task::none();
        };
        match control {
            Control::Menu(menu, open) => {
                recorder.menu = open.then_some(menu);
                Task::none()
            }
            Control::AvbChoose(listener) => {
                recorder.listener = Some(listener);
                Task::none()
            }
            Control::ToggleNetwork => {
                recorder.network = !recorder.network;
                // The side has room for one panel: the assistant's closes,
                // and the sheet takes its place.
                let mut wider = scramble_ui::component::SIDE_SHEET_WIDTH;
                if !recorder.network {
                    wider = -wider;
                } else if let Some(panel) = window.assistant.as_mut().filter(|panel| panel.open) {
                    panel.open = false;
                    wider -= super::assistant::PANEL_WIDTH;
                }
                widen(id, window.size, wider)
            }
            Control::ToggleAssistant => {
                let was_open = window.assistant.as_ref().is_some_and(|panel| panel.open);
                let size = window.size;
                let mut wider = super::assistant::PANEL_WIDTH;
                if was_open {
                    wider = -wider;
                } else if recorder.network {
                    // The Network Audio sheet gives the assistant its place.
                    recorder.network = false;
                    wider -= scramble_ui::component::SIDE_SHEET_WIDTH;
                }
                self.toggle_assistant(id).chain(widen(id, size, wider))
            }
            control => {
                recorder.menu = None;
                self.control(id, control)
            }
        }
    }

    /// The name window `id`'s finished recording is given: the one typed,
    /// or the one it was saved with. The window then plays it.
    fn named(&mut self, id: window::Id, keep: bool) -> Task<Message> {
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        let Content::Recorder(recorder) = &mut window.content else {
            return Task::none();
        };
        let Some(naming) = &mut recorder.naming else {
            return Task::none();
        };
        let path = if keep {
            naming.path.clone()
        } else {
            match renamed(&naming.path, &naming.name) {
                Ok(path) => path,
                Err(error) => {
                    naming.error = Some(error);
                    return Task::none();
                }
            }
        };
        recorder.naming = None;
        self.play_recording(id, path);
        Task::none()
    }

    pub(super) fn recorder_control(
        &mut self,
        id: window::Id,
        control: RecorderControl,
    ) -> Task<Message> {
        match control {
            RecorderControl::Settings => return self.perform(id, Action::Settings),
            RecorderControl::Close => return self.close_window(id),
            RecorderControl::Window(control) => return self.recorder_menu(id, control),
            RecorderControl::Rename => return self.named(id, false),
            RecorderControl::KeepName => return self.named(id, true),
            RecorderControl::Reshare => return self.open_screen_recorder(id),
            // Windows and cameras come and go: the menu lists them as
            // they are.
            RecorderControl::Choosing(true) => {
                let camera = self.windows.get(&id).is_some_and(|window| {
                    matches!(&window.content, Content::Recorder(recorder)
                        if recorder.screen.as_ref().is_some_and(|screen| screen.camera.is_some()))
                });
                if camera {
                    self.cameras = scramble_media::capture::cameras();
                }
                #[cfg(any(windows, target_os = "macos"))]
                if !camera && let Ok(offers) = offered_list() {
                    self.offers = offers;
                }
            }
            _ => {}
        }
        let sound = self.recording_sound();
        let video = self.recording_video();
        let (gains, leveled) = (
            self.settings.input_gains.clone(),
            self.settings.level_automatically,
        );
        let encoding = VideoEncoding {
            format: video,
            hardware: self.settings.hardware_decoding,
            rate: Some(self.settings.screen_rate).filter(|rate| *rate > 0),
        };
        let sound_folder = self.settings.sound_recordings.clone();
        let video_folder = self.settings.video_recordings.clone();
        let full = matches!(control, RecorderControl::Camera(_)) && self.camera_full();
        // One recording hides at a time.
        let can_hide = self.hidden.is_none();
        let Some(window) = self.windows.get_mut(&id) else {
            return Task::none();
        };
        let Content::Recorder(recorder) = &mut window.content else {
            return Task::none();
        };
        match control {
            RecorderControl::Toggle | RecorderControl::Hide if recorder.screen.is_some() => {
                if recorder.saving {
                    return Task::none();
                }
                if let Some(capture) = recorder.capture_mut()
                    && capture.is_recording()
                {
                    capture.stop();
                    recorder.saving = true;
                    return Task::none();
                }
                // A whole screen would show this window: it closes while
                // recording, once a warning has said how to stop then.
                // Space agrees, as the button does.
                let whole_screen = recorder
                    .screen
                    .as_ref()
                    .is_some_and(|screen| !screen.window && screen.camera.is_none());
                // macOS leaves plaa's own windows out of a screen's
                // recording, so nothing needs to hide there.
                let hides = whole_screen
                    && can_hide
                    && !super::one_window()
                    && cfg!(not(target_os = "macos"));
                let agreed =
                    recorder.warning.take().is_some() || matches!(control, RecorderControl::Hide);
                if hides && !agreed {
                    recorder.warning = Some(recorder::Warning { tray: tray_shows() });
                    return Task::none();
                }
                let after = if hides { HIDING } else { Duration::ZERO };
                match record_screen(recorder, id, encoding, &video_folder, after) {
                    Ok(()) if hides => {
                        recorder.hiding = true;
                        return window::close(id);
                    }
                    Ok(()) =>
                    {
                        #[cfg(target_os = "android")]
                        if whole_screen {
                            crate::android::move_to_background();
                        }
                    }
                    Err(error) => {
                        self.notify(id, crate::fl!("notice-record-failed", error = error));
                    }
                }
            }
            RecorderControl::Toggle => {
                // A recording being saved, or named, comes first.
                if recorder.saving {
                    return Task::none();
                }
                let Some(Ok(microphone)) = &mut recorder.microphone else {
                    return Task::none();
                };
                if microphone.is_recording() {
                    microphone.stop();
                    recorder.saving = true;
                    return Task::none();
                }
                let name = format!("{}.{}", crate::fl!("record-file-name"), sound.0.extension());
                let started = std::fs::create_dir_all(&sound_folder)
                    .map_err(|error| error.to_string())
                    .and_then(|()| {
                        let destination = crate::screenshot::unused(&sound_folder.join(name));
                        microphone.record(destination, sound, move |event| {
                            crate::post(External::Recorded(id, event));
                        })
                    });
                if let Err(error) = started {
                    self.notify(id, crate::fl!("notice-record-failed", error = error));
                }
            }
            RecorderControl::Cancel => recorder.warning = None,
            RecorderControl::Name(name) => {
                if let Some(naming) = &mut recorder.naming {
                    naming.name = name;
                    naming.error = None;
                }
            }
            RecorderControl::Choosing(open) => recorder.choosing = open,
            RecorderControl::Camera(camera) => {
                recorder.choosing = false;
                if recorder.is_recording() || recorder.saving {
                    return Task::none();
                }
                // The old camera closes before the new one opens.
                recorder.screen = None;
                recorder.preview = None;
                self.settings.camera = Some(camera.id.clone());
                recorder.screen = Some(camera_screen(camera, full));
                self.save_settings();
            }
            RecorderControl::Choose(offered) => {
                recorder.choosing = false;
                if recorder.is_recording() || recorder.saving {
                    return Task::none();
                }
                #[cfg(any(windows, target_os = "macos"))]
                {
                    recorder.screen = Some(offered_screen(offered));
                }
                #[cfg(not(any(windows, target_os = "macos")))]
                let _ = offered;
            }
            #[cfg(target_os = "android")]
            RecorderControl::Microphone(device)
                if !crate::android::allowed(&[crate::android::MICROPHONE]) =>
            {
                return Task::perform(
                    crate::android::ask(&[crate::android::MICROPHONE]),
                    move |()| Message::Recorder(id, RecorderControl::MicrophoneAnswered(device)),
                );
            }
            #[cfg(target_os = "android")]
            RecorderControl::MicrophoneAnswered(_)
                if !crate::android::allowed(&[crate::android::MICROPHONE]) =>
            {
                return Task::none();
            }
            RecorderControl::Microphone(device) | RecorderControl::MicrophoneAnswered(device) => {
                if recorder.is_recording() || recorder.saving {
                    return Task::none();
                }
                // The old device closes before the new one opens.
                recorder.microphone = None;
                recorder.retry = None;
                recorder.microphone = Some(Microphone::open(device.as_deref()));
                recorder.levels.clear();
                if let Some(microphone) = recorder.microphone() {
                    let input = device.as_deref().unwrap_or_default();
                    microphone.set_gain(gains.get(input).copied().unwrap_or(0.0));
                    microphone.set_leveled(leveled);
                }
                match &recorder.screen {
                    Some(screen) if screen.camera.is_some() => self.settings.camera_sound = true,
                    Some(_) => {
                        self.settings.screen_sound = true;
                        #[cfg(target_os = "android")]
                        crate::android::listen();
                    }
                    None => {}
                }
                self.settings.microphone = device;
                self.save_settings();
            }
            RecorderControl::Silent => {
                if recorder.is_recording() || recorder.saving {
                    return Task::none();
                }
                let camera = recorder
                    .screen
                    .as_ref()
                    .is_some_and(|screen| screen.camera.is_some());
                recorder.microphone = None;
                recorder.levels.clear();
                if camera {
                    self.settings.camera_sound = false;
                } else {
                    self.settings.screen_sound = false;
                }
                self.save_settings();
            }
            RecorderControl::Format(chosen) => {
                self.settings.recording_format = chosen.key().to_owned();
                if !chosen
                    .qualities()
                    .contains(&self.settings.recording_quality)
                {
                    self.settings.recording_quality = chosen.usual_quality();
                }
                self.save_settings();
            }
            RecorderControl::Quality(quality) => {
                self.settings.recording_quality = quality;
                self.save_settings();
            }
            RecorderControl::Gain(decibels) => {
                if let Some(microphone) = recorder.microphone() {
                    microphone.set_gain(decibels);
                }
                let input = self.settings.microphone.clone().unwrap_or_default();
                self.settings.input_gains.insert(input, decibels);
            }
            RecorderControl::GainSet => self.save_settings(),
            RecorderControl::Leveled(on) => {
                if let Some(microphone) = recorder.microphone() {
                    microphone.set_leveled(on);
                }
                self.settings.level_automatically = on;
                self.save_settings();
            }
            RecorderControl::Video(format) => {
                self.settings.screen_format = format.key().to_owned();
                self.save_settings();
                self.fit_cameras();
            }
            RecorderControl::Rate(rate) => {
                self.settings.screen_rate = rate;
                self.save_settings();
            }
            RecorderControl::Settings
            | RecorderControl::Close
            | RecorderControl::Reshare
            | RecorderControl::Hide
            | RecorderControl::Window(_)
            | RecorderControl::Rename
            | RecorderControl::KeepName => {}
        }
        Task::none()
    }

    /// Keeps recording window `id`'s recording once the window has
    /// closed, with a dot in the tray to stop it.
    pub(super) fn hide_recording(&mut self, id: window::Id, recorder: Box<Recorder>) {
        self.hidden = Some(Hidden {
            window: id,
            recorder,
            #[cfg(target_os = "linux")]
            _tray: crate::tray::Tray::show(
                crate::fl!("record-tray-title"),
                crate::fl!("record-tray-tip"),
                || crate::post(External::StopHidden),
            ),
        });
    }

    /// Stops the recording that hides, if there is one: its window shows
    /// again once it is saved.
    pub(super) fn stop_hidden(&mut self) -> bool {
        let Some(hidden) = &mut self.hidden else {
            return false;
        };
        if let Some(capture) = hidden.recorder.capture_mut()
            && capture.is_recording()
        {
            capture.stop();
            hidden.recorder.saving = true;
        }
        true
    }

    /// The recording that hides, if there is one.
    pub(super) fn hidden_recorder(&mut self) -> Option<&mut Recorder> {
        self.hidden.as_mut().map(|hidden| &mut *hidden.recorder)
    }

    /// Window `id` plays its recording, saved as `path`, if it still shows
    /// the recorder, and says where it was saved.
    fn play_recording(&mut self, id: window::Id, path: PathBuf) {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let folder = path
            .parent()
            .map(|folder| plaa_store::paths::shown(folder).display().to_string())
            .unwrap_or_default();
        let recording = match self.windows.get_mut(&id).map(|window| &mut window.content) {
            Some(Content::Recorder(recorder)) => {
                // The microphone closes before the player's sound opens.
                recorder.microphone = None;
                true
            }
            _ => false,
        };
        if recording && let Some(list) = Playlist::new(vec![Source::File(path)], 0) {
            self.open_player(
                id,
                list,
                Opening {
                    quality: Quality::Best,
                    page: None,
                    start: None,
                    paused: true,
                    moving_on: false,
                },
            );
        }
        self.notify(
            id,
            crate::fl!("notice-recorded", name = name, folder = folder),
        );
    }

    /// What window `id`'s recording says: once saved, the window asks its
    /// name, then plays it.
    pub(super) fn recorded(&mut self, id: window::Id, event: RecordEvent) -> Task<Message> {
        let RecordEvent::Finished(result) = event;
        // A recording that hid comes back in a window of its own, which
        // then plays it.
        let mut id = id;
        let mut task = Task::none();
        if self
            .hidden
            .as_ref()
            .is_some_and(|hidden| hidden.window == id)
            && let Some(hidden) = self.hidden.take()
        {
            let mut recorder = hidden.recorder;
            recorder.hiding = false;
            (id, task) = self.show_recorder(id, *recorder, SCREEN_RECORDER_SIZE);
        }
        match result {
            // A window still recording asks the recording's name first.
            Ok(path) => {
                if let Some(window) = self.windows.get_mut(&id)
                    && let Content::Recorder(recorder) = &mut window.content
                {
                    let name = path
                        .file_stem()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    recorder.naming = Some(recorder::Naming {
                        path,
                        name,
                        error: None,
                    });
                    recorder.menu = None;
                    return task
                        .chain(operation::focus(recorder::NAME_FIELD))
                        .chain(operation::select_all(recorder::NAME_FIELD));
                }
                self.play_recording(id, path);
            }
            Err(error) => {
                if let Some(window) = self.windows.get_mut(&id)
                    && let Content::Recorder(recorder) = &mut window.content
                {
                    recorder.saving = false;
                    if let Some(capture) = recorder.capture_mut() {
                        capture.ended();
                    } else if let Some(Ok(microphone)) = &mut recorder.microphone {
                        microphone.ended();
                    }
                }
                self.notify(id, crate::fl!("notice-record-failed", error = error));
            }
        }
        task
    }
}

/// How long what plays may take to close before a recorder opens anyway.
const CLOSING: Duration = Duration::from_secs(2);

/// Waits up to `most` until nothing else has `kept`, as the last frame drawn may, and drops it.
fn close_last<T>(mut kept: Arc<T>, most: Duration) {
    let began = Instant::now();
    loop {
        match Arc::try_unwrap(kept) {
            Ok(last) => return drop(last),
            Err(_) if began.elapsed() >= most => return,
            Err(shared) => kept = shared,
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Window `id` `by` wider, or narrower when negative, from `size`.
fn widen(id: window::Id, size: Size, by: f32) -> Task<Message> {
    super::resize(id, Size::new((size.width + by).max(1.0), size.height))
}

/// Characters no file name can have on some system plaa runs on.
const NOT_IN_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Gives the recording at `path` the name `name`, keeping its extension:
/// where it is then, or why it could not. A file there by that name stays.
fn renamed(path: &Path, name: &str) -> Result<PathBuf, String> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().into_owned());
    let name = name.trim();
    // Typed with the extension, it is not added again.
    let stem = extension
        .as_ref()
        .and_then(|extension| {
            name.len()
                .checked_sub(extension.len() + 1)
                .filter(|&at| name.is_char_boundary(at))
                .filter(|&at| name[at..].eq_ignore_ascii_case(&format!(".{extension}")))
                .map(|at| name[..at].trim_end())
        })
        .unwrap_or(name);
    if stem.is_empty() || path.file_stem().is_some_and(|current| current == stem) {
        return Ok(path.to_owned());
    }
    if stem.contains(NOT_IN_NAMES) || stem.chars().any(char::is_control) {
        return Err(crate::fl!("record-name-invalid"));
    }
    let file = match &extension {
        Some(extension) => format!("{stem}.{extension}"),
        None => stem.to_owned(),
    };
    let destination = path.with_file_name(&file);
    if destination.exists() {
        return Err(crate::fl!("record-name-taken", name = file));
    }
    std::fs::rename(path, &destination)
        .map_err(|error| crate::fl!("record-name-failed", error = error.to_string()))?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(dir: &tempfile::TempDir, file: &str) -> PathBuf {
        let path = dir.path().join(file);
        std::fs::write(&path, b"sound").unwrap();
        path
    }

    #[test]
    fn what_plays_closes_once_nothing_else_has_it() {
        struct Closes(std::sync::mpsc::Sender<()>);
        impl Drop for Closes {
            fn drop(&mut self) {
                let _ = self.0.send(());
            }
        }
        let (sender, closed) = std::sync::mpsc::channel();
        let player = Arc::new(Closes(sender));
        let drawn = player.clone();
        let closing = std::thread::spawn(move || close_last(player, Duration::from_secs(10)));
        assert!(closed.recv_timeout(Duration::from_millis(100)).is_err());
        drop(drawn);
        closing.join().unwrap();
        assert!(closed.try_recv().is_ok());
    }

    #[test]
    fn a_camera_records_at_its_full_size() {
        let (width, height) = FULL_SIZE;
        let camera = scramble_media::capture::Camera {
            input: "lavfi".to_owned(),
            id: format!("testsrc2=s={width}x{height}:r=5,realtime"),
            name: "test".to_owned(),
        };
        let screen = camera_screen(camera, true);
        assert!(screen.full);
        let mut capture = screen.capture.unwrap();
        let waited = std::time::Instant::now();
        while capture.size().is_none() && waited.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(capture.size(), Some(FULL_SIZE));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Camera recording.mp4");
        let (saved, done) = std::sync::mpsc::channel();
        let encoding = VideoEncoding {
            format: Format::H264,
            hardware: false,
            rate: Some(30),
        };
        capture
            .record(None, encoding, path, Duration::ZERO, move |event| {
                let _ = saved.send(event);
            })
            .unwrap();
        std::thread::sleep(Duration::from_secs(1));
        capture.stop();
        let RecordEvent::Finished(result) = done.recv_timeout(Duration::from_secs(60)).unwrap();
        let info = scramble_media::info::MediaInfo::probe(&result.unwrap()).unwrap();
        let picture = &info.video[0];
        assert_eq!((picture.width, picture.height), FULL_SIZE);
    }

    #[test]
    fn a_recording_takes_the_name_typed_and_keeps_its_extension() {
        let dir = tempfile::tempdir().unwrap();
        let path = saved(&dir, "Sound recording.m4a");
        let renamed = renamed(&path, "  Interview  ").unwrap();
        assert_eq!(renamed, dir.path().join("Interview.m4a"));
        assert!(renamed.exists() && !path.exists());
    }

    #[test]
    fn an_extension_typed_is_not_added_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = saved(&dir, "Sound recording.m4a");
        let renamed = renamed(&path, "Interview.M4A").unwrap();
        assert_eq!(renamed, dir.path().join("Interview.m4a"));
    }

    #[test]
    fn the_same_name_or_none_leaves_the_recording_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = saved(&dir, "Sound recording.m4a");
        assert_eq!(renamed(&path, "Sound recording").unwrap(), path);
        assert_eq!(renamed(&path, "   ").unwrap(), path);
        assert!(path.exists());
    }

    #[test]
    fn a_name_cannot_leave_the_folder_or_replace_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = saved(&dir, "Sound recording.m4a");
        let other = saved(&dir, "Interview.m4a");
        assert!(renamed(&path, "../Interview").is_err());
        assert!(renamed(&path, "a\\b").is_err());
        assert!(renamed(&path, "Interview").is_err());
        assert_eq!(std::fs::read(&other).unwrap(), b"sound");
        assert!(path.exists());
    }
}

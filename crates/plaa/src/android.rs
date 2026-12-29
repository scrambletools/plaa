//! plaa on Android: where it starts, and what its activity,
//! packaging/android's PlaaActivity, does for it in Java. Files come as
//! `content://` addresses, which FFmpeg opens through Java itself.
#![allow(unsafe_code)]

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

use iced::futures::channel::oneshot;
use iced_android::AndroidApp;
use jni::objects::{JClass, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};
use scramble_media::Source;

use crate::External;
use crate::awake::Awake;

static APP: OnceLock<AndroidApp> = OnceLock::new();
/// Files opened from another app before plaa's interface runs.
static EARLY: Mutex<Vec<Source>> = Mutex::new(Vec::new());
/// Who waits for the files being chosen.
static CHOOSING: Mutex<Option<oneshot::Sender<Vec<PathBuf>>>> = Mutex::new(None);

/// Where Android starts plaa, on a thread of its own.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let _ = APP.set(app.clone());
    // plaa's settings and state go in the app's own folder, by the same
    // names as on Linux.
    if let Some(home) = app.internal_data_path() {
        // SAFETY: nothing of plaa's reads the environment yet.
        unsafe {
            std::env::set_var("TMPDIR", home.join("../cache"));
            std::env::set_var("HOME", home);
        }
    }
    with_activity(|env, activity| {
        let context = env
            .call_method(
                activity,
                "getApplicationContext",
                "()Landroid/content/Context;",
                &[],
            )?
            .l()?;
        let context = env.new_global_ref(context)?;
        // SAFETY: the machine is the process's, and the reference is
        // forgotten below, so it is never let go of.
        unsafe {
            scramble_media::android::set_java(app.vm_as_ptr(), context.as_obj().as_raw().cast())
        };
        std::mem::forget(context);
        Ok(())
    });
    iced_android::init(app);
    if let Err(error) = crate::main() {
        eprintln!("plaa: {error}");
    }
}

/// The files another app opened plaa with, before its interface ran.
pub fn take_early() -> Vec<Source> {
    std::mem::take(&mut *EARLY.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Runs `f` with the activity, on this thread. A Java exception ends it.
fn with_activity<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let app = APP.get()?;
    // SAFETY: android-activity keeps the machine and the activity while
    // android_main runs.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut env = vm.attach_current_thread_permanently().ok()?;
    match f(&mut env, &activity) {
        Ok(value) => Some(value),
        Err(error) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_describe();
                let _ = env.exception_clear();
            }
            eprintln!("plaa: a call to Java: {error}");
            None
        }
    }
}

/// The addresses Java hands over, each beside its file's name, which
/// scramble-media is told.
fn files(env: &mut JNIEnv, pairs: &JObjectArray) -> Vec<PathBuf> {
    let count = env.get_array_length(pairs).unwrap_or(0);
    let mut texts = (0..count).map(|index| {
        let text = env.get_object_array_element(pairs, index).ok()?;
        env.get_string(&JString::from(text)).ok().map(String::from)
    });
    let mut files = Vec::new();
    while let (Some(address), Some(name)) = (texts.next(), texts.next()) {
        let Some(address) = address else { continue };
        let path = PathBuf::from(address);
        if let Some(name) = name {
            scramble_media::android::set_name(path.clone(), name);
        }
        files.push(path);
    }
    files
}

/// The files chosen in Android's picker; none when it was left.
#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeChosen(
    mut env: JNIEnv,
    _: JClass,
    pairs: JObjectArray,
) {
    let files = files(&mut env, &pairs);
    let waiting = CHOOSING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(waiting) = waiting {
        let _ = waiting.send(files);
    }
}

/// Files, or a stream's address, another app opened plaa with.
#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeOpened(
    mut env: JNIEnv,
    _: JClass,
    pairs: JObjectArray,
) {
    let sources: Vec<Source> = files(&mut env, &pairs)
        .into_iter()
        .map(|path| match path.to_str() {
            Some(text) if !text.starts_with("content://") => Source::parse(text),
            _ => Source::File(path),
        })
        .collect();
    if sources.is_empty() {
        return;
    }
    let mut early = EARLY.lock().unwrap_or_else(PoisonError::into_inner);
    if crate::running() {
        crate::post(External::OpenSources(sources));
    } else {
        early.extend(sources);
    }
}

/// Asks the user for files to play. Cancelling yields an empty list.
pub async fn open_files() -> Result<Vec<PathBuf>, String> {
    let (sender, receiver) = oneshot::channel();
    *CHOOSING.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
    let asked = with_activity(|env, activity| {
        env.call_method(activity, "chooseFiles", "()V", &[])?;
        Ok(())
    });
    if asked.is_none() {
        return Err("Android's file picker did not open".to_owned());
    }
    // Asked again before an answer, the first one goes without.
    Ok(receiver.await.unwrap_or_default())
}

/// Opens `uri` in the app Android has for it.
pub fn open_link(uri: &str) -> Result<(), String> {
    with_activity(|env, activity| {
        let uri = env.new_string(uri)?;
        env.call_method(
            activity,
            "openLink",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&uri)],
        )?;
        Ok(())
    })
    .ok_or_else(|| "Android did not open the link".to_owned())
}

/// Not written yet.
pub async fn save_file(
    _title: String,
    _name: String,
    _folder: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Err("Saving files does not work on Android yet".to_owned())
}

/// Not written yet.
pub async fn choose_folder(
    _title: String,
    _current: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Err("Choosing a folder does not work on Android yet".to_owned())
}

static SAFE_AREA: Mutex<iced::Padding> = Mutex::new(iced::Padding::ZERO);

/// The room the status and navigation bars, a camera in the screen and the
/// keyboard take, as last told.
pub fn safe_area() -> iced::Padding {
    *SAFE_AREA.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Each time that room changes, once `safe_area` has it.
pub fn safe_area_changes() -> iced::Subscription<()> {
    iced_android::insets().map(|insets| {
        *SAFE_AREA.lock().unwrap_or_else(PoisonError::into_inner) = insets.into();
    })
}

/// Leaves plaa running behind the home screen, as going back does there.
pub fn move_to_background() {
    iced_android::move_to_background();
}

/// The screen kept on, until this goes.
pub struct Hold;

/// Holds the screen on for video. Sound needs nothing held: Android keeps
/// the processor up while it plays.
pub fn hold(kind: Awake) -> Option<Hold> {
    (kind == Awake::Screen).then(|| {
        keep_screen_on(true);
        Hold
    })
}

impl Drop for Hold {
    fn drop(&mut self) {
        keep_screen_on(false);
    }
}

fn keep_screen_on(on: bool) {
    with_activity(|env, activity| {
        env.call_method(activity, "keepScreenOn", "(Z)V", &[JValue::Bool(on.into())])?;
        Ok(())
    });
}

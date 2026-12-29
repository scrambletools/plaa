//! plaa on Android: where it starts, and what its activity,
//! packaging/android's PlaaActivity, does for it in Java. Files come as
//! `content://` addresses, which FFmpeg opens through Java itself.
#![allow(unsafe_code)]

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

use iced::futures::channel::oneshot;
use iced_android::AndroidApp;
use jni::objects::{GlobalRef, JClass, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};
use scramble_media::Source;

use crate::External;
use crate::awake::Awake;

static APP: OnceLock<AndroidApp> = OnceLock::new();
/// The app itself, which stays when its activity goes.
static CONTEXT: OnceLock<GlobalRef> = OnceLock::new();
/// Files opened from another app before plaa's interface runs.
static EARLY: Mutex<Vec<Source>> = Mutex::new(Vec::new());
/// Who waits for the files being chosen.
static CHOOSING: Mutex<Option<oneshot::Sender<Vec<PathBuf>>>> = Mutex::new(None);

/// Who waits for an answer about permissions.
static ASKING: Mutex<Option<oneshot::Sender<()>>> = Mutex::new(None);

pub const MICROPHONE: &str = "android.permission.RECORD_AUDIO";
pub const CAMERA: &str = "android.permission.CAMERA";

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
            std::env::set_var("HOME", &home);
        }
        trust(&home.join("../cache/authorities.pem"));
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
        let context = CONTEXT.get_or_init(|| context);
        // SAFETY: the machine is the process's, and the reference is
        // never let go of.
        unsafe {
            scramble_media::android::set_java(app.vm_as_ptr(), context.as_obj().as_raw().cast())
        };
        Ok(())
    });
    plaa_assist::keys::keep_in(Box::new(Keystore));
    // Swiped away while it plays, plaa goes on; opened again, it is as it
    // was.
    app.set_outlive_activity(true);
    iced_android::init(app);
    if let Err(error) = crate::main() {
        eprintln!("plaa: {error}");
    }
}

/// Has FFmpeg's OpenSSL trust the authorities the phone trusts, for https:
/// it takes them as one file, and Android has a file for each.
fn trust(bundle: &std::path::Path) {
    let folders = [
        "/apex/com.android.conscrypt/cacerts",
        "/system/etc/security/cacerts",
    ];
    let Some(authorities) = folders.iter().find_map(|folder| {
        let mut all = Vec::new();
        for file in std::fs::read_dir(folder).ok()?.flatten() {
            all.extend(std::fs::read(file.path()).ok()?);
            all.push(b'\n');
        }
        (!all.is_empty()).then_some(all)
    }) else {
        eprintln!("plaa: Android's certificate authorities were not found");
        return;
    };
    match std::fs::write(bundle, authorities) {
        // SAFETY: nothing of plaa's reads the environment yet.
        Ok(()) => unsafe { std::env::set_var("SSL_CERT_FILE", bundle) },
        Err(error) => eprintln!("plaa: {}: {error}", bundle.display()),
    }
}

/// The phone's fonts for the world's scripts, in one weight, as titles and
/// names come in any; and its emoji and symbols, those that iced draws.
pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    let mut fonts = iced_android::fonts();
    let Ok(files) = std::fs::read_dir("/system/fonts") else {
        return fonts;
    };
    for file in files.flatten() {
        let name = file.file_name();
        let Some(name) = name.to_str() else { continue };
        let script = ["NotoSans", "NotoNaskhArabic"]
            .iter()
            .any(|family| name.starts_with(family));
        let regular = name.contains("-Regular.") || name.contains("-VF.");
        if !script || !regular || name.contains("Symbols") {
            continue;
        }
        let Ok(file) = std::fs::File::open(file.path()) else {
            continue;
        };
        // SAFETY: Android's own files do not change while it runs. Mapped
        // rather than read, only what is drawn takes memory.
        if let Ok(map) = unsafe { memmap2::Mmap::map(&file) } {
            fonts.push(Cow::Borrowed(&Box::leak(Box::new(map))[..]));
        }
    }
    fonts
}

/// How far the display is turned, which cameras' pictures follow.
#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeTurned(_: JNIEnv, _: JClass, rotation: i32) {
    scramble_media::android::set_display_rotation(rotation.rem_euclid(4) as u8);
}

/// The files another app opened plaa with, before its interface ran.
pub fn take_early() -> Vec<Source> {
    std::mem::take(&mut *EARLY.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Runs `f` with the activity, on this thread. A Java exception ends it,
/// and so does no activity, as while plaa plays on after it.
fn with_activity<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let activity = APP.get()?.activity_as_ptr();
    if activity.is_null() {
        return None;
    }
    // SAFETY: android-activity keeps the activity's reference, which this
    // does not let go of.
    let activity = unsafe { JObject::from_raw(activity.cast()) };
    with_java(|env| f(env, &activity))
}

/// Runs `f` with the app, on this thread, as `with_activity` does.
pub(crate) fn with_context<T>(
    f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>,
) -> Option<T> {
    let context = CONTEXT.get()?;
    with_java(|env| f(env, context.as_obj()))
}

fn with_java<T>(f: impl FnOnce(&mut JNIEnv) -> jni::errors::Result<T>) -> Option<T> {
    // SAFETY: the machine is there as long as the process.
    let vm = unsafe { JavaVM::from_raw(APP.get()?.vm_as_ptr().cast()) }.ok()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    // What `f` makes in Java goes as it ends, on a thread that stays.
    match env.with_local_frame(16, f) {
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

/// plaa's own class `name`, which only the app's loader finds from a
/// thread that Java did not start.
pub(crate) fn class<'a>(
    env: &mut JNIEnv<'a>,
    context: &JObject,
    name: &str,
) -> jni::errors::Result<JClass<'a>> {
    let loader = env
        .call_method(context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let name = env.new_string(name)?;
    let class = env
        .call_method(
            loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&name)],
        )?
        .l()?;
    Ok(class.into())
}

/// Keeps the assistant's API keys, encrypted by Android's Keystore.
struct Keystore;

impl plaa_assist::keys::Store for Keystore {
    fn set(&self, name: &str, key: &str) -> Result<(), String> {
        with_context(|env, context| {
            let class = class(env, context, "run.plaa.Keys")?;
            let name = env.new_string(name)?;
            let key = env.new_string(key)?;
            env.call_static_method(
                class,
                "set",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)V",
                &[
                    JValue::Object(context),
                    JValue::Object(&name),
                    JValue::Object(&key),
                ],
            )?;
            Ok(())
        })
        .ok_or_else(|| "Android did not keep the key".to_owned())
    }

    fn get(&self, name: &str) -> Result<Option<String>, String> {
        with_context(|env, context| {
            let class = class(env, context, "run.plaa.Keys")?;
            let name = env.new_string(name)?;
            let key = env
                .call_static_method(
                    class,
                    "get",
                    "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;",
                    &[JValue::Object(context), JValue::Object(&name)],
                )?
                .l()?;
            if key.is_null() {
                return Ok(None);
            }
            Ok(Some(env.get_string(&key.into())?.into()))
        })
        .ok_or_else(|| "Android did not give the key back".to_owned())
    }

    fn delete(&self, name: &str) -> Result<(), String> {
        with_context(|env, context| {
            let class = class(env, context, "run.plaa.Keys")?;
            let name = env.new_string(name)?;
            env.call_static_method(
                class,
                "delete",
                "(Landroid/content/Context;Ljava/lang/String;)V",
                &[JValue::Object(context), JValue::Object(&name)],
            )?;
            Ok(())
        })
        .ok_or_else(|| "Android did not remove the key".to_owned())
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

/// The question about permissions was answered, whichever way.
#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeAnswered(_: JNIEnv, _: JClass) {
    ASKING.lock().unwrap_or_else(PoisonError::into_inner).take();
}

/// `texts` as the array Java takes.
pub(crate) fn strings<'a>(
    env: &mut JNIEnv<'a>,
    texts: &[&str],
) -> jni::errors::Result<JObject<'a>> {
    let array = env.new_object_array(texts.len() as i32, "java/lang/String", JObject::null())?;
    for (index, text) in texts.iter().enumerate() {
        let text = env.new_string(text)?;
        env.set_object_array_element(&array, index as i32, text)?;
    }
    Ok(array.into())
}

/// Whether plaa may use all of `permissions`.
pub fn allowed(permissions: &[&str]) -> bool {
    with_activity(|env, activity| {
        let permissions = strings(env, permissions)?;
        env.call_method(
            activity,
            "allowed",
            "([Ljava/lang/String;)Z",
            &[JValue::Object(&permissions)],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Asks the user for `permissions`, and waits for the answer. Android
/// answers by itself where the user said not to ask again.
pub async fn ask(permissions: &'static [&'static str]) {
    let (sender, receiver) = oneshot::channel();
    *ASKING.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
    let asked = with_activity(|env, activity| {
        let permissions = strings(env, permissions)?;
        env.call_method(
            activity,
            "ask",
            "([Ljava/lang/String;)V",
            &[JValue::Object(&permissions)],
        )?;
        Ok(())
    });
    if asked.is_some() {
        // The sender goes with the answer.
        let _ = receiver.await;
    }
}

/// Where to save a file called `name`: in plaa's folder among the phone's
/// music, pictures or videos, beside any file of that name there. Android
/// takes only files of its kind in each, and shows them in its apps.
pub async fn save_file(
    _title: String,
    name: String,
    _folder: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    let folder = match name.rsplit('.').next() {
        Some("gif") => plaa_store::paths::default_screenshots(),
        Some("mp4") => plaa_store::paths::default_video_recordings(),
        _ => plaa_store::paths::default_sound_recordings(),
    };
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    Ok(Some(crate::screenshot::unused(&folder.join(name))))
}

/// Android has no folders to choose from, and Settings no button for it.
pub async fn choose_folder(
    _title: String,
    _current: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Ok(None)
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

/// How the screen goes with what shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// Without Android's bars, which a swipe from the edge brings back for
    /// a moment.
    pub full: bool,
    /// On its side, whichever way it is held.
    pub sideways: bool,
    /// What shows under the bars is dark, so they are light.
    pub dark: bool,
}

/// Has the screen be so, where it is not already.
pub fn dress_screen(screen: Screen) {
    static NOW: Mutex<Option<Screen>> = Mutex::new(None);
    let mut now = NOW.lock().unwrap_or_else(PoisonError::into_inner);
    if *now == Some(screen) {
        return;
    }
    let dressed = with_activity(|env, activity| {
        env.call_method(
            activity,
            "dressScreen",
            "(ZZZ)V",
            &[
                JValue::Bool(screen.full.into()),
                JValue::Bool(screen.sideways.into()),
                JValue::Bool(screen.dark.into()),
            ],
        )?;
        Ok(())
    });
    *now = dressed.map(|()| screen);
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

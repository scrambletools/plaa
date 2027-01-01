#![allow(unsafe_code)]

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

use iced::futures::channel::oneshot;
use iced_android::AndroidApp;
use jni::objects::{GlobalRef, JClass, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};
use scramble_media::Source;
use scramble_media::capture::{Capture, Hand};

use crate::External;
use crate::awake::Awake;
use iced::wgpu;

static APP: OnceLock<AndroidApp> = OnceLock::new();
static CONTEXT: OnceLock<GlobalRef> = OnceLock::new();
static EARLY: Mutex<Vec<Source>> = Mutex::new(Vec::new());
static CHOOSING: Mutex<Option<oneshot::Sender<Vec<PathBuf>>>> = Mutex::new(None);

static ASKING: Mutex<Option<oneshot::Sender<()>>> = Mutex::new(None);

pub const MICROPHONE: &str = "android.permission.RECORD_AUDIO";
pub const CAMERA: &str = "android.permission.CAMERA";

struct Say;

impl log::Log for Say {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let target = record.target();
        if target.contains("wgpu") || target.contains("iced") || record.level() <= log::Level::Warn
        {
            for line in format!("{}", record.args()).lines() {
                eprintln!("LOG {} {target}: {line}", record.level());
            }
        }
    }

    fn flush(&self) {}
}

/// A window tried with Vulkan can't be drawn in with OpenGL afterwards.
fn choose_graphics() {
    let vulkan = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        flags: wgpu::InstanceFlags::empty(),
        ..Default::default()
    });
    if vulkan.enumerate_adapters(wgpu::Backends::VULKAN).is_empty() {
        // SAFETY: nothing of plaa's reads the environment yet.
        unsafe { std::env::set_var("WGPU_BACKEND", "gl") };
    }
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    eprintln!("LOG set {}", log::set_logger(&Say).is_ok());
    log::set_max_level(log::LevelFilter::Info);
    let _ = APP.set(app.clone());
    if let Some(home) = app.internal_data_path() {
        // SAFETY: nothing of plaa's reads the environment yet.
        unsafe {
            std::env::set_var("TMPDIR", home.join("../cache"));
            std::env::set_var("HOME", &home);
        }
        trust(&home.join("../cache/authorities.pem"));
        crate::fontconfig::install(&home.join("../cache"));
    }
    let asked = std::time::Instant::now();
    choose_graphics();
    eprintln!(
        "LOG chose in {:?}: {:?}",
        asked.elapsed(),
        std::env::var("WGPU_BACKEND")
    );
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
        // SAFETY: the machine is the process's, and the reference is never let go of.
        unsafe {
            scramble_media::android::set_java(app.vm_as_ptr(), context.as_obj().as_raw().cast())
        };
        Ok(())
    });
    plaa_assist::keys::keep_in(Box::new(Keystore));
    app.set_outlive_activity(true);
    iced_android::init(app);
    if let Err(error) = crate::main() {
        eprintln!("plaa: {error}");
    }
}

/// FFmpeg's OpenSSL takes the trusted authorities as one file; Android has a file for each.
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
        // SAFETY: Android's own files do not change while it runs.
        if let Ok(map) = unsafe { memmap2::Mmap::map(&file) } {
            fonts.push(Cow::Borrowed(&Box::leak(Box::new(map))[..]));
        }
    }
    fonts
}

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeTurned(_: JNIEnv, _: JClass, rotation: i32) {
    scramble_media::android::set_display_rotation(rotation.rem_euclid(4) as u8);
}

static ACCENT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeAccent(_: JNIEnv, _: JClass, color: i32) {
    if ACCENT.swap(color, std::sync::atomic::Ordering::Relaxed) != color {
        crate::post(External::Accent);
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeLeaving(_: JNIEnv, _: JClass) {
    crate::post(External::Leaving);
}

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeFloating(
    _: JNIEnv,
    _: JClass,
    floating: jni::sys::jboolean,
    closed: jni::sys::jboolean,
) {
    crate::post(External::Floating {
        floating: floating != 0,
        closed: closed != 0,
    });
}

pub fn can_float() -> bool {
    static CAN: OnceLock<bool> = OnceLock::new();
    *CAN.get_or_init(|| {
        with_activity(|env, activity| env.call_method(activity, "canFloat", "()Z", &[])?.z())
            .unwrap_or(false)
    })
}

/// Shows plaa in a small window over other apps, shaped as a picture `aspect` wide for its height.
pub fn float(aspect: f32) {
    // Android takes none wider or taller.
    let aspect = aspect.clamp(0.42, 2.38);
    with_activity(|env, activity| {
        env.call_method(
            activity,
            "floatPicture",
            "(II)V",
            &[
                JValue::Int((aspect * 1000.0).round() as i32),
                JValue::Int(1000),
            ],
        )?;
        Ok(())
    });
}

pub fn accent_color() -> Option<(u8, u8, u8)> {
    let [_, red, green, blue] = ACCENT
        .load(std::sync::atomic::Ordering::Relaxed)
        .to_be_bytes();
    ((red, green, blue) != (0, 0, 0)).then_some((red, green, blue))
}

pub fn take_early() -> Vec<Source> {
    std::mem::take(&mut *EARLY.lock().unwrap_or_else(PoisonError::into_inner))
}

fn with_activity<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let activity = APP.get()?.activity_as_ptr();
    if activity.is_null() {
        return None;
    }
    // SAFETY: android-activity keeps the activity's reference, which this does not let go of.
    let activity = unsafe { JObject::from_raw(activity.cast()) };
    with_java(|env| f(env, &activity))
}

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

/// Only the app's own loader finds plaa's classes from a thread that Java did not start.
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

pub async fn open_files() -> Result<Vec<PathBuf>, String> {
    let (sender, receiver) = oneshot::channel();
    *CHOOSING.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
    let asked = with_activity(|env, activity| {
        let library = env.new_string(crate::fl!("open-from-library"))?;
        let files = env.new_string(crate::fl!("open-from-files"))?;
        let cancel = env.new_string(crate::fl!("common-cancel"))?;
        env.call_method(
            activity,
            "chooseFiles",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Object(&library),
                JValue::Object(&files),
                JValue::Object(&cancel),
            ],
        )?;
        Ok(())
    });
    if asked.is_none() {
        return Err("Android's file picker did not open".to_owned());
    }
    Ok(receiver.await.unwrap_or_default())
}

/// Opens a `content://` file to read.
pub fn open(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::fd::FromRawFd;
    let address = path.to_string_lossy();
    let descriptor = with_context(|env, context| {
        let class = class(env, context, "run.plaa.PlaaActivity")?;
        let address = env.new_string(&address)?;
        env.call_static_method(
            class,
            "openFile",
            "(Landroid/content/Context;Ljava/lang/String;)I",
            &[JValue::Object(context), JValue::Object(&address)],
        )?
        .i()
    })
    .filter(|descriptor| *descriptor >= 0)
    .ok_or(std::io::ErrorKind::NotFound)?;
    // SAFETY: Java let go of it, so it is this file's alone.
    Ok(unsafe { std::fs::File::from_raw_fd(descriptor) })
}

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

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_PlaaActivity_nativeAnswered(_: JNIEnv, _: JClass) {
    ASKING.lock().unwrap_or_else(PoisonError::into_inner).take();
}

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
        let _ = receiver.await;
    }
}

static SHARING: Mutex<Option<oneshot::Sender<bool>>> = Mutex::new(None);
static SCREEN: Mutex<Option<Hand>> = Mutex::new(None);

/// Keeps the screen shared, until dropped.
pub struct ScreenSharing(());

impl Drop for ScreenSharing {
    fn drop(&mut self) {
        SCREEN.lock().unwrap_or_else(PoisonError::into_inner).take();
        with_context(|env, context| {
            let class = class(env, context, "run.plaa.ScreenService")?;
            env.call_static_method(class, "stop", "()V", &[])?;
            Ok(())
        });
    }
}

/// Asks to record the screen, with `sound` from the microphone: whether Android shares it.
pub async fn share_screen(sound: bool) -> bool {
    let (sender, receiver) = oneshot::channel();
    *SHARING.lock().unwrap_or_else(PoisonError::into_inner) = Some(sender);
    let asked = with_activity(|env, activity| {
        let labels = strings(
            env,
            &[&crate::fl!("record-tray-title"), &crate::fl!("record-stop")],
        )?;
        env.call_method(
            activity,
            "shareScreen",
            "(Z[Ljava/lang/String;)V",
            &[JValue::Bool(sound.into()), JValue::Object(&labels)],
        )?;
        Ok(())
    });
    asked.is_some() && receiver.await.unwrap_or(false)
}

/// The screen [`share_screen`] got, to record.
pub fn shared_screen() -> (Capture, ScreenSharing) {
    let (capture, hand) = Capture::handed();
    *SCREEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(hand);
    (capture, ScreenSharing(()))
}

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_ScreenService_nativeShared(
    _: JNIEnv,
    _: JClass,
    shared: jni::sys::jboolean,
) {
    let waiting = SHARING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(waiting) = waiting {
        let _ = waiting.send(shared != 0);
    } else if shared == 0
        && let Some(hand) = SCREEN.lock().unwrap_or_else(PoisonError::into_inner).take()
    {
        hand.end(String::new());
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_ScreenService_nativePicture(
    env: JNIEnv,
    _: JClass,
    pixels: jni::objects::JByteBuffer,
    stride: i32,
    width: i32,
    height: i32,
) {
    let (Ok(start), Ok(length)) = (
        env.get_direct_buffer_address(&pixels),
        env.get_direct_buffer_capacity(&pixels),
    ) else {
        return;
    };
    // SAFETY: Java keeps the picture's buffer until this returns.
    let pixels = unsafe { std::slice::from_raw_parts(start, length) };
    if let Some(hand) = &*SCREEN.lock().unwrap_or_else(PoisonError::into_inner) {
        hand.rgba((width as u32, height as u32), stride as usize, pixels);
    }
}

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

pub async fn choose_folder(
    _title: String,
    _current: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Ok(None)
}

static SAFE_AREA: Mutex<iced::Padding> = Mutex::new(iced::Padding::ZERO);

pub fn safe_area() -> iced::Padding {
    *SAFE_AREA.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn safe_area_changes() -> iced::Subscription<()> {
    iced_android::insets().map(|insets| {
        *SAFE_AREA.lock().unwrap_or_else(PoisonError::into_inner) = insets.into();
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub full: bool,
    pub sideways: bool,
    pub dark: bool,
}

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

pub fn move_to_background() {
    iced_android::move_to_background();
}

pub struct Hold;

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

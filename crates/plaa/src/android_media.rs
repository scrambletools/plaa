//! What plays, told to Android through packaging/android's Playing: the
//! notification, the lock screen and headphones control plaa, and it goes
//! on while another app shows.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::sync::OnceLock;

use jni::JNIEnv;
use jni::objects::{GlobalRef, JClass, JObject, JValue};

use crate::android::{strings, with_context};
use crate::media::{Command, NowPlaying, Playback};

type Commands = Box<dyn Fn(Command) + Send + Sync>;

/// Who hears what the controls ask.
static COMMANDS: OnceLock<Commands> = OnceLock::new();

pub struct Service {
    /// The Java class, found through the app: a thread of plaa's own
    /// finds only the system's.
    class: GlobalRef,
    told: RefCell<NowPlaying>,
}

impl Service {
    pub fn start(_name: &str, commands: impl Fn(Command) + Send + Sync + 'static) -> Option<Self> {
        let _ = COMMANDS.set(Box::new(commands));
        let class = with_context(|env, context| {
            let loader = env
                .call_method(context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
                .l()?;
            let name = env.new_string("run.plaa.Playing")?;
            let class = env
                .call_method(
                    loader,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    &[JValue::Object(&name)],
                )?
                .l()?;
            let class = JClass::from(class);
            let labels = strings(
                env,
                &[
                    &crate::fl!("action-play"),
                    &crate::fl!("action-pause"),
                    &crate::fl!("settings-tab-playback"),
                ],
            )?;
            env.call_static_method(
                &class,
                "label",
                "([Ljava/lang/String;)V",
                &[JValue::Object(&labels)],
            )?;
            env.new_global_ref(class)
        })?;
        Some(Self {
            class,
            told: RefCell::default(),
        })
    }

    /// Tells Android what plays where that changed: it counts the time on
    /// by itself.
    pub fn update(&self, now: NowPlaying) {
        let mut told = self.told.borrow_mut();
        let news = now.item_changed(&told)
            || now.jumped(&told)
            || now.playback != told.playback
            || now.rate != told.rate
            || (now.can_previous, now.can_next, now.can_seek)
                != (told.can_previous, told.can_next, told.can_seek);
        if news {
            self.tell(&now);
        }
        *told = now;
    }

    fn tell(&self, now: &NowPlaying) {
        let art = now.art.as_ref().map(|path| path.display().to_string());
        with_context(|env, context| {
            let mut text = |text: Option<&str>| match text {
                Some(text) => env.new_string(text).map(JObject::from),
                None => Ok(JObject::null()),
            };
            let title = text(Some(&now.title))?;
            let artist = text(now.artist.as_deref())?;
            let album = text(now.album.as_deref())?;
            let art = text(art.as_deref())?;
            // SAFETY: the reference is to the class, and stays this
            // service's.
            let class = unsafe { JClass::from_raw(self.class.as_obj().as_raw()) };
            env.call_static_method(
                class,
                "update",
                "(Landroid/content/Context;ZZLjava/lang/String;Ljava/lang/String;\
                 Ljava/lang/String;JLjava/lang/String;JFZZZ)V",
                &[
                    JValue::Object(context),
                    JValue::Bool((now.playback == Playback::Stopped).into()),
                    JValue::Bool((now.playback == Playback::Playing).into()),
                    JValue::Object(&title),
                    JValue::Object(&artist),
                    JValue::Object(&album),
                    JValue::Long(now.length.map_or(-1, |length| length.as_millis() as i64)),
                    JValue::Object(&art),
                    JValue::Long(now.position.as_millis() as i64),
                    JValue::Float(now.rate as f32),
                    JValue::Bool(now.can_previous.into()),
                    JValue::Bool(now.can_next.into()),
                    JValue::Bool(now.can_seek.into()),
                ],
            )?;
            Ok(())
        });
    }
}

/// What the notification, the lock screen or headphones ask, or Android
/// itself, as for a call.
#[unsafe(no_mangle)]
extern "system" fn Java_run_plaa_Playing_nativeCommand(
    _: JNIEnv,
    _: JClass,
    command: i32,
    milliseconds: i64,
) {
    let command = match command {
        0 => Command::Play,
        1 => Command::Pause,
        2 => Command::Stop,
        3 => Command::Next,
        4 => Command::Previous,
        5 => Command::SeekTo(milliseconds as f64 / 1000.0),
        _ => return,
    };
    if let Some(commands) = COMMANDS.get() {
        commands(command);
    }
}

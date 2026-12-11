//! Sharing this computer's camera and microphone on the network: settings
//! avb-endpointd keeps for its default entity, which plaa's Network
//! settings show and change. A call in another app turns the same camera
//! on and off, and holds sharing off while its camera is off or it is muted.

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock, PoisonError};

use avb_endpointd::config::{self, ALWAYS, Direction, EndpointConfig, StreamConfig};
use avb_endpointd::status::{self, DaemonStatus};

/// A camera or microphone the daemon can send: what its settings name it
/// by, a by-id path or an ALSA name, and the name people know it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// How sharing stands on an interface, as the daemon's settings and status say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sharing {
    /// The daemon runs on the interface.
    pub running: bool,
    /// Its default entity, this computer's, whose outputs are shared.
    pub entity: Option<avb_media::EntityId>,
    /// It can send a camera.
    pub cameras_able: bool,
    pub cameras: Vec<Device>,
    /// The camera the video output sends, where one is set.
    pub camera: Option<String>,
    /// Shared with everyone, not only while a call holds it on.
    pub camera_on: bool,
    /// A call has it off for everyone until the call ends.
    pub camera_held: bool,
    /// Why the camera can't be sent, where it can't.
    pub camera_error: Option<String>,
    /// It can share a microphone.
    pub mics_able: bool,
    /// "default" first, the system's.
    pub microphones: Vec<Device>,
    /// The microphone the Mic output sends, while there is one.
    pub microphone: Option<String>,
    /// The Mic output's name, while there is one.
    pub mic_output: Option<String>,
    pub mic_on: bool,
    /// A call has it muted until the call ends.
    pub mic_held: bool,
}

/// What the daemon on `interface` says of sharing, or nothing while it isn't running.
pub fn read(interface: &str) -> Sharing {
    let Some(status) = status::read(interface) else {
        return Sharing::default();
    };
    let settings = config::path(interface).and_then(|path| config::load(&path).ok());
    from(
        &status,
        settings.as_ref().and_then(|file| file.default_entity()),
    )
}

fn from(status: &DaemonStatus, entity: Option<&EndpointConfig>) -> Sharing {
    let mut sharing = Sharing {
        running: true,
        entity: status
            .endpoints
            .iter()
            .find(|endpoint| endpoint.default)
            .and_then(|endpoint| endpoint.entity_id.parse().ok()),
        ..Sharing::default()
    };
    let knows = |feature: &str| status.features.iter().any(|known| known == feature);
    let held_off = |stream: &StreamConfig| knows("held-off") && !stream.held_off_by.is_empty();
    if knows("mic-sharing") {
        sharing.mics_able = true;
        sharing.microphones = names(
            status
                .local_microphones
                .iter()
                .map(|microphone| (microphone.device.clone(), microphone.card.clone())),
        );
        let mic = entity.and_then(|entity| {
            entity
                .streams
                .iter()
                .find(|stream| stream.mic_sharing && stream.direction == Direction::Out)
        });
        if let Some(mic) = mic {
            sharing.microphone = Some(mic.audio.clone().unwrap_or_else(|| DEFAULT.into()));
            sharing.mic_output = Some(mic.name.clone());
            sharing.mic_on = shared(mic);
            sharing.mic_held = held_off(mic);
        }
    }
    if !knows("video-capture") {
        return sharing;
    }
    sharing.cameras_able = true;
    sharing.cameras = names(
        status
            .local_cameras
            .iter()
            .map(|camera| (camera.device.clone(), camera.card.clone())),
    );
    let video = entity.and_then(|entity| {
        entity
            .streams
            .iter()
            .find(|stream| stream.is_video_output())
    });
    if let Some(video) = video.filter(|video| video.capture.is_some()) {
        sharing.camera = video.capture.clone();
        sharing.camera_on = shared(video);
        sharing.camera_held = held_off(video);
    }
    sharing.camera_error = status
        .endpoints
        .iter()
        .find(|endpoint| endpoint.default)
        .and_then(|endpoint| {
            endpoint
                .streams
                .iter()
                .find(|stream| stream.video && stream.direction == Direction::Out)
        })
        .and_then(|stream| stream.capture_error.clone());
    sharing
}

/// The system's default microphone, as the Mic output names it.
pub const DEFAULT: &str = "default";

/// Whether an output is on for everyone: "always", or unmuted with no app holding it.
fn shared(stream: &StreamConfig) -> bool {
    stream.unmuted_by.iter().any(|by| by == ALWAYS)
        || (!stream.muted && stream.unmuted_by.is_empty())
}

/// Each device by a readable name: its driver's name up to a colon, as V4L2
/// cuts it at 31 bytes, with a number after where two read the same.
fn names(devices: impl Iterator<Item = (String, String)>) -> Vec<Device> {
    let mut named: Vec<Device> = Vec::new();
    for (id, card) in devices {
        let base = card
            .split(':')
            .next()
            .map(str::trim)
            .filter(|base| !base.is_empty())
            .unwrap_or(&id)
            .to_owned();
        let mut name = base.clone();
        let mut count = 1;
        while named.iter().any(|device| device.name == name) {
            count += 1;
            name = format!("{base} ({count})");
        }
        named.push(Device { id, name });
    }
    named
}

/// A change to the daemon's sharing settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The camera the video output sends.
    Camera(String),
    /// Shares the camera with everyone or stops, setting `camera` first where none is set.
    ShareCamera { on: bool, camera: Option<String> },
    /// The microphone the Mic output sends.
    Microphone(String),
    /// Shares a microphone with everyone or stops, adding the Mic output
    /// with `microphone`, or the system's, where there is none.
    ShareMic {
        on: bool,
        microphone: Option<String>,
    },
}

fn apply(entity: &mut EndpointConfig, change: &Change) {
    match change {
        Change::Camera(device) => {
            entity.set_video_capture(Some(device));
        }
        Change::ShareCamera { on, camera } => {
            let has_camera = entity
                .streams
                .iter()
                .any(|stream| stream.is_video_output() && stream.capture.is_some());
            if *on
                && !has_camera
                && let Some(camera) = camera
            {
                entity.set_video_capture(Some(camera));
            }
            entity.set_video_unmuted(None, *on);
        }
        Change::Microphone(device) => {
            entity.set_mic_sharing(Some(device));
        }
        Change::ShareMic { on, microphone } => {
            let has_mic = entity
                .streams
                .iter()
                .any(|stream| stream.mic_sharing && stream.direction == Direction::Out);
            if *on && !has_mic {
                entity.set_mic_sharing(Some(microphone.as_deref().unwrap_or(DEFAULT)));
            }
            entity.set_mic_unmuted(None, *on);
        }
    }
}

/// Makes `change` to the daemon's settings on `interface`, on a thread of
/// its own as the file waits for its lock, one change at a time in the
/// order asked; the app looks again once each is written.
pub fn change(interface: &str, change: Change) {
    static WORKER: OnceLock<Mutex<Sender<(String, Change)>>> = OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<(String, Change)>();
        let _ = std::thread::Builder::new()
            .name("plaa-sharing".into())
            .spawn(move || {
                for (interface, change) in receiver {
                    let edited = config::edit(&interface, |file| {
                        file.ensure_default(config::computer_name);
                        if let Some(entity) = file.default_entity_mut() {
                            apply(entity, &change);
                        }
                    });
                    if let Err(error) = edited {
                        eprintln!(
                            "plaa: could not change avb-endpointd's sharing on {interface}: {error}"
                        );
                    }
                    crate::post(crate::External::Sharing);
                }
            });
        Mutex::new(sender)
    });
    let _ = worker
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .send((interface.to_owned(), change));
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERA: &str = "/dev/v4l/by-id/usb-Anker_PowerConf_C200-video-index0";

    fn status(text: &str) -> DaemonStatus {
        toml::from_str(text).expect("status")
    }

    fn settings(text: &str) -> config::Config {
        toml::from_str(text).expect("settings")
    }

    const STATUS: &str = r#"
        pid = 1
        version = "0.5.0"
        features = ["video-output", "video-capture"]
        started = 0
        interface = "enp5s0"
        gptp = ""
        foreign_mrp = false

        [[endpoint]]
        entity_id = "0xa010a3ff70a8113f"
        name = "desk"
        default = true
        state = "streaming"

        [[endpoint.stream]]
        direction = "out"
        video = true
        name = "Video"
        channels = 0
        audio = "none"
        state = "waiting"
        capture_error = "the camera is gone"

        [[local_camera]]
        device = "/dev/v4l/by-id/usb-Anker_PowerConf_C200-video-index0"
        card = "Anker PowerConf C200: Anker Pow"
        formats = []
        modes = []
    "#;

    fn video(lines: &str) -> config::Config {
        settings(&format!(
            r#"
            [[endpoint]]
            name = "desk"
            instance = 0
            default = true

            [[endpoint.stream]]
            direction = "out"
            name = "Video"
            channels = 0
            video = true
            {lines}
            "#
        ))
    }

    #[test]
    fn reads_the_camera_and_whether_it_is_shared() {
        let file = video(&format!(
            "capture = \"{CAMERA}\"\nmuted = false\nunmuted_by = [\"always\"]"
        ));
        let sharing = from(&status(STATUS), file.default_entity());
        assert!(sharing.cameras_able);
        assert_eq!(sharing.camera.as_deref(), Some(CAMERA));
        assert!(sharing.camera_on);
        assert_eq!(sharing.camera_error.as_deref(), Some("the camera is gone"));
        assert_eq!(sharing.cameras[0].name, "Anker PowerConf C200");
        assert_eq!(sharing.entity, "0xa010a3ff70a8113f".parse().ok());
    }

    #[test]
    fn a_call_holding_the_camera_is_not_sharing() {
        let file = video(&format!(
            "capture = \"{CAMERA}\"\nmuted = false\nunmuted_by = [\"dbus:run.foon\"]"
        ));
        assert!(!from(&status(STATUS), file.default_entity()).camera_on);
        let file = video(&format!("capture = \"{CAMERA}\"\nmuted = true"));
        assert!(!from(&status(STATUS), file.default_entity()).camera_on);
    }

    #[test]
    fn an_older_daemon_cannot_share() {
        let older = STATUS.replace("\"video-capture\"", "\"dump\"");
        let sharing = from(&status(&older), None);
        assert!(sharing.running);
        assert!(!sharing.cameras_able);
    }

    #[test]
    fn sharing_sets_a_camera_where_none_is() {
        let mut file = video("");
        let entity = file.default_entity_mut().expect("entity");
        apply(
            entity,
            &Change::ShareCamera {
                on: true,
                camera: Some(CAMERA.into()),
            },
        );
        let stream = entity
            .streams
            .iter()
            .find(|stream| stream.is_video_output())
            .expect("video");
        assert_eq!(stream.capture.as_deref(), Some(CAMERA));
        assert!(shared(stream));
        apply(
            entity,
            &Change::ShareCamera {
                on: false,
                camera: None,
            },
        );
        let stream = entity
            .streams
            .iter()
            .find(|stream| stream.is_video_output())
            .expect("video");
        assert!(!shared(stream));
        assert_eq!(stream.capture.as_deref(), Some(CAMERA));
    }

    fn with_mic(status_text: &str) -> DaemonStatus {
        status(&format!(
            "{}\n[[local_microphone]]\ndevice = \"default\"\n\n[[local_microphone]]\ndevice = \"pipewire:NODE=alsa_input.usb-C200\"\ncard = \"C200: USB Audio\"\n",
            status_text.replace(
                "\"video-capture\"]",
                "\"video-capture\", \"mic-sharing\", \"held-off\"]"
            )
        ))
    }

    #[test]
    fn reads_the_shared_microphone_and_a_call_holding_it_off() {
        let file = video(&format!(
            "capture = \"{CAMERA}\"\nunmuted_by = [\"always\"]\nheld_off_by = [\"dbus:run.foon\"]\nmuted = true\n\n[[endpoint.stream]]\ndirection = \"out\"\nname = \"Mic\"\nchannels = 2\naudio = \"pipewire:NODE=alsa_input.usb-C200\"\nmic_sharing = true\nmuted = true\nunmuted_by = [\"always\"]\nheld_off_by = [\"dbus:run.foon\"]"
        ));
        let sharing = from(&with_mic(STATUS), file.default_entity());
        assert!(sharing.mics_able);
        assert_eq!(sharing.microphones[0].id, DEFAULT);
        assert_eq!(sharing.microphones[1].name, "C200");
        assert_eq!(
            sharing.microphone.as_deref(),
            Some("pipewire:NODE=alsa_input.usb-C200")
        );
        assert_eq!(sharing.mic_output.as_deref(), Some("Mic"));
        assert!(sharing.mic_on);
        assert!(sharing.mic_held);
        assert!(sharing.camera_on);
        assert!(sharing.camera_held);
    }

    #[test]
    fn sharing_a_microphone_adds_the_mic_output_once() {
        let mut file = video("");
        let entity = file.default_entity_mut().expect("entity");
        apply(
            entity,
            &Change::ShareMic {
                on: true,
                microphone: None,
            },
        );
        let mic = |entity: &EndpointConfig| {
            entity
                .streams
                .iter()
                .filter(|stream| stream.mic_sharing)
                .cloned()
                .collect::<Vec<_>>()
        };
        let added = mic(entity);
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].audio.as_deref(), Some(DEFAULT));
        assert!(shared(&added[0]));
        apply(
            entity,
            &Change::ShareMic {
                on: false,
                microphone: Some("pipewire:NODE=alsa_input.usb-C200".into()),
            },
        );
        let kept = mic(entity);
        assert_eq!(kept.len(), 1);
        assert!(!shared(&kept[0]));
        assert_eq!(kept[0].audio.as_deref(), Some(DEFAULT));
    }

    #[test]
    fn names_tell_alike_cameras_apart() {
        let named = names(
            [
                ("a".to_owned(), "C200: C200".to_owned()),
                ("b".to_owned(), "C200: C200".to_owned()),
                ("c".to_owned(), String::new()),
            ]
            .into_iter(),
        );
        let names: Vec<&str> = named.iter().map(|device| device.name.as_str()).collect();
        assert_eq!(names, ["C200", "C200 (2)", "c"]);
    }
}

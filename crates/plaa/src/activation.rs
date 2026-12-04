//! plaa on the session bus by its application ID, as
//! `org.freedesktop.Application` asks: D-Bus starts plaa by that name from
//! its service file, as avb-endpointd does to wake it when a controller
//! connects a stream to this computer (`ActivateAction("avb-connected")`,
//! the daemon's `wake` setting), or a call rings it
//! (`ActivateAction("avb-call")`, its `call` setting), and asks a running
//! plaa there.
//!
//! Started by the bus (`--gapplication-service`), plaa opens no window of
//! its own: it shows the stream connected to it, as it would running, and
//! quits once its windows close, or when nothing comes to show.

use std::collections::HashMap;

use plaa_media::Source;
use zbus::blocking::Connection;
use zbus::interface;
use zbus::zvariant::OwnedValue;

/// plaa's application ID, and so its name on the bus, as its desktop
/// entry's: a development build's is its own.
pub const NAME: &str = if plaa_store::paths::PRODUCTION {
    "run.plaa"
} else {
    "run.plaa.Devel"
};

/// The object the specification makes of the name.
const PATH: &str = if plaa_store::paths::PRODUCTION {
    "/run/plaa"
} else {
    "/run/plaa/Devel"
};

/// The action avb-endpointd asks for as a stream is connected to this
/// computer.
pub const CONNECTED: &str = "avb-connected";

/// The action avb-endpointd asks for as a call rings this computer, with
/// who rings as its parameter.
pub const CALL: &str = "avb-call";

/// What is asked of plaa through the bus.
pub enum Asked {
    /// Show plaa, as a launcher starting it does.
    Activate,
    /// Play these.
    Open(Vec<Source>),
    /// A controller connected a stream to this computer.
    Connected,
    /// A call rings this computer, as avb-endpointd says who rings.
    Call(String),
}

/// plaa's name on the bus. Dropping it leaves the bus.
pub struct Service {
    _connection: Connection,
}

/// Joins the session bus under plaa's name, handing what is asked to
/// `asked`. None without a session bus, or where the name is taken.
pub fn start(asked: impl Fn(Asked) + Send + Sync + 'static) -> Option<Service> {
    let application = Application {
        asked: Box::new(asked),
    };
    let connection = zbus::blocking::connection::Builder::session()
        .ok()?
        .serve_at(PATH, application)
        .ok()?
        .name(NAME)
        .ok()?
        .build()
        .ok()?;
    Some(Service {
        _connection: connection,
    })
}

struct Application {
    asked: Box<dyn Fn(Asked) + Send + Sync>,
}

#[interface(name = "org.freedesktop.Application")]
impl Application {
    fn activate(&self, _platform_data: HashMap<String, OwnedValue>) {
        (self.asked)(Asked::Activate);
    }

    fn open(&self, uris: Vec<String>, _platform_data: HashMap<String, OwnedValue>) {
        let sources = uris.iter().map(|uri| Source::parse(uri)).collect();
        (self.asked)(Asked::Open(sources));
    }

    fn activate_action(
        &self,
        action_name: String,
        parameter: Vec<OwnedValue>,
        _platform_data: HashMap<String, OwnedValue>,
    ) {
        if action_name == CONNECTED {
            (self.asked)(Asked::Connected);
        } else if action_name == CALL
            && let Some(text) = parameter
                .first()
                .and_then(|value| String::try_from(value.clone()).ok())
        {
            (self.asked)(Asked::Call(text));
        }
    }
}

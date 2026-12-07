//! On a Mac, plaa starts in the background as the person logs in while
//! calls are on, so that a call rings with no window of plaa's open:
//! nothing starts plaa for a call there, as avb-endpointd does on Linux.
//! A launch agent of the person's own, in `~/Library/LaunchAgents`,
//! starts it with `--background` at each login; macOS lists it among the
//! login items, under plaa's name, where it can be turned off. plaa
//! writes the agent while calls are on and takes it away once they are
//! off.

#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};

/// The option the agent starts plaa with.
pub const BACKGROUND: &str = "--background";

/// The agent's label, after the app's identifier, so that plaa and
/// plaa-dev each have their own.
fn label(bundle: Option<&str>) -> String {
    format!("{}.calls", bundle.unwrap_or("run.plaa"))
}

/// `text` as XML takes it between tags.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The agent starting `program` in the background at login, for the app
/// `bundle` is the identifier of, where it is one.
fn agent(program: &str, bundle: Option<&str>) -> String {
    let associated = bundle.map_or(String::new(), |bundle| {
        format!(
            "\t<key>AssociatedBundleIdentifiers</key>\n\t<string>{}</string>\n",
            escaped(bundle)
        )
    });
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \t<key>Label</key>\n\
         \t<string>{label}</string>\n\
         \t<key>ProgramArguments</key>\n\
         \t<array>\n\
         \t\t<string>{program}</string>\n\
         \t\t<string>{BACKGROUND}</string>\n\
         \t</array>\n\
         \t<key>RunAtLoad</key>\n\
         \t<true/>\n\
         \t<key>LimitLoadToSessionType</key>\n\
         \t<string>Aqua</string>\n\
         \t<key>ProcessType</key>\n\
         \t<string>Interactive</string>\n\
         {associated}\
         </dict>\n\
         </plist>\n",
        label = escaped(&label(bundle)),
        program = escaped(program),
    )
}

/// The identifier of the app plaa runs as, where it runs from a bundle.
#[cfg(target_os = "macos")]
fn bundle() -> Option<String> {
    use objc2_foundation::NSBundle;
    NSBundle::mainBundle()
        .bundleIdentifier()
        .map(|id| id.to_string())
}

/// Where the agent goes.
#[cfg(target_os = "macos")]
fn path(bundle: Option<&str>) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        Path::new(&home)
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", label(bundle))),
    )
}

/// Has plaa start in the background at login where `on` says, else not.
/// The agent is written only where it changes, as macOS tells the person
/// of each new one.
#[cfg(target_os = "macos")]
pub fn follow(on: bool) {
    let bundle = bundle();
    let Some(path) = path(bundle.as_deref()) else {
        return;
    };
    if !on {
        if path.exists()
            && let Err(error) = std::fs::remove_file(&path)
        {
            eprintln!("plaa: could not stop starting at login: {error}");
        }
        return;
    }
    let program = std::env::current_exe().and_then(|exe| exe.canonicalize());
    let Ok(program) = program else {
        return;
    };
    let text = agent(&program.to_string_lossy(), bundle.as_deref());
    if std::fs::read_to_string(&path).is_ok_and(|was| was == text) {
        return;
    }
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| plaa_store::atomic::write(&path, text.as_bytes()));
    if let Err(error) = written {
        eprintln!("plaa: could not start at login: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_starts_plaa_in_the_background_at_login() {
        let text = agent(
            "/Applications/plaa & more.app/Contents/MacOS/plaa",
            Some("run.plaa"),
        );
        assert!(text.contains("<string>run.plaa.calls</string>"));
        assert!(text.contains(
            "<string>/Applications/plaa &amp; more.app/Contents/MacOS/plaa</string>\n\
             \t\t<string>--background</string>"
        ));
        assert!(text.contains("<key>RunAtLoad</key>\n\t<true/>"));
        assert!(
            text.contains("<key>AssociatedBundleIdentifiers</key>\n\t<string>run.plaa</string>")
        );
        assert!(text.ends_with("</dict>\n</plist>\n"));
    }

    #[test]
    fn plaa_dev_and_a_build_out_of_a_bundle_have_agents_of_their_own() {
        assert_eq!(label(Some("run.plaa.dev")), "run.plaa.dev.calls");
        let text = agent("/Users/me/plaa/target/release/plaa", None);
        assert!(text.contains("<string>run.plaa.calls</string>"));
        assert!(!text.contains("AssociatedBundleIdentifiers"));
    }
}

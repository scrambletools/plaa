//! Files other apps ask plaa to open, such as from Files or a share sheet,
//! at launch as well as later. iOS gives them to the delegate of plaa's
//! scene, which Info.plist names (packaging/ios/bundle.sh) and iOS makes
//! itself. winit puts plaa's window in the scene.

#![allow(unsafe_code)]

use std::path::PathBuf;
use std::sync::OnceLock;

use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{ClassType, MainThreadOnly, define_class};
use objc2_foundation::NSSet;
use objc2_ui_kit::{
    UIOpenURLContext, UIResponder, UIScene, UISceneConnectionOptions, UISceneDelegate,
    UISceneSession, UIWindowSceneDelegate,
};

static HANDLER: OnceLock<Box<dyn Fn(Vec<PathBuf>) + Send + Sync>> = OnceLock::new();

define_class!(
    // SAFETY: UIResponder asks nothing of its subclasses, and this one has
    // no Drop.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlaaScene"]
    struct Scene;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for Scene {}

    // SAFETY: the methods have the signatures the protocol gives them.
    unsafe impl UISceneDelegate for Scene {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(
            &self,
            _scene: &UIScene,
            _session: &UISceneSession,
            options: &UISceneConnectionOptions,
        ) {
            open(&options.URLContexts());
        }

        #[unsafe(method(scene:openURLContexts:))]
        fn open_urls(&self, _scene: &UIScene, contexts: &NSSet<UIOpenURLContext>) {
            open(contexts);
        }
    }

    // SAFETY: as above.
    unsafe impl UIWindowSceneDelegate for Scene {}
);

fn open(contexts: &NSSet<UIOpenURLContext>) {
    let files: Vec<PathBuf> = contexts
        .iter()
        .map(|context| context.URL())
        .filter(|url| url.isFileURL())
        .filter_map(|url| crate::dialog_ios::open(&url))
        .collect();
    if let Some(handler) = HANDLER.get().filter(|_| !files.is_empty()) {
        handler(files);
    }
}

/// Sends the files other apps ask plaa to open to `handler`, from the app's
/// launch on. Call it before the event loop starts, as iOS looks the class
/// up by its name when the scene connects.
pub fn install(handler: impl Fn(Vec<PathBuf>) + Send + Sync + 'static) {
    let _ = HANDLER.set(Box::new(handler));
    Scene::class();
}

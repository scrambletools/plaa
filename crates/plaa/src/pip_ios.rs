//! The picture in a small window over other apps, which iOS draws from sample buffers.

#![allow(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Arc;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, ProtocolObject};
use objc2::{AnyThread, MainThreadMarker, define_class, msg_send};
use objc2_av_foundation::{
    AVLayerVideoGravityResizeAspect, AVQueuedSampleBufferRendering, AVSampleBufferDisplayLayer,
};
use objc2_av_kit::{
    AVPictureInPictureController, AVPictureInPictureControllerContentSource,
    AVPictureInPictureControllerDelegate, AVPictureInPictureSampleBufferPlaybackDelegate,
};
use objc2_core_foundation::{CFDictionary, CFRetained, CFString, CFType, kCFBooleanTrue};
use objc2_core_media::{
    CMClock, CMSampleBuffer, CMSampleTimingInfo, CMTime, CMTimeRange, CMVideoDimensions,
    CMVideoFormatDescriptionCreateForImageBuffer, kCMSampleAttachmentKey_DisplayImmediately,
    kCMTimeInvalid, kCMTimePositiveInfinity,
};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferCreate, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVPixelBufferIOSurfacePropertiesKey, kCVPixelFormatType_32BGRA,
};
use objc2_foundation::{NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSTimer};
use objc2_ui_kit::{UIApplication, UIView};
use objc2_video_toolbox::{
    VTPixelRotationSession, VTSessionSetProperty,
    kVTPixelRotationPropertyKey_FlipHorizontalOrientation, kVTPixelRotationPropertyKey_Rotation,
    kVTRotation_0, kVTRotation_180, kVTRotation_CCW90, kVTRotation_CW90,
};
use scramble_media::{Player, Transform, VideoFrame};

/// How long iOS has to say that the picture can float, in looks at the picture.
const PATIENCE: u32 = 180;
const LOOK_EVERY: f64 = 1.0 / 60.0;

unsafe extern "C" {
    fn CFDictionarySetValue(dictionary: *mut c_void, key: *const c_void, value: *const c_void);
    fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
}

struct Floating {
    player: Arc<Player>,
    transform: Transform,
    view: Retained<UIView>,
    layer: Retained<AVSampleBufferDisplayLayer>,
    controller: Retained<AVPictureInPictureController>,
    _delegate: Retained<Delegate>,
    timer: Retained<NSTimer>,
    rotation: Option<CFRetained<VTPixelRotationSession>>,
    shown: Option<u64>,
    paused: bool,
    looks: u32,
    ticks: u32,
    given: u32,
    last: String,
    started: bool,
    /// plaa itself ended it, or its window is coming back.
    expected: bool,
}

thread_local! {
    static FLOATING: RefCell<Option<Floating>> = const { RefCell::new(None) };
    static SUPPORTED: Cell<Option<bool>> = const { Cell::new(None) };
}

pub fn can_float() -> bool {
    SUPPORTED.get().unwrap_or_else(|| {
        // SAFETY: a class method without requirements.
        let supported = unsafe { AVPictureInPictureController::isPictureInPictureSupported() };
        SUPPORTED.set(Some(supported));
        supported
    })
}

define_class!(
    // SAFETY: NSObject has no requirements for its subclasses, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "PlaaFloatingPicture"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl AVPictureInPictureControllerDelegate for Delegate {
        #[unsafe(method(pictureInPictureControllerDidStartPictureInPicture:))]
        fn did_start(&self, _: &AVPictureInPictureController) {
            with(|floating| floating.changed());
            crate::post(crate::External::Floating {
                floating: true,
                closed: false,
            });
        }

        #[unsafe(method(pictureInPictureControllerDidStopPictureInPicture:))]
        fn did_stop(&self, _: &AVPictureInPictureController) {
            ended();
        }

        #[unsafe(method(pictureInPictureController:failedToStartPictureInPictureWithError:))]
        fn failed(&self, _: &AVPictureInPictureController, error: &objc2_foundation::NSError) {
            eprintln!("plaa: picture in picture: {error}");
            with(|floating| floating.expected = true);
            ended();
        }

        #[unsafe(method(pictureInPictureController:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:))]
        fn restore(
            &self,
            _: &AVPictureInPictureController,
            done: &DynBlock<dyn Fn(objc2::runtime::Bool)>,
        ) {
            with(|floating| floating.expected = true);
            done.call((objc2::runtime::Bool::YES,));
        }
    }

    unsafe impl AVPictureInPictureSampleBufferPlaybackDelegate for Delegate {
        #[unsafe(method(pictureInPictureController:setPlaying:))]
        fn set_playing(&self, _: &AVPictureInPictureController, playing: bool) {
            with(|floating| {
                if playing {
                    floating.player.play();
                } else {
                    floating.player.pause();
                }
            });
        }

        #[unsafe(method(pictureInPictureControllerTimeRangeForPlayback:))]
        fn time_range(&self, _: &AVPictureInPictureController) -> CMTimeRange {
            let times = with(|floating| {
                (
                    floating.player.position(),
                    floating.player.status().duration,
                )
            });
            // SAFETY: Core Media's own constants, clock and arithmetic.
            unsafe {
                let now = CMClock::host_time_clock().time().seconds();
                match times {
                    Some((position, Some(duration))) => CMTimeRange::new(
                        CMTime::with_seconds(now - position.as_secs_f64(), 600),
                        CMTime::with_seconds(duration.as_secs_f64(), 600),
                    ),
                    _ => CMTimeRange::new(CMTime::with_seconds(now, 600), kCMTimePositiveInfinity),
                }
            }
        }

        #[unsafe(method(pictureInPictureControllerIsPlaybackPaused:))]
        fn is_paused(&self, _: &AVPictureInPictureController) -> bool {
            with(|floating| floating.player.paused()).unwrap_or(true)
        }

        #[unsafe(method(pictureInPictureController:didTransitionToRenderSize:))]
        fn resized(&self, _: &AVPictureInPictureController, _: CMVideoDimensions) {}

        #[unsafe(method(pictureInPictureController:skipByInterval:completionHandler:))]
        fn skip(&self, _: &AVPictureInPictureController, by: CMTime, done: &DynBlock<dyn Fn()>) {
            with(|floating| {
                // SAFETY: arithmetic on the time alone.
                floating.player.seek_by(unsafe { by.seconds() });
                floating.changed();
            });
            done.call(());
        }
    }
);

/// What iOS asks while plaa is itself at work here goes unanswered.
fn with<T>(f: impl FnOnce(&mut Floating) -> T) -> Option<T> {
    FLOATING.with(|floating| floating.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Shows `player`'s picture over other apps, or ends that.
pub fn float(player: &Arc<Player>, transform: Transform) {
    if stop() {
        return;
    }
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let Some(floating) = Floating::new(main, player.clone(), transform) else {
        return;
    };
    // iOS asked as the controller was made, before there were answers here.
    floating.changed();
    FLOATING.with(|cell| *cell.borrow_mut() = Some(floating));
}

/// Goes on with what plays now, or ends with it.
pub fn follow(playing: Option<(&Arc<Player>, Transform)>) {
    match playing {
        Some((player, transform)) => {
            with(|floating| {
                if !Arc::ptr_eq(&floating.player, player) {
                    floating.player = player.clone();
                    floating.changed();
                }
                if floating.transform != transform {
                    floating.transform = transform;
                    floating.rotation = None;
                    floating.shown = None;
                }
            });
        }
        None => {
            stop();
        }
    }
}

fn stop() -> bool {
    let Some((controller, started)) = with(|floating| {
        floating.expected = true;
        (floating.controller.clone(), floating.started)
    }) else {
        return false;
    };
    if started {
        // SAFETY: on the main thread, where the controller was made.
        unsafe { controller.stopPictureInPicture() };
    } else {
        ended();
    }
    true
}

fn ended() {
    let Some(floating) = FLOATING.with(|cell| cell.borrow_mut().take()) else {
        return;
    };
    floating.timer.invalidate();
    floating.view.removeFromSuperview();
    crate::post(crate::External::Floating {
        floating: false,
        closed: !floating.expected,
    });
}

impl Floating {
    fn new(main: MainThreadMarker, player: Arc<Player>, transform: Transform) -> Option<Self> {
        #[allow(deprecated)]
        let window = UIApplication::sharedApplication(main).keyWindow()?;
        let view = UIView::new(main);
        view.setFrame(window.bounds());
        view.setUserInteractionEnabled(false);
        // SAFETY: the layer and the controller are made and used on the main thread, and the
        // delegate, which the controller does not keep, lives beside it.
        let (layer, delegate, controller) = unsafe {
            let layer = AVSampleBufferDisplayLayer::new();
            layer.setFrame(view.bounds());
            if let Some(gravity) = AVLayerVideoGravityResizeAspect {
                layer.setVideoGravity(gravity);
            }
            view.layer().addSublayer(&layer);
            // Behind plaa's own view, as iOS wants it on the screen.
            if std::env::var_os("PLAA_TRIAL_FRONT").is_some() {
                view.setFrame(objc2_core_foundation::CGRect::new(
                    objc2_core_foundation::CGPoint::new(100.0, 700.0),
                    objc2_core_foundation::CGSize::new(320.0, 180.0),
                ));
                layer.setFrame(view.bounds());
                window.addSubview(&view);
            } else {
                window.insertSubview_atIndex(&view, 0);
            }
            let delegate: Retained<Delegate> = msg_send![Delegate::alloc(), init];
            let source =
                AVPictureInPictureControllerContentSource::initWithSampleBufferDisplayLayer_playbackDelegate(
                    AVPictureInPictureControllerContentSource::alloc(),
                    &layer,
                    ProtocolObject::from_ref(&*delegate),
                );
            let controller = AVPictureInPictureController::initWithContentSource(
                AVPictureInPictureController::alloc(),
                &source,
            );
            controller.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            (layer, delegate, controller)
        };
        let look = RcBlock::new(|_: NonNull<NSTimer>| look());
        // SAFETY: the block runs on the main thread, whose run loop has the timer.
        let timer = unsafe {
            let timer = NSTimer::timerWithTimeInterval_repeats_block(LOOK_EVERY, true, &look);
            NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
            timer
        };
        let paused = player.paused();
        Some(Self {
            player,
            transform,
            view,
            layer,
            controller,
            _delegate: delegate,
            timer,
            rotation: None,
            shown: None,
            paused,
            looks: 0,
            ticks: 0,
            given: 0,
            last: String::new(),
            started: false,
            expected: false,
        })
    }

    /// iOS asks again how it plays and how long it is.
    fn changed(&self) {
        let controller = self.controller.clone();
        dispatch2::DispatchQueue::main().exec_async({
            let controller = dispatch2::MainThreadBound::new(
                controller,
                MainThreadMarker::new().expect("the picture floats from the main thread"),
            );
            move || {
                if let Some(main) = MainThreadMarker::new() {
                    // SAFETY: on the main thread.
                    unsafe { controller.get(main).invalidatePlaybackState() };
                }
            }
        });
    }

    fn show(&mut self) {
        let Some(frame) = self.player.picture() else {
            return;
        };
        if self.shown == Some(frame.id) {
            return;
        }
        self.shown = Some(frame.id);
        let shown = pixels(&frame)
            .and_then(|pixels| self.turned(pixels, frame.quarter_turns))
            .and_then(|pixels| sample(&pixels));
        self.last = format!(
            "surface {} id {} sample {}",
            frame.surface().is_some(),
            frame.id,
            shown.is_some()
        );
        if let Some(sample) = shown {
            self.given += 1;
            // SAFETY: a whole sample buffer, given on the main thread.
            unsafe {
                self.layer
                    .sampleBufferRenderer()
                    .enqueueSampleBuffer(&sample)
            };
        }
    }

    /// As the file and the edit turn and flip it, which the small window does not do.
    fn turned(
        &mut self,
        pixels: CFRetained<CVPixelBuffer>,
        own: u8,
    ) -> Option<CFRetained<CVPixelBuffer>> {
        let transform = self.transform.after_turns(own);
        if transform.is_identity() {
            return Some(pixels);
        }
        if self.rotation.is_none() {
            self.rotation = rotation(transform);
        }
        let (mut width, mut height) = (
            CVPixelBufferGetWidth(&pixels),
            CVPixelBufferGetHeight(&pixels),
        );
        if transform.turns % 2 == 1 {
            std::mem::swap(&mut width, &mut height);
        }
        let turned = buffer(width, height, CVPixelBufferGetPixelFormatType(&pixels))?;
        // SAFETY: both buffers are whole, and of the sizes the turn gives.
        let status = unsafe { self.rotation.as_ref()?.rotate_image(&pixels, &turned) };
        (status == 0).then_some(turned)
    }
}

fn note(floating: &Floating) {
    use std::io::Write;
    let Ok(home) = std::env::var("HOME") else {
        return;
    };
    // SAFETY: on the main thread.
    let (status, error, ready, active) = unsafe {
        let renderer = floating.layer.sampleBufferRenderer();
        (
            renderer.status(),
            renderer.error().map(|e| e.to_string()),
            renderer.isReadyForMoreMediaData(),
            floating.controller.isPictureInPictureActive(),
        )
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{home}/Documents/pip.txt"))
    {
        let _ = writeln!(
            file,
            "given {} {} status {status:?} error {error:?} ready {ready} active {active} paused {}",
            floating.given,
            floating.last,
            floating.player.paused()
        );
    }
}

fn look() {
    let start = with(|floating| {
        floating.show();
        floating.ticks += 1;
        if floating.ticks % 30 == 0 {
            note(floating);
        }
        let paused = floating.player.paused();
        if paused != floating.paused {
            floating.paused = paused;
            floating.changed();
        }
        if floating.started {
            return None;
        }
        floating.looks += 1;
        // SAFETY: on the main thread.
        if unsafe { floating.controller.isPictureInPicturePossible() } {
            floating.started = true;
            return Some(Some(floating.controller.clone()));
        }
        (floating.looks > PATIENCE).then_some(None)
    })
    .flatten();
    match start {
        // SAFETY: on the main thread, with nothing of plaa's borrowed as iOS calls back.
        Some(Some(controller)) => unsafe { controller.startPictureInPicture() },
        Some(None) => {
            eprintln!("plaa: iOS does not let the picture float");
            with(|floating| floating.expected = true);
            ended();
        }
        None => {}
    }
}

fn rotation(transform: Transform) -> Option<CFRetained<VTPixelRotationSession>> {
    let mut session = ptr::null_mut();
    // SAFETY: the session comes with a reference for the caller, and takes its own properties.
    unsafe {
        VTPixelRotationSession::create(None, NonNull::from(&mut session));
        let session = CFRetained::from_raw(NonNull::new(session)?);
        let turn = match transform.turns % 4 {
            0 => kVTRotation_0,
            1 => kVTRotation_CW90,
            2 => kVTRotation_180,
            _ => kVTRotation_CCW90,
        };
        VTSessionSetProperty(&session, kVTPixelRotationPropertyKey_Rotation, Some(turn));
        if transform.mirrored {
            // Flipped after the turn, a picture on its side is upside down instead.
            let flip = if transform.turns % 2 == 1 {
                objc2_video_toolbox::kVTPixelRotationPropertyKey_FlipVerticalOrientation
            } else {
                kVTPixelRotationPropertyKey_FlipHorizontalOrientation
            };
            VTSessionSetProperty(&session, flip, kCFBooleanTrue.map(|yes| yes as &CFType));
        }
        Some(session)
    }
}

fn buffer(width: usize, height: usize, format: u32) -> Option<CFRetained<CVPixelBuffer>> {
    let surface = CFDictionary::<CFString, CFType>::empty();
    // SAFETY: Core Video's own key, with the empty dictionary it asks for.
    let attributes = CFDictionary::<CFString, CFType>::from_slices(
        &[unsafe { kCVPixelBufferIOSurfacePropertiesKey }],
        &[surface.as_ref()],
    );
    let mut made = ptr::null_mut();
    // SAFETY: the buffer comes with a reference for the caller.
    unsafe {
        CVPixelBufferCreate(
            None,
            width,
            height,
            format,
            Some(attributes.as_opaque()),
            NonNull::from(&mut made),
        );
        Some(CFRetained::from_raw(NonNull::new(made)?))
    }
}

fn pixels(frame: &VideoFrame) -> Option<CFRetained<CVPixelBuffer>> {
    if let Some(surface) = frame.surface() {
        // SAFETY: the decoder's own buffer, which the frame keeps through this call.
        return Some(unsafe { CFRetained::retain(surface.cast::<CVPixelBuffer>()) });
    }
    let (width, height, rgba) = frame.to_rgba()?;
    let (width, height) = (width as usize, height as usize);
    let made = buffer(width, height, kCVPixelFormatType_32BGRA)?;
    // SAFETY: each row is written within the buffer's own, while it is locked.
    unsafe {
        if CVPixelBufferLockBaseAddress(&made, CVPixelBufferLockFlags(0)) != 0 {
            return None;
        }
        let stride = CVPixelBufferGetBytesPerRow(&made);
        let base = CVPixelBufferGetBaseAddress(&made).cast::<u8>();
        for (row, line) in rgba.chunks_exact(width * 4).take(height).enumerate() {
            let to = std::slice::from_raw_parts_mut(base.add(row * stride), width * 4);
            let (to, line) = (to.as_chunks_mut::<4>().0, line.as_chunks::<4>().0);
            for (to, [red, green, blue, _]) in to.iter_mut().zip(line) {
                *to = [*blue, *green, *red, 255];
            }
        }
        CVPixelBufferUnlockBaseAddress(&made, CVPixelBufferLockFlags(0));
    }
    Some(made)
}

/// The picture as a sample that shows at once.
fn sample(pixels: &CVPixelBuffer) -> Option<CFRetained<CMSampleBuffer>> {
    // SAFETY: what Core Media makes comes with a reference for the caller, and the
    // attachments are the sample's own dictionary.
    unsafe {
        let mut format = ptr::null();
        CMVideoFormatDescriptionCreateForImageBuffer(None, pixels, NonNull::from(&mut format));
        let format = CFRetained::from_raw(NonNull::new(format.cast_mut())?);
        let mut timing = CMSampleTimingInfo {
            duration: kCMTimeInvalid,
            presentationTimeStamp: CMClock::host_time_clock().time(),
            decodeTimeStamp: kCMTimeInvalid,
        };
        let mut made = ptr::null_mut();
        CMSampleBuffer::create_ready_with_image_buffer(
            None,
            pixels,
            &format,
            NonNull::from(&mut timing),
            NonNull::from(&mut made),
        );
        let made = CFRetained::from_raw(NonNull::new(made)?);
        let attachments = made.sample_attachments_array(true)?;
        let first = CFArrayGetValueAtIndex((&raw const *attachments).cast(), 0);
        CFDictionarySetValue(
            first.cast_mut().cast(),
            (&raw const *kCMSampleAttachmentKey_DisplayImmediately).cast(),
            (&raw const *kCFBooleanTrue?).cast(),
        );
        Some(made)
    }
}

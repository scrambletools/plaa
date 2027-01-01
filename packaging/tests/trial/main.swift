import AVFoundation
import AVKit
import UIKit

func note(_ words: String) {
    let file = NSHomeDirectory() + "/Documents/probe.txt"
    let old = (try? String(contentsOfFile: file, encoding: .utf8)) ?? ""
    try? (old + words + "\n").write(toFile: file, atomically: true, encoding: .utf8)
}

final class Screen: UIViewController, AVPictureInPictureControllerDelegate, AVPictureInPictureSampleBufferPlaybackDelegate {
    let covered = CommandLine.arguments.contains("covered")
    let layer = AVSampleBufferDisplayLayer()
    var controller: AVPictureInPictureController!
    var timer: Timer!
    var ticks = 0

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        view.backgroundColor = .white
        layer.frame = CGRect(x: 100, y: 500, width: 640, height: 360)
        view.layer.addSublayer(layer)
        if covered {
            let cover = UIView(frame: view.bounds)
            cover.backgroundColor = .gray
            view.addSubview(cover)
        }
        try? AVAudioSession.sharedInstance().setCategory(.playback)
        try? AVAudioSession.sharedInstance().setActive(true)
        controller = AVPictureInPictureController(contentSource: .init(sampleBufferDisplayLayer: layer, playbackDelegate: self))
        controller.delegate = self
        timer = Timer.scheduledTimer(withTimeInterval: 1.0 / 30, repeats: true) { [self] _ in tick() }
    }

    func tick() {
        ticks += 1
        var made: CVPixelBuffer?
        CVPixelBufferCreate(nil, 640, 360, kCVPixelFormatType_32BGRA, [kCVPixelBufferIOSurfacePropertiesKey: [:]] as CFDictionary, &made)
        let pixels = made!
        CVPixelBufferLockBaseAddress(pixels, [])
        let base = CVPixelBufferGetBaseAddress(pixels)!
        var red: UInt32 = 0xFFFF0000
        memset_pattern4(base, &red, CVPixelBufferGetBytesPerRow(pixels) * 360)
        CVPixelBufferUnlockBaseAddress(pixels, [])
        var format: CMVideoFormatDescription?
        CMVideoFormatDescriptionCreateForImageBuffer(allocator: nil, imageBuffer: pixels, formatDescriptionOut: &format)
        var timing = CMSampleTimingInfo(duration: .invalid, presentationTimeStamp: CMClockGetTime(CMClockGetHostTimeClock()), decodeTimeStamp: .invalid)
        var sample: CMSampleBuffer?
        CMSampleBufferCreateReadyWithImageBuffer(allocator: nil, imageBuffer: pixels, formatDescription: format!, sampleTiming: &timing, sampleBufferOut: &sample)
        let first = (CMSampleBufferGetSampleAttachmentsArray(sample!, createIfNecessary: true)! as NSArray)[0] as! NSMutableDictionary
        first[kCMSampleAttachmentKey_DisplayImmediately] = true
        layer.sampleBufferRenderer.enqueue(sample!)
        if ticks == 90 { controller.startPictureInPicture() }
        if ticks % 30 == 0 {
            note("\(ticks) possible \(controller.isPictureInPicturePossible) active \(controller.isPictureInPictureActive) status \(layer.sampleBufferRenderer.status.rawValue) error \(String(describing: layer.sampleBufferRenderer.error))")
        }
    }

    func pictureInPictureController(_ c: AVPictureInPictureController, failedToStartPictureInPictureWithError error: Error) { note("failed \(error)") }
    func pictureInPictureController(_: AVPictureInPictureController, setPlaying playing: Bool) {}
    func pictureInPictureControllerTimeRangeForPlayback(_: AVPictureInPictureController) -> CMTimeRange {
        CMTimeRange(start: CMTime(seconds: CMClockGetTime(CMClockGetHostTimeClock()).seconds - 10, preferredTimescale: 600), duration: CMTime(seconds: 60, preferredTimescale: 600))
    }
    func pictureInPictureControllerIsPlaybackPaused(_: AVPictureInPictureController) -> Bool { false }
    func pictureInPictureController(_: AVPictureInPictureController, didTransitionToRenderSize _: CMVideoDimensions) {}
    func pictureInPictureController(_: AVPictureInPictureController, skipByInterval _: CMTime, completion: @escaping () -> Void) { completion() }
}

final class Delegate: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    func application(_: UIApplication, didFinishLaunchingWithOptions _: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        window = UIWindow(frame: UIScreen.main.bounds)
        window!.rootViewController = Screen()
        window!.makeKeyAndVisible()
        return true
    }
}

UIApplicationMain(CommandLine.argc, CommandLine.unsafeArgv, nil, NSStringFromClass(Delegate.self))

// plaa draws its own controls, so they are found by place, in points, on an iPhone of 402 by 874.
import UIKit
import XCTest

final class Touch: XCTestCase {
    let given = ProcessInfo.processInfo.environment
    var plaa: XCUIApplication!

    override func setUp() {
        continueAfterFailure = true
        plaa = XCUIApplication(bundleIdentifier: given["PLAA"]!)
        XCUIDevice.shared.orientation = .portrait
    }

    func shot(_ name: String) {
        let file = "\(given["SHOTS"]!)/\(given["KIND"]!)-\(name).png"
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: file))
        XCTAssertEqual(plaa.state, .runningForeground, "plaa stopped: \(name)")
    }

    func point(_ x: Double, _ y: Double) -> XCUICoordinate {
        plaa.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y))
    }

    func tap(_ x: Double, _ y: Double, _ wait: Double, _ name: String) {
        point(x, y).tap()
        Thread.sleep(forTimeInterval: wait)
        shot(name)
    }

    func color(_ x: Double, _ y: Double) -> [Int] {
        guard let picture = XCUIScreen.main.screenshot().image.cgImage else { return [0, 0, 0] }
        let scale = Double(picture.width) / 402
        guard let pixel = picture.cropping(to: CGRect(x: x * scale, y: y * scale, width: 1, height: 1)),
            let one = CGContext(
                data: nil, width: 1, height: 1, bitsPerComponent: 8, bytesPerRow: 4,
                space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return [0, 0, 0] }
        one.draw(pixel, in: CGRect(x: 0, y: 0, width: 1, height: 1))
        guard let found = one.data?.assumingMemoryBound(to: UInt8.self) else { return [0, 0, 0] }
        return [Int(found[0]), Int(found[1]), Int(found[2])]
    }

    func light(_ x: Double, _ y: Double) -> Bool {
        color(x, y).min()! > 150
    }

    // The controls hide after a few seconds, on a slow Mac before the tap that follows them.
    func menu(_ x: Double, _ y: Double, over: (Double, Double), _ name: String) {
        for _ in 0..<5 {
            tap(x, y, 1, name)
            if light(over.0, over.1) { return }
            if light(201, 696) { point(201, 640).tap() }
            Thread.sleep(forTimeInterval: 0.5)
            point(201, 640).tap()
        }
        XCTFail("no menu opened: \(name)")
    }

    func open(_ files: [String]) {
        plaa.terminate()
        plaa.launchArguments = files
        plaa.launch()
        Thread.sleep(forTimeInterval: 5)
    }

    func testPlaying() {
        open([given["VIDEO"]!])
        plaa.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.75)).tap()
        Thread.sleep(forTimeInterval: 1)
        shot("controls")
        XCUIDevice.shared.orientation = .landscapeLeft
        Thread.sleep(forTimeInterval: 3)
        shot("landscape")
        plaa.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.6)).tap()
        Thread.sleep(forTimeInterval: 1)
        shot("landscape-controls")
        XCUIDevice.shared.orientation = .portrait
        Thread.sleep(forTimeInterval: 2)
        XCUIDevice.shared.press(.home)
        Thread.sleep(forTimeInterval: 3)
        plaa.activate()
        Thread.sleep(forTimeInterval: 3)
        shot("back")
    }

    func testTrimming() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([given["VIDEO"]!])
        tap(201, 640, 0.5, "bars")
        tap(92, 792, 1, "paused")
        menu(157, 111, over: (295, 200), "edits")
        tap(200, 161, 3, "trimming")
        point(312, 720).press(forDuration: 0.2, thenDragTo: point(210, 720))
        Thread.sleep(forTimeInterval: 2)
        shot("shorter")
        tap(344, 792, 3, "trimmed")
        tap(201, 111, 3, "export")
        tap(316, 606, 2, "exporting")
        Thread.sleep(forTimeInterval: 45)
        shot("exported")
    }

    func testFullScreen() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([given["VIDEO"]!])
        point(201, 640).tap()
        Thread.sleep(forTimeInterval: 0.5)
        tap(353, 790, 4, "full")
        plaa.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.6)).tap()
        Thread.sleep(forTimeInterval: 1)
        shot("full-controls")
    }

    func testPanels() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([given["VIDEO"]!])
        sweep(560, 330, "assistant")
        tap(370, 383, 2, "assistant-closed")
        sweep(560, 330, "assistant-again")
        sweep(352, 700, "assistant-swept-away")
        sweep(560, 330, "assistant-last")
        tap(150, 706, 3, "assistant-typing")
        plaa.typeText("Hello")
        Thread.sleep(forTimeInterval: 1)
        shot("assistant-typed")
    }

    func sweep(_ from: Double, _ to: Double, _ name: String) {
        point(201, from).press(forDuration: 0.05, thenDragTo: point(201, to))
        Thread.sleep(forTimeInterval: 2)
        shot(name)
    }

    func testStreams() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        for stream in given["STREAMS"]!.split(separator: " ") {
            let (name, address) = (stream.prefix { $0 != "=" }, stream.drop { $0 != "=" }.dropFirst())
            open([String(address)])
            Thread.sleep(forTimeInterval: 5)
            shot(String(name))
        }
    }

    func testCasting() throws {
        try XCTSkipIf(given["KIND"] != "iPhone" || given["CASTING"] != "1")
        open([given["VIDEO"]!])
        tap(201, 640, 0.5, "cast-bars")
        menu(310, 110, over: (300, 296), "more")
        tap(322, 270, 4, "cast-menu")
        for _ in 0..<15 where !found() { Thread.sleep(forTimeInterval: 2) }
        shot("cast-menu")
        tap(345, 322, 8, "casting")
    }

    // The TV's short name takes less room than the notes that none is found yet.
    func found() -> Bool {
        light(380, 308) && !light(200, 312)
    }

    func testFrames() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([given["VIDEO"]!])
        tap(201, 640, 0.5, "frame-bars")
        menu(310, 792, over: (380, 650), "speed")
        tap(300, 740, 1, "next-frame")
        plaa.pinch(withScale: 2, velocity: 2)
        Thread.sleep(forTimeInterval: 1)
        shot("pinched")
    }

    // The iPhone simulator has no picture in picture.
    func testSmallWindow() throws {
        try XCTSkipIf(given["KIND"] != "iPad")
        open([given["VIDEO"]!])
        plaa.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.75)).tap()
        Thread.sleep(forTimeInterval: 0.5)
        tap(852, 80, 4, "floating")
        XCUIDevice.shared.press(.home)
        Thread.sleep(forTimeInterval: 4)
        let file = "\(given["SHOTS"]!)/\(given["KIND"]!)-small-window.png"
        try XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: file))
        plaa.activate()
        Thread.sleep(forTimeInterval: 3)
        shot("small-window-back")
    }

    func testRecordingSound() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([])
        tap(201, 567, 4, "sound")
        for _ in 0..<15 where !ready() { Thread.sleep(forTimeInterval: 2) }
        shot("sound")
        tap(201, 638, 4, "recording")
        tap(201, 638, 4, "recorded")
    }

    // iOS may end an app some ten seconds after its microphone opened while its sound played, though not each time.
    func testRecordingFromAVideo() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        for round in 1...Int(given["ROUNDS"] ?? "20")! {
            open([given["VIDEO"]!])
            tap(201, 640, 0.5, "video-bars")
            menu(48, 111, over: (150, 185), "video-open")
            tap(140, 268, 3, "video-sound")
            for _ in 0..<15 where !ready() { Thread.sleep(forTimeInterval: 2) }
            XCTAssertTrue(ready(), "round \(round): the microphone did not open")
            Thread.sleep(forTimeInterval: 12)
            XCTAssertEqual(plaa.state, .runningForeground, "round \(round): plaa stopped")
            print("round \(round) done")
        }
    }

    // The record button is red once the microphone is open.
    func ready() -> Bool {
        let found = color(178, 638)
        return found[0] > 150 && found[1] < 80
    }

    func testOpening() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([])
        tap(374, 90, 3, "settings")
        open([])
        choose("Files")
        shot("picker")
    }

    func testLanguages() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        let languages = given["LANGUAGES"] ?? "ar bn fa he hi ja ko ta th ur zh-CN zh-TW"
        for language in languages.split(separator: " ") {
            plaa.launchEnvironment["PLAA_LANG"] = String(language)
            open([])
            shot("language-\(language)")
            tap(374, 90, 2, "language-\(language)-settings")
        }
    }

    func testPhotoLibrary() throws {
        open([])
        choose("Photo Library")
        let video = plaa.images["PXGGridLayout-Info"].firstMatch
        XCTAssertTrue(video.waitForExistence(timeout: 30), "the photo library shows no video")
        shot("library")
        video.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        Thread.sleep(forTimeInterval: 1)
        // "Add" up to iOS 26, "Done" from iOS 27.
        plaa.buttons.matching(NSPredicate(format: "label IN {'Add', 'Done'}")).firstMatch.tap()
        Thread.sleep(forTimeInterval: 6)
        shot("from-library")
        guard given["KIND"] == "iPhone" else { return }
        tap(201, 640, 0.5, "library-bars")
        tap(201, 111, 3, "library-export")
        tap(316, 606, 2, "library-exporting")
        Thread.sleep(forTimeInterval: 30)
        shot("library-exported")
    }

    func choose(_ from: String) {
        let open = given["KIND"] == "iPhone" ? CGVector(dx: 0.5, dy: 0.493) : CGVector(dx: 0.407, dy: 0.539)
        plaa.coordinate(withNormalizedOffset: open).tap()
        let choice = plaa.buttons[from].firstMatch
        XCTAssertTrue(choice.waitForExistence(timeout: 10), "Open does not offer \(from)")
        shot("open")
        choice.tap()
        Thread.sleep(forTimeInterval: 5)
    }
}

// Uses plaa by touch in Apple's simulator, for ios.sh, which installs plaa
// and looks at what it saves. plaa draws its own controls, so they are
// found by where they are: in points, on an iPhone of 402 by 874.
import XCTest

final class Touch: XCTestCase {
    let given = ProcessInfo.processInfo.environment
    var plaa: XCUIApplication!

    override func setUp() {
        continueAfterFailure = true
        plaa = XCUIApplication(bundleIdentifier: given["PLAA"]!)
        XCUIDevice.shared.orientation = .portrait
    }

    // The simulator writes to the Mac's own disk.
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

    func open(_ files: [String]) {
        plaa.terminate()
        plaa.launchArguments = files
        plaa.launch()
        Thread.sleep(forTimeInterval: 5)
    }

    // Any size of screen: the bars a tap shows, both ways up, and plaa
    // back from behind the home screen.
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

    // Trims a video of a minute to about its first half, and exports it.
    func testTrimming() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([given["VIDEO"]!])
        tap(201, 640, 0.5, "bars")
        tap(92, 792, 1, "paused")
        tap(157, 111, 2, "edits")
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

    // Full screen, where a wide video lies on its side.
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

    func testRecordingSound() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([])
        tap(201, 567, 4, "sound")
        tap(201, 638, 4, "recording")
        tap(201, 638, 4, "recorded")
    }

    func testOpening() throws {
        try XCTSkipIf(given["KIND"] != "iPhone")
        open([])
        tap(374, 90, 3, "settings")
        open([])
        tap(201, 431, 5, "picker")
    }
}

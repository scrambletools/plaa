// plaa draws its own controls, so they are found by their distance from the screen's edges, in points.
import XCTest

final class Shots: XCTestCase {
    let given = ProcessInfo.processInfo.environment
    var phone: Bool { given["KIND"]!.hasPrefix("iPhone") }
    // A wide phone's toolbar has one more button.
    var wide: Double { size.width > 420 ? 44 : 0 }
    var plaa: XCUIApplication!
    var size = CGSize.zero

    override func setUp() {
        plaa = XCUIApplication(bundleIdentifier: given["PLAA"]!)
    }

    func open(_ file: String?, _ orientation: UIDeviceOrientation, visualizer: String = "spectrum", dark: Bool = false, delay: Double = 10) {
        let settings = """
            appearance = "\(dark ? "dark" : "light")"
            system-accent = false
            accent-color = "#757575"
            language = "en"
            overlay-delay = \(delay)
            resume = false
            folder-playlists = false
            visualizer = "\(visualizer)"
            overlay = true
            """
        plaa.terminate()
        for name in ["plaa", "plaa-dev"] {
            try! settings.write(toFile: "\(given["SETTINGS"]!)/\(name)/\(name).toml", atomically: true, encoding: .utf8)
        }
        XCUIDevice.shared.orientation = orientation
        XCUIDevice.shared.appearance = dark ? .dark : .light
        plaa.launchArguments = file.map { ["\(given["DOCUMENTS"]!)/\($0)"] } ?? []
        plaa.launch()
        Thread.sleep(forTimeInterval: 8)
        size = plaa.frame.size
    }

    // Below zero counts from the right or the bottom.
    func tap(_ x: Double, _ y: Double, _ wait: Double = 1) {
        let x = x < 0 ? size.width + x : x, y = y < 0 ? size.height + y : y
        plaa.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y)).tap()
        Thread.sleep(forTimeInterval: wait)
    }

    func shot(_ name: String) {
        XCTAssertEqual(plaa.state, .runningForeground)
        let file = "\(given["SHOTS"]!)/\(given["KIND"]!)-\(name).png"
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: file))
    }

    func film(_ file: String = "Big Buck Bunny.mp4") {
        open(file, phone ? .portrait : .landscapeLeft)
        tap(phone ? 201 : 400, phone ? -234 : -200, 0.5)
        if phone { tap(92, -82) } else { tap(40, -70) }
        // The same frame however long the Mac took.
        if phone { tap(size.width > 420 ? 117 : 112, -154, 6) } else { tap(323, -70, 6) }
    }

    func testPlaying() {
        film()
        shot("1-playing")
    }

    func testTrimming() {
        film()
        tap(phone ? -245 - wide : -530, phone ? 111 : 80, 2)
        tap(phone ? -202 - wide : -509, phone ? 161 : 130, 4)
        shot("2-trimming")
    }

    func testExport() {
        film()
        tap(phone ? -201 - wide : -486, phone ? 111 : 80, 3)
        shot("3-export")
    }

    func testInspector() {
        film("Films/Big Buck Bunny.mp4")
        if phone { tap(-92, 111, 2) }
        tap(phone ? -80 : -268, phone ? 322 : 80, 3)
        shot("4-inspector")
    }

    func testSound() {
        open("Big Buck Bunny.m4a", phone ? .portrait : .landscapeLeft, visualizer: "prism", dark: true, delay: 1)
        Thread.sleep(forTimeInterval: 4)
        shot("5-prism")
        // An iPhone's floating bars would cover the spectrum.
        open("Big Buck Bunny.m4a", phone ? .portrait : .landscapeLeft, visualizer: phone ? "cover" : "spectrum")
        tap(size.width / 2, size.height / 2, 0.5)
        // Beside the cover, an iPad's wide screen has room for the inspector.
        if !phone { tap(-226, 80, 2) }
        shot("6-sound")
    }
}

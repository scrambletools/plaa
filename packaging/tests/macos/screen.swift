// Finds, clicks and scrolls what an app's windows show, by reading their text: run it without arguments for its usage.
import CoreGraphics
import Foundation
import ImageIO
import Vision

let arguments = Array(CommandLine.arguments.dropFirst())

struct Window {
    let number: Int
    let bounds: CGRect
}

func windows(of owner: String) -> [Window] {
    let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
    let list = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] ?? []
    return list.compactMap { window in
        guard window[kCGWindowOwnerName as String] as? String == owner,
            let number = window[kCGWindowNumber as String] as? Int,
            let area = window[kCGWindowBounds as String] as? NSDictionary,
            let bounds = CGRect(dictionaryRepresentation: area as CFDictionary),
            bounds.width > 60, bounds.height > 60
        else { return nil }
        return Window(number: number, bounds: bounds)
    }
}

func picture(of window: Window) -> CGImage? {
    let file = NSTemporaryDirectory() + "screen-\(getpid()).png"
    defer { try? FileManager.default.removeItem(atPath: file) }
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    capture.arguments = ["-x", "-o", "-l", String(window.number), file]
    guard (try? capture.run()) != nil else { return nil }
    capture.waitUntilExit()
    // In memory, as the file is gone before the picture is first decoded.
    guard let data = try? Data(contentsOf: URL(fileURLWithPath: file)),
        let source = CGImageSourceCreateWithData(data as CFData, nil)
    else { return nil }
    return CGImageSourceCreateImageAtIndex(source, 0, nil)
}

func lines(in window: Window) -> [VNRecognizedText] {
    guard let image = picture(of: window) else {
        complain("no picture of window \(window.number)")
        return []
    }
    // A sheet's picture is of the whole window it hangs on, which the list has too.
    let shape = Double(image.width) / Double(image.height)
    guard abs(shape * window.bounds.height / window.bounds.width - 1) < 0.02 else { return [] }
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.recognitionLanguages = ["en-US"]
    request.usesLanguageCorrection = false
    do {
        try VNImageRequestHandler(cgImage: image).perform([request])
    } catch {
        complain("text recognition: \(error)")
    }
    return (request.results ?? []).compactMap { $0.topCandidates(1).first }
}

func complain(_ text: String) {
    FileHandle.standardError.write(Data((text + "\n").utf8))
}

func area(of text: String, in owner: String, whole: Bool) -> CGRect? {
    for window in windows(of: owner) {
        let found = lines(in: window).compactMap { line -> CGRect? in
            guard let range = line.string.range(of: text, options: .caseInsensitive) else { return nil }
            if whole && line.string.trimmingCharacters(in: .whitespaces).count != text.count { return nil }
            return try? line.boundingBox(for: range)?.boundingBox
        }
        if let box = found.min(by: { $0.midY < $1.midY }) {
            return CGRect(
                x: window.bounds.minX + box.minX * window.bounds.width,
                y: window.bounds.minY + (1 - box.maxY) * window.bounds.height,
                width: box.width * window.bounds.width, height: box.height * window.bounds.height)
        }
    }
    return nil
}

func click(_ point: CGPoint) {
    print("clicked \(arguments[2]) at \(Int(point.x)),\(Int(point.y))")
    mouse(.mouseMoved, point)
    mouse(.leftMouseDown, point)
    mouse(.leftMouseUp, point)
}

func mouse(_ type: CGEventType, _ point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    usleep(150_000)
}

switch (arguments.first ?? "", arguments.count) {
case ("windows", 2):
    let open = windows(of: arguments[1])
    open.forEach { print($0.number, $0.bounds) }
    exit(open.isEmpty ? 1 : 0)
case ("read", 2):
    windows(of: arguments[1]).flatMap(lines).forEach { print($0.string) }
case ("find", 3):
    exit(area(of: arguments[2], in: arguments[1], whole: false) == nil ? 1 : 0)
case ("click", 3), ("press", 3):
    guard let found = area(of: arguments[2], in: arguments[1], whole: arguments[0] == "press") else { exit(1) }
    click(CGPoint(x: found.midX, y: found.midY))
case ("beside", 5):
    guard let found = area(of: arguments[2], in: arguments[1], whole: true),
        let across = Double(arguments[3]), let down = Double(arguments[4])
    else { exit(1) }
    let middle = windows(of: arguments[1]).first?.bounds.midX ?? found.midX
    click(CGPoint(x: found.minX + across * 2 * (middle - found.minX), y: found.midY + down))
case ("scroll", 3):
    guard let window = windows(of: arguments[1]).first, let lines = Int32(arguments[2]) else { exit(1) }
    mouse(.mouseMoved, CGPoint(x: window.bounds.midX, y: window.bounds.midY))
    CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: -lines, wheel2: 0, wheel3: 0)?
        .post(tap: .cghidEventTap)
case ("settings", 1):
    for down in [true, false] {
        let key = CGEvent(keyboardEventSource: nil, virtualKey: 43, keyDown: down)
        key?.flags = .maskCommand
        key?.post(tap: .cghidEventTap)
        usleep(100_000)
    }
default:
    print("usage: screen windows APP | read APP | find APP TEXT | click APP TEXT | press APP BUTTON | beside APP HEADING ACROSS DOWN | scroll APP LINES | settings")
    exit(2)
}

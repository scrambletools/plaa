// Finds, clicks and scrolls what an app's windows show, by reading their text: run it without arguments for its usage.
import CoreGraphics
import Foundation
import ImageIO
import Vision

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

struct Word {
    let line: String
    let text: String
    let box: CGRect
}

var words: [Word] = []

func tool(_ words: [String]) -> String {
    let run = Process(), pipe = Pipe()
    run.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    run.arguments = words
    run.standardOutput = pipe
    run.standardError = FileHandle.nullDevice
    guard (try? run.run()) != nil else { return "" }
    let output = pipe.fileHandleForReading.readDataToEndOfFile()
    run.waitUntilExit()
    return String(decoding: output, as: UTF8.self)
}

// Laid out as a page it finds the filled buttons, and as scattered text the rest.
func tesseract(_ file: String, width: Int) -> [Word] {
    let large = file + ".large.png"
    defer { try? FileManager.default.removeItem(atPath: large) }
    _ = tool(["sips", "--resampleWidth", String(width), file, "--out", large])
    return ["3", "11"].flatMap { read(tool(["tesseract", large, "-", "--psm", $0, "tsv"]), as: $0) }
}

func read(_ output: String, as mode: String) -> [Word] {
    let rows = output.split(separator: "\n").dropFirst().map {
        $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
    }
    guard let page = rows.first(where: { $0[0] == "1" }), let width = Double(page[8]), let height = Double(page[9])
    else { return [] }
    return rows.compactMap { row in
        guard row.count == 12, row[0] == "5", !row[11].trimmingCharacters(in: .whitespaces).isEmpty,
            let x = Double(row[6]), let y = Double(row[7]), let w = Double(row[8]), let h = Double(row[9])
        else { return nil }
        return Word(
            line: mode + "." + row[2...4].joined(separator: "."), text: row[11],
            box: CGRect(x: x / width, y: 1 - (y + h) / height, width: w / width, height: h / height))
    }
}

func boxes(of text: String, in words: [Word]) -> [CGRect] {
    let wanted = text.lowercased().split(separator: " ").map(String.init)
    guard words.count >= wanted.count else { return [] }
    return (0...(words.count - wanted.count)).compactMap { start in
        let run = words[start..<(start + wanted.count)]
        guard run.map({ $0.text.lowercased().trimmingCharacters(in: .punctuationCharacters) }) == wanted, Set(run.map(\.line)).count == 1 else { return nil }
        return run.dropFirst().reduce(run.first!.box) { $0.union($1.box) }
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
    if ProcessInfo.processInfo.environment["PLAA_TESSERACT"] != nil {
        words = tesseract(file, width: Int(window.bounds.width) * 3)
    }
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
    for level in [VNRequestTextRecognitionLevel.accurate, .fast] {
        let request = VNRecognizeTextRequest()
        request.recognitionLevel = level
        request.recognitionLanguages = ["en-US"]
        request.usesLanguageCorrection = false
        do {
            try VNImageRequestHandler(cgImage: image).perform([request])
        } catch {
            complain("text recognition: \(error)")
        }
        let found = (request.results ?? []).compactMap { $0.topCandidates(1).first }
        if !found.isEmpty { return found }
    }
    return []
}

func complain(_ text: String) {
    FileHandle.standardError.write(Data((text + "\n").utf8))
}

func area(of text: String, in owner: String, whole: Bool) -> CGRect? {
    for window in windows(of: owner) {
        let read = lines(in: window)
        let found = !words.isEmpty ? boxes(of: text, in: words) : read.compactMap { line -> CGRect? in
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
    print("clicked at \(Int(point.x)),\(Int(point.y))")
    mouse(.mouseMoved, point)
    mouse(.leftMouseDown, point)
    mouse(.leftMouseUp, point)
}

func mouse(_ type: CGEventType, _ point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    usleep(150_000)
}

let arguments = Array(CommandLine.arguments.dropFirst())
switch (arguments.first ?? "", arguments.count) {
case ("windows", 2):
    let open = windows(of: arguments[1])
    open.forEach { print($0.number, $0.bounds) }
    exit(open.isEmpty ? 1 : 0)
case ("read", 2):
    for window in windows(of: arguments[1]) {
        lines(in: window).forEach { print($0.string) }
        if !words.isEmpty { print(words.map(\.text).joined(separator: " ")) }
    }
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

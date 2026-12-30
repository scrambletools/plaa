import Vision
import AppKit
let arguments = CommandLine.arguments
let image = NSImage(contentsOfFile: arguments[1])!.cgImage(forProposedRect: nil, context: nil, hints: nil)!
let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
try VNImageRequestHandler(cgImage: image).perform([request])
let screen = CGDisplayBounds(CGMainDisplayID())
let matches = (request.results ?? []).filter { $0.topCandidates(1)[0].string == arguments[2] }
guard let box = matches.last?.boundingBox else { print("no \(arguments[2]) to tap"); exit(0) }
let point = CGPoint(x: box.midX * screen.width + Double(arguments[3])!, y: (1 - box.midY) * screen.height + Double(arguments[4])!)
print("tap \(arguments[2]) at \(point) of \(screen.size)")
for kind in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
    CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: point, mouseButton: .left)?.post(tap: .cghidEventTap)
    usleep(120000)
}

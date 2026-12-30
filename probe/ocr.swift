import Vision
import AppKit
let image = NSImage(contentsOfFile: CommandLine.arguments[1])!.cgImage(forProposedRect: nil, context: nil, hints: nil)!
let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
try VNImageRequestHandler(cgImage: image).perform([request])
for text in request.results ?? [] {
    let box = text.boundingBox
    print(String(format: "%.3f %.3f  %@", box.minX, 1 - box.maxY, text.topCandidates(1)[0].string))
}

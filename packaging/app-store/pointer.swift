// Moves the pointer, as a hand on the mouse would:
//
//   pointer X Y          to X, Y, in points from the top left
//   pointer X Y click    and clicks there
import CoreGraphics
import Foundation

let arguments = CommandLine.arguments
guard arguments.count > 2, let x = Double(arguments[1]), let y = Double(arguments[2]) else { exit(2) }
let end = CGPoint(x: x, y: y)
func post(_ kind: CGEventType, _ point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    usleep(40_000)
}
for step in 1...10 {
    post(.mouseMoved, CGPoint(x: end.x - Double(10 - step), y: end.y))
}
if arguments.count > 3 {
    post(.leftMouseDown, end)
    post(.leftMouseUp, end)
}

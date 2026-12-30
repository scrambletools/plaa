import AppKit
import PhotosUI
final class Delegate: NSObject, NSApplicationDelegate, PHPickerViewControllerDelegate {
    var window: NSWindow!
    func applicationDidFinishLaunching(_ note: Notification) {
        window = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 900, height: 600), styleMask: [.titled, .resizable], backing: .buffered, defer: false)
        window.contentViewController = NSViewController()
        window.contentViewController!.view = NSView(frame: NSRect(x: 0, y: 0, width: 900, height: 600))
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        var configuration = PHPickerConfiguration()
        configuration.filter = .videos
        configuration.selectionLimit = 0
        let picker = PHPickerViewController(configuration: configuration)
        picker.delegate = self
        picker.view.setFrameSize(NSSize(width: 800, height: 550))
        window.contentViewController!.presentAsSheet(picker)
        NSLog("picker shown")
    }
    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        NSLog("picked \(results.count)")
        for result in results {
            result.itemProvider.loadFileRepresentation(forTypeIdentifier: "public.movie") { url, error in
                NSLog("file \(String(describing: url)) \(String(describing: error))")
            }
        }
        picker.dismiss(nil)
    }
}
let delegate = Delegate()
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.delegate = delegate
NSApplication.shared.run()

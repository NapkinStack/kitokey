// Temporary (D282): a file saved through the system's dialog, then its folder shown, by each way there is.
import AppKit

@_silgen_name("by_the_system") func byTheSystem(_ arguments: UnsafePointer<CChar>) -> Int32
@_silgen_name("seen") func seen(_ folder: UnsafePointer<CChar>) -> Bool

let arguments = CommandLine.arguments
let mode = arguments[1]
let folder = arguments[2]
let home = ProcessInfo.processInfo.environment["HOME"] ?? NSHomeDirectory()
var lines: [String] = []

func done() {
    try? lines.joined(separator: "\n").write(toFile: home + "/said-\(mode).txt", atomically: true, encoding: .utf8)
    NSApp.terminate(nil)
}

func opened(_ what: String) {
    try? FileManager.default.removeItem(atPath: home + "/open-said.txt")
    let code = byTheSystem(what)
    let said = (try? String(contentsOfFile: home + "/open-said.txt", encoding: .utf8)) ?? ""
    lines.append("open ended \(code) \(said.trimmingCharacters(in: .whitespacesAndNewlines))")
}

func show(_ file: URL) {
    let parent = file.deletingLastPathComponent()
    lines.append("saved in the folder asked: \(parent.standardizedFileURL.path == folder)")
    do { try "x".write(to: file, atomically: false, encoding: .utf8); lines.append("written") } catch { lines.append("not written: \(error.localizedDescription)") }
    lines.append("is_dir \(seen(parent.path)), folder listed \((try? FileManager.default.contentsOfDirectory(atPath: parent.path)) != nil)")
    switch mode {
    case "open": opened(parent.path)
    case "openR": opened("-R\n" + file.path)
    case "workspace": lines.append("NSWorkspace.open answered \(NSWorkspace.shared.open(parent))")
    case "reveal": NSWorkspace.shared.activateFileViewerSelecting([file]); lines.append("asked")
    default: lines.append("nothing asked")
    }
}

final class Delegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        if mode == "own" { // a folder of the app's own container, as a meeting's
            let own = home + "/own"
            try? FileManager.default.createDirectory(atPath: own, withIntermediateDirectories: true)
            opened(own)
        } else if mode == "link" {
            opened("https://example.com/")
        } else {
            let panel = NSSavePanel()
            panel.directoryURL = URL(fileURLWithPath: folder)
            panel.nameFieldStringValue = "summary.md"
            NSApp.activate(ignoringOtherApps: true)
            if panel.runModal() == .OK, let url = panel.url { show(url) } else { lines.append("the dialog gave nothing") }
        }
        // Left alive a moment, as Kitokey is: a request to the Finder is not cut by the end of its asker.
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) { done() }
    }
}

let delegate = Delegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.run()

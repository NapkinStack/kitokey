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

let kept = URL(fileURLWithPath: home + "/kept.bookmark")

/// A meeting's folder under the one chosen, opened as « Open folder » does.
func meeting(_ chosen: String, _ how: String) {
    let folder = chosen + "/2026-12-26_10-00"
    lines.append("is_dir \(seen(folder)), listed \((try? FileManager.default.contentsOfDirectory(atPath: folder)) != nil)")
    opened(how + folder)
}

final class Delegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        switch mode {
        case "logs":
            let logs = home + "/Library/Logs/Kitokey"
            try? FileManager.default.createDirectory(atPath: logs, withIntermediateDirectories: true)
            opened(logs)
        case "own":
            let own = home + "/own/2026-12-26_10-00"
            try? FileManager.default.createDirectory(atPath: own, withIntermediateDirectories: true)
            opened(own)
        case "link": opened("https://example.com/")
        case "bundle": opened(Bundle.main.bundlePath + "/Contents/Resources/licences.html")
        case "chosen":
            let panel = NSOpenPanel()
            panel.canChooseDirectories = true
            panel.canChooseFiles = false
            panel.directoryURL = URL(fileURLWithPath: folder)
            NSApp.activate(ignoringOtherApps: true)
            if panel.runModal() == .OK, let url = panel.url {
                lines.append("the folder asked: \(url.standardizedFileURL.path == folder)")
                try? FileManager.default.createDirectory(atPath: url.path + "/2026-12-26_10-00", withIntermediateDirectories: true)
                do {
                    try url.bookmarkData(options: .withSecurityScope, includingResourceValuesForKeys: nil, relativeTo: nil).write(to: kept)
                    lines.append("bookmark kept")
                } catch { lines.append("no bookmark: \(error.localizedDescription)") }
                meeting(url.path, "")
            } else { lines.append("the dialog gave nothing") }
        case "again", "againR":
            var stale = false
            do {
                let url = try URL(resolvingBookmarkData: Data(contentsOf: kept), options: [.withSecurityScope, .withoutUI, .withoutMounting], relativeTo: nil, bookmarkDataIsStale: &stale)
                lines.append("stale \(stale), access \(url.startAccessingSecurityScopedResource())")
                meeting(url.path, mode == "againR" ? "-R\n" : "")
            } catch { lines.append("not resolved: \(error.localizedDescription)") }
        default: meeting(folder, "") // no right at all: what a refusal looks like
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) { done() }
    }
}

let delegate = Delegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.run()

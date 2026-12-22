// Temporary (#1758, #642): what a sandboxed app and the program it starts reach of a folder it was given.
import AppKit
import ServiceManagement

let home = URL(fileURLWithPath: NSHomeDirectory())
let arguments = CommandLine.arguments
let mode = arguments.count > 1 ? arguments[1] : "none"
let folder = arguments.count > 2 ? arguments[2] : ""

func say(_ line: String) {
    let file = home.appendingPathComponent("said.txt")
    if !FileManager.default.fileExists(atPath: file.path) { FileManager.default.createFile(atPath: file.path, contents: nil) }
    let handle = try! FileHandle(forWritingTo: file)
    handle.seekToEndOfFile()
    handle.write("\(mode): \(line)\n".data(using: .utf8)!)
    handle.closeFile()
}

func wrote(_ path: String, _ name: String) -> String {
    let fd = open(path + "/" + name, O_CREAT | O_WRONLY | O_TRUNC, 0o644)
    if fd < 0 { return "refused (\(String(cString: strerror(errno))))" }
    close(fd)
    return "written"
}

func child(_ path: String, _ name: String, _ bookmark: Data?) -> String {
    let process = Process()
    process.executableURL = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/probe-child")
    process.arguments = [path, name] + (bookmark.map { [$0.base64EncodedString()] } ?? [])
    let pipe = Pipe()
    process.standardOutput = pipe
    do { try process.run() } catch { return "not started (\(error))" }
    let said = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8) ?? ""
    process.waitUntilExit()
    return said.isEmpty ? "ended \(process.terminationStatus) saying nothing" : said.trimmingCharacters(in: .newlines)
}

func reach(_ url: URL, _ when: String) {
    say("\(when), the app: \(wrote(url.path, "app-\(mode)"))")
    say("\(when), its program, by the path: \(child(url.path, "child-\(mode)", nil))")
    do {
        let plain = try url.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil)
        say("\(when), its program, by a plain bookmark: \(child(url.path, "child-plain-\(mode)", plain))")
    } catch { say("\(when), no plain bookmark: \(error.localizedDescription)") }
}

func keep(_ url: URL) {
    do {
        let scoped = try url.bookmarkData(options: .withSecurityScope, includingResourceValuesForKeys: nil, relativeTo: nil)
        try scoped.write(to: home.appendingPathComponent("kept"))
        say("security-scoped bookmark made, \(scoped.count) bytes")
        say("its program, by the security-scoped bookmark: \(child(url.path, "child-scoped-\(mode)", scoped))")
    } catch { say("no security-scoped bookmark: \(error.localizedDescription)") }
}

func again() {
    say("by the path alone, the app: \(wrote(folder, "app-path"))")
    say("by the path alone, its program: \(child(folder, "child-path", nil))")
    guard let scoped = try? Data(contentsOf: home.appendingPathComponent("kept")) else { return say("no bookmark kept") }
    var stale = false
    do {
        let url = try URL(resolvingBookmarkData: scoped, options: .withSecurityScope, relativeTo: nil, bookmarkDataIsStale: &stale)
        say("resolved, stale \(stale), access \(url.startAccessingSecurityScopedResource())")
        reach(url, "bookmark opened")
    } catch { say("not resolved: \(error.localizedDescription)") }
}

func login() {
    let service = SMAppService.mainApp
    let names = ["notRegistered", "enabled", "requiresApproval", "notFound"]
    func status() -> String { names[service.status.rawValue] }
    say("login item: \(status()) at first")
    do { try service.register(); say("login item registered: \(status())") } catch { say("not registered: \(error)") }
    do { try service.unregister(); say("login item unregistered: \(status())") } catch { say("not unregistered: \(error)") }
}

final class Delegate: NSObject, NSApplicationDelegate {
    var given = false
    func application(_ application: NSApplication, open urls: [URL]) {
        given = true
        reach(urls[0], "folder given")
        keep(urls[0])
        NSApp.terminate(nil)
    }
    func applicationDidFinishLaunching(_ notification: Notification) {
        switch mode {
        case "again": again(); NSApp.terminate(nil)
        case "login": login(); NSApp.terminate(nil)
        case "panel":
            let panel = NSOpenPanel()
            panel.canChooseDirectories = true
            panel.canChooseFiles = false
            panel.directoryURL = URL(fileURLWithPath: folder)
            NSApp.activate(ignoringOtherApps: true)
            if panel.runModal() == .OK, let url = panel.url {
                say("the dialog's choice is the folder: \(url.standardizedFileURL.path == folder)")
                reach(url, "folder chosen in the dialog")
                keep(url)
            } else { say("the dialog was closed with no choice") }
            NSApp.terminate(nil)
        default:
            DispatchQueue.main.asyncAfter(deadline: .now() + 10) {
                if !self.given { say("no folder given within 10 s"); NSApp.terminate(nil) }
            }
        }
    }
}

let delegate = Delegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.run()

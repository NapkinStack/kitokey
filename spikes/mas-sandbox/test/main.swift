// Kitokey Test — the Mac App Store spike, a throwaway probe, not product code.
//
// The question: can an app under the App Sandbox record the sound another app plays? Kitokey needs
// it for the other side of a call, and App Review Guidelines 2.4.5 (i) ask a Mac App Store app to be
// sandboxed. One button opens Kitokey Tone (not sandboxed, 440 Hz) and records 5 s by each path:
//   1. Core Audio's process tap on Kitokey Tone (AudioHardwareCreateProcessTap, macOS 14.2+);
//   2. ScreenCaptureKit's audio (SCStreamConfiguration.capturesAudio, macOS 13.0+);
//   3. the microphone, as a control: it hears the tone through the speakers.
// For each: its status, its RMS level, its dominant frequency, or the exact error. No sound is kept,
// only these numbers: on the screen, and in Downloads/kitokey-sandbox-result.json.
// A tap the user refused does not fail: it hears silence. So the verdict reads the level and the
// frequency, never the absence of an error. `--auto` runs the test at launch and quits (CI).

import AVFoundation
import AppKit
import CoreAudio
import CoreMedia
import ScreenCaptureKit

let seconds = 5.0
/// The reading threshold, written before any run: a path is viable when its RMS level is above
/// this and its dominant frequency within `tolerance` of the tone's.
let thresholdDBFS: Float = -50
let tone = 440.0
let tolerance = 10.0
let toneID = "com.kitokey.spike.tone"

// MARK: - What a path heard

/// Mono samples from any thread, kept only to be measured.
final class Heard: @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [Float] = []
    private(set) var buffers = 0
    var rate: Double = 48_000

    func add(_ list: UnsafeMutableAudioBufferListPointer, interleaved channels: Int = 1) {
        guard let first = list.first, let data = first.mData else { return }
        let count = Int(first.mDataByteSize) / MemoryLayout<Float>.size
        let floats = data.assumingMemoryBound(to: Float.self)
        let step = max(channels, 1)
        lock.lock()
        defer { lock.unlock() }
        buffers += 1
        var index = 0
        while index < count {
            samples.append(floats[index])
            index += step
        }
    }

    func add(_ floats: UnsafePointer<Float>, count: Int) {
        lock.lock()
        defer { lock.unlock() }
        buffers += 1
        samples.append(contentsOf: UnsafeBufferPointer(start: floats, count: count))
    }

    func measure(_ path: String) -> Result {
        lock.lock()
        let kept = samples
        let delivered = buffers
        lock.unlock()
        guard delivered > 0, !kept.isEmpty else {
            return Result(path: path, status: "no_audio", rms_dbfs: nil, dominant_hz: nil, buffers: delivered, viable: false,
                          error: "no buffer delivered in \(Int(seconds)) s")
        }
        let squares = kept.reduce(0.0) { $0 + Double($1) * Double($1) }
        let rms = (squares / Double(kept.count)).squareRoot()
        let db = rms > 0 ? Float(20 * log10(rms)) : -Float.infinity
        let hz = dominant(kept, rate: rate)
        let viable = db > thresholdDBFS && hz.map { abs($0 - tone) <= tolerance } == true
        return Result(path: path, status: viable ? "ok" : (db > thresholdDBFS ? "heard_not_the_tone" : "silence"),
                      rms_dbfs: db.isFinite ? (db * 10).rounded() / 10 : nil, dominant_hz: hz, buffers: delivered, viable: viable,
                      error: viable || db > thresholdDBFS ? nil : "below \(Int(thresholdDBFS)) dBFS: refused, or nothing heard")
    }
}

/// The strongest frequency from 100 to 2000 Hz, 1 Hz apart (Goertzel), over the middle second.
func dominant(_ samples: [Float], rate: Double) -> Double? {
    let length = min(Int(rate), samples.count)
    guard length > 1000 else { return nil }
    let start = (samples.count - length) / 2
    let window = samples[start..<(start + length)]
    var best = (hz: 0.0, power: 0.0)
    for hz in stride(from: 100.0, through: 2000.0, by: 1.0) {
        let coefficient = 2 * cos(2 * Double.pi * hz / rate)
        var (s1, s2) = (0.0, 0.0)
        for sample in window {
            let s0 = Double(sample) + coefficient * s1 - s2
            s2 = s1
            s1 = s0
        }
        let power = s1 * s1 + s2 * s2 - coefficient * s1 * s2
        if power > best.power { best = (hz, power) }
    }
    return best.power > 0 ? best.hz : nil
}

struct Result: Codable, Sendable {
    let path: String
    let status: String  // ok · heard_not_the_tone · silence · no_audio · error · not_run · timeout
    let rms_dbfs: Float?
    let dominant_hz: Double?
    let buffers: Int
    let viable: Bool
    let error: String?

    static func failed(_ path: String, _ error: String, status: String = "error") -> Result {
        Result(path: path, status: status, rms_dbfs: nil, dominant_hz: nil, buffers: 0, viable: false, error: error)
    }

    var line: String {
        let level = rms_dbfs.map { String(format: "%.1f dBFS", $0) } ?? "—"
        let hz = dominant_hz.map { String(format: "%.0f Hz", $0) } ?? "—"
        return "\(viable ? "✅" : "❌") \(path) : \(status), \(level), \(hz)\(error.map { " — \($0)" } ?? "")"
    }
}

func status(_ code: OSStatus) -> String {
    let bytes = withUnsafeBytes(of: code.bigEndian) { Array($0) }
    let fourCC = bytes.allSatisfy { $0 >= 32 && $0 < 127 } ? " '\(String(decoding: bytes, as: UTF8.self))'" : ""
    return "OSStatus \(code)\(fourCC)"
}

func describe(_ error: Error) -> String {
    let ns = error as NSError
    return "\(ns.domain) \(ns.code): \(ns.localizedDescription)"
}

func pause(_ seconds: Double) async { try? await Task.sleep(nanoseconds: UInt64(seconds * 1e9)) }

/// The call a path is in, named when its time runs out.
final class Stage: @unchecked Sendable {
    private let lock = NSLock()
    private var name = "starting"
    func set(_ value: String) { lock.lock(); name = value; lock.unlock() }
    var now: String { lock.lock(); defer { lock.unlock() }; return name }
}

/// A path's result, or a named failure once `limit` seconds have passed: a call waiting on a
/// dialog no one answers (a CI runner) must not hold the run.
func limited(_ limit: Double, _ path: String, _ work: @escaping @Sendable (Stage) async -> Result) async -> Result {
    let stage = Stage()
    return await within(limit, fallback: Result.failed(path, "PLACEHOLDER", status: "timeout")) { answer in
        Task { answer(await work(stage)) }
    }.named(stage, limit)
}

extension Result {
    func named(_ stage: Stage, _ limit: Double) -> Result {
        guard status == "timeout" else { return self }
        return .failed(path, "no answer within \(Int(limit)) s, waiting in \(stage.now)", status: "timeout")
    }
}

/// Resumes a continuation once, whoever answers first.
final class Once: @unchecked Sendable {
    let lock = NSLock()
    var done = false
    init() {}
}

/// The answer of `ask`, or `fallback` once `limit` seconds have passed without one: a permission
/// dialog no one answers (a CI runner) must not hold the run.
func within<T: Sendable>(_ limit: Double, fallback: T, _ ask: @escaping (@escaping @Sendable (T) -> Void) -> Void) async -> T {
    let once = Once()
    return await withCheckedContinuation { continuation in
        let finish: @Sendable (T) -> Void = { value in
            once.lock.lock()
            defer { once.lock.unlock() }
            guard !once.done else { return }
            once.done = true
            continuation.resume(returning: value)
        }
        ask(finish)
        DispatchQueue.global().asyncAfter(deadline: .now() + limit) { finish(fallback) }
    }
}

// MARK: - 1. Core Audio's process tap on Kitokey Tone

@available(macOS 14.2, *)
func tap(pid: pid_t?, stage: Stage) async -> Result {
    let path = "1. Core Audio process tap"
    guard let pid else { return .failed(path, "Kitokey Tone did not start", status: "not_run") }
    var address = AudioObjectPropertyAddress(
        mSelector: kAudioHardwarePropertyTranslatePIDToProcessObject,
        mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var asked = pid
    var process = AudioObjectID(kAudioObjectUnknown)
    var size = UInt32(MemoryLayout<AudioObjectID>.size)
    stage.set("kAudioHardwarePropertyTranslatePIDToProcessObject")
    var code = AudioObjectGetPropertyData(
        AudioObjectID(kAudioObjectSystemObject), &address, UInt32(MemoryLayout<pid_t>.size), &asked, &size, &process)
    guard code == noErr, process != kAudioObjectUnknown else {
        return .failed(path, "Kitokey Tone's process object: \(status(code)), object \(process)")
    }
    let description = CATapDescription(stereoMixdownOfProcesses: [process])
    description.uuid = UUID()
    description.isPrivate = true
    description.muteBehavior = .unmuted
    var tapID = AudioObjectID(kAudioObjectUnknown)
    stage.set("AudioHardwareCreateProcessTap")
    code = AudioHardwareCreateProcessTap(description, &tapID)
    guard code == noErr else { return .failed(path, "AudioHardwareCreateProcessTap: \(status(code))") }
    defer { AudioHardwareDestroyProcessTap(tapID) }

    let heard = Heard()
    var format = AudioStreamBasicDescription()
    size = UInt32(MemoryLayout<AudioStreamBasicDescription>.size)
    address.mSelector = kAudioTapPropertyFormat
    if AudioObjectGetPropertyData(tapID, &address, 0, nil, &size, &format) == noErr, format.mSampleRate > 0 {
        heard.rate = format.mSampleRate
    }
    let interleaved = format.mFormatFlags & kAudioFormatFlagIsNonInterleaved == 0 ? Int(format.mChannelsPerFrame) : 1

    let aggregate: [String: Any] = [
        kAudioAggregateDeviceNameKey: "kitokey-sandbox-test",
        kAudioAggregateDeviceUIDKey: UUID().uuidString,
        kAudioAggregateDeviceIsPrivateKey: true,
        kAudioAggregateDeviceIsStackedKey: false,
        kAudioAggregateDeviceTapAutoStartKey: true,
        kAudioAggregateDeviceTapListKey: [[kAudioSubTapDriftCompensationKey: true, kAudioSubTapUIDKey: description.uuid.uuidString]],
    ]
    var device = AudioObjectID(kAudioObjectUnknown)
    stage.set("AudioHardwareCreateAggregateDevice")
    code = AudioHardwareCreateAggregateDevice(aggregate as CFDictionary, &device)
    guard code == noErr else { return .failed(path, "AudioHardwareCreateAggregateDevice: \(status(code))") }
    defer { AudioHardwareDestroyAggregateDevice(device) }

    var proc: AudioDeviceIOProcID?
    code = AudioDeviceCreateIOProcIDWithBlock(&proc, device, DispatchQueue(label: "tap")) { _, input, _, _, _ in
        heard.add(UnsafeMutableAudioBufferListPointer(UnsafeMutablePointer(mutating: input)), interleaved: interleaved)
    }
    guard code == noErr, let proc else { return .failed(path, "AudioDeviceCreateIOProcIDWithBlock: \(status(code))") }
    defer { AudioDeviceDestroyIOProcID(device, proc) }
    // The first start of a device holding a tap asks for « system audio recording ».
    stage.set("AudioDeviceStart")
    code = AudioDeviceStart(device, proc)
    guard code == noErr else { return .failed(path, "AudioDeviceStart: \(status(code))") }
    stage.set("recording")
    await pause(seconds)
    stage.set("AudioDeviceStop")
    AudioDeviceStop(device, proc)
    stage.set("AudioHardwareDestroyAggregateDevice")
    return heard.measure(path)
}

// MARK: - 2. ScreenCaptureKit's audio

final class Capture: NSObject, SCStreamOutput, SCStreamDelegate, @unchecked Sendable {
    let heard = Heard()
    var stopped: Error?

    func stream(_ stream: SCStream, didOutputSampleBuffer buffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .audio, buffer.isValid else { return }
        var needed = 0
        CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            buffer, bufferListSizeNeededOut: &needed, bufferListOut: nil, bufferListSize: 0,
            blockBufferAllocator: nil, blockBufferMemoryAllocator: nil, flags: 0, blockBufferOut: nil)
        guard needed > 0 else { return }
        let raw = UnsafeMutableRawPointer.allocate(byteCount: needed, alignment: 16)
        defer { raw.deallocate() }
        let list = raw.bindMemory(to: AudioBufferList.self, capacity: 1)
        var block: CMBlockBuffer?
        let code = CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            buffer, bufferListSizeNeededOut: nil, bufferListOut: list, bufferListSize: needed,
            blockBufferAllocator: nil, blockBufferMemoryAllocator: nil,
            flags: kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment, blockBufferOut: &block)
        if code == noErr { heard.add(UnsafeMutableAudioBufferListPointer(list)) }
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) { stopped = error }
}

func screenCaptureKit(stage: Stage) async -> Result {
    let path = "2. ScreenCaptureKit audio"
    do {
        // Throws when « Screen & System Audio Recording » is not allowed for this app.
        stage.set("SCShareableContent")
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
        guard let display = content.displays.first else { return .failed(path, "no display offered") }
        let filter = SCContentFilter(display: display, excludingApplications: [], exceptingWindows: [])
        let configuration = SCStreamConfiguration()
        configuration.capturesAudio = true
        configuration.excludesCurrentProcessAudio = true
        configuration.sampleRate = 48_000
        configuration.channelCount = 1
        configuration.width = 2
        configuration.height = 2
        configuration.minimumFrameInterval = CMTime(value: 1, timescale: 1)
        let output = Capture()
        output.heard.rate = 48_000
        let stream = SCStream(filter: filter, configuration: configuration, delegate: output)
        let queue = DispatchQueue(label: "sck")
        try stream.addStreamOutput(output, type: .audio, sampleHandlerQueue: queue)
        // Without a screen output, the stream logs an error for each frame it cannot hand over.
        try stream.addStreamOutput(output, type: .screen, sampleHandlerQueue: queue)
        stage.set("SCStream.startCapture")
        try await stream.startCapture()
        stage.set("recording")
        await pause(seconds)
        stage.set("SCStream.stopCapture")
        try? await stream.stopCapture()
        if let stopped = output.stopped { return .failed(path, "stopped: \(describe(stopped))") }
        return output.heard.measure(path)
    } catch {
        return .failed(path, describe(error))
    }
}

// MARK: - 3. The microphone, a control

func microphone(stage: Stage) async -> Result {
    let path = "3. Microphone (control)"
    stage.set("AVCaptureDevice.requestAccess")
    let allowed = await AVCaptureDevice.requestAccess(for: .audio)
    guard allowed else { return .failed(path, "microphone access refused", status: "silence") }
    let engine = AVAudioEngine()
    let input = engine.inputNode
    let format = input.outputFormat(forBus: 0)
    guard format.sampleRate > 0, format.channelCount > 0 else { return .failed(path, "no input device") }
    let heard = Heard()
    heard.rate = format.sampleRate
    input.installTap(onBus: 0, bufferSize: 4096, format: format) { buffer, _ in
        if let channel = buffer.floatChannelData?[0] { heard.add(channel, count: Int(buffer.frameLength)) }
    }
    stage.set("AVAudioEngine.start")
    do { try engine.start() } catch { return .failed(path, "AVAudioEngine.start: \(describe(error))") }
    stage.set("recording")
    await pause(seconds)
    stage.set("AVAudioEngine.stop")
    engine.stop()
    input.removeTap(onBus: 0)
    return heard.measure(path)
}

// MARK: - The run

struct Report: Codable {
    let app_version: String
    let macos: String
    let chip: String
    let sandboxed: Bool
    let tone_hz: Double
    let threshold: String
    let mac_app_store_possible: Bool
    let paths: [Result]
}

func chip() -> String {
    var size = 0
    sysctlbyname("machdep.cpu.brand_string", nil, &size, nil, 0)
    var bytes = [CChar](repeating: 0, count: max(size, 1))
    sysctlbyname("machdep.cpu.brand_string", &bytes, &size, nil, 0)
    let name = String(cString: bytes)
    return name.isEmpty ? "unknown" : name
}

/// The user's real Downloads folder: in the sandbox, home is the container's, and
/// `com.apple.security.files.downloads.read-write` opens the real one.
func downloads() -> URL {
    let home = getpwuid(getuid()).flatMap { String(validatingUTF8: $0.pointee.pw_dir) } ?? NSHomeDirectory()
    return URL(fileURLWithPath: home).appendingPathComponent("Downloads")
}

func openTone() async -> (pid_t?, String?) {
    let beside = Bundle.main.bundleURL.deletingLastPathComponent().appendingPathComponent("Kitokey Tone.app")
    let url = FileManager.default.fileExists(atPath: beside.path)
        ? beside : NSWorkspace.shared.urlForApplication(withBundleIdentifier: toneID)
    guard let url else { return (nil, "Kitokey Tone.app not found beside Kitokey Test, nor by its identifier") }
    let configuration = NSWorkspace.OpenConfiguration()
    configuration.activates = false
    do {
        let app = try await NSWorkspace.shared.openApplication(at: url, configuration: configuration)
        await pause(1.5)  // its engine started, it is a Core Audio client
        return (app.processIdentifier, nil)
    } catch {
        return (nil, "NSWorkspace.openApplication: \(describe(error))")
    }
}

@MainActor
func run(say: @escaping (String) -> Void) async -> URL? {
    say("Ouverture de Kitokey Tone…")
    let (pid, toneError) = await openTone()
    if let toneError { say("❌ \(toneError)") }
    var results: [Result] = []
    say("1/3 — process tap de Core Audio, 5 s…")
    if #available(macOS 14.2, *) {
        results.append(await limited(20, "1. Core Audio process tap") { await tap(pid: pid, stage: $0) })
    } else {
        results.append(.failed("1. Core Audio process tap", "needs macOS 14.2 (AudioHardwareCreateProcessTap)", status: "not_run"))
    }
    say(results.last!.line)
    say("2/3 — audio de ScreenCaptureKit, 5 s…")
    results.append(await limited(20, "2. ScreenCaptureKit audio") { await screenCaptureKit(stage: $0) })
    say(results.last!.line)
    say("3/3 — micro (contrôle), 5 s…")
    results.append(await limited(20, "3. Microphone (control)") { await microphone(stage: $0) })
    say(results.last!.line)
    let possible = results.prefix(2).contains { $0.viable }
    let report = Report(
        app_version: Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "?",
        macos: ProcessInfo.processInfo.operatingSystemVersionString,
        chip: chip(),
        sandboxed: ProcessInfo.processInfo.environment["APP_SANDBOX_CONTAINER_ID"] != nil,
        tone_hz: tone,
        threshold: "a path is viable when its RMS level is above \(Int(thresholdDBFS)) dBFS and its dominant frequency within ±\(Int(tolerance)) Hz of \(Int(tone)) Hz; the Mac App Store is possible when path 1 or 2 is viable",
        mac_app_store_possible: possible,
        paths: results)
    say(report.sandboxed ? "Sandbox : actif." : "⚠️ Sandbox : INACTIF — ce test ne répond pas à la question.")
    say(possible ? "Résultat : le Mac App Store est POSSIBLE (voie 1 ou 2 viable)." : "Résultat : aucune voie viable sous le sandbox.")
    let file = downloads().appendingPathComponent("kitokey-sandbox-result.json")
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
    do {
        try encoder.encode(report).write(to: file)
        say("Écrit dans Téléchargements : kitokey-sandbox-result.json")
        return file
    } catch {
        say("❌ Fichier non écrit : \(describe(error))")
        return nil
    }
}

// MARK: - The window

final class Window: NSObject, NSApplicationDelegate {
    var window: NSWindow!
    let text = NSTextView()
    let button = NSButton(title: "Lancer le test", target: nil, action: nil)

    func applicationDidFinishLaunching(_ notification: Notification) {
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 640, height: 360),
                          styleMask: [.titled, .closable], backing: .buffered, defer: false)
        window.title = "Kitokey Test — sandbox"
        let scroll = NSScrollView(frame: NSRect(x: 20, y: 64, width: 600, height: 276))
        scroll.hasVerticalScroller = true
        text.frame = scroll.bounds
        text.isEditable = false
        text.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        scroll.documentView = text
        button.frame = NSRect(x: 20, y: 16, width: 200, height: 32)
        button.bezelStyle = .rounded
        button.keyEquivalent = "\r"
        button.target = self
        button.action = #selector(start)
        window.contentView?.addSubview(scroll)
        window.contentView?.addSubview(button)
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        say("Montez le volume, puis cliquez « Lancer le test ». Le test dure environ 20 s.")
        if CommandLine.arguments.contains("--auto") { start() }
    }

    func say(_ line: String) {
        text.string += line + "\n"
        text.scrollToEndOfDocument(nil)
    }

    @objc func start() {
        button.isEnabled = false
        Task { @MainActor in
            _ = await run(say: { [weak self] in self?.say($0) })
            self.button.isEnabled = true
            if CommandLine.arguments.contains("--auto") { NSApp.terminate(nil) }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

let app = NSApplication.shared
let delegate = Window()
app.delegate = delegate
app.setActivationPolicy(.regular)
app.run()

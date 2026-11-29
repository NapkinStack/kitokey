// Kitokey Tone — the spike's « other app »: not sandboxed, it plays a 440 Hz sine for 20 s, then
// quits. Kitokey Test opens it and records it by three paths of 5 s each, one after the other.

import AVFoundation
import AppKit

let frequency = 440.0
let seconds = 20.0
let amplitude: Float = 0.25  // a sine at 0.25: RMS ≈ −15 dBFS

final class Tone: NSObject, NSApplicationDelegate {
    let engine = AVAudioEngine()

    func applicationDidFinishLaunching(_ notification: Notification) {
        let format = engine.outputNode.inputFormat(forBus: 0)
        let rate = format.sampleRate
        guard rate > 0, format.channelCount > 0 else {
            NSLog("kitokey-tone: %@", "no output device")
            return NSApp.terminate(nil)
        }
        var phase = 0.0
        let step = 2 * Double.pi * frequency / rate
        let source = AVAudioSourceNode { _, _, frames, list -> OSStatus in
            let buffers = UnsafeMutableAudioBufferListPointer(list)
            for frame in 0..<Int(frames) {
                let value = amplitude * Float(sin(phase))
                phase += step
                if phase > 2 * Double.pi { phase -= 2 * Double.pi }
                for buffer in buffers {
                    buffer.mData?.assumingMemoryBound(to: Float.self)[frame] = value
                }
            }
            return noErr
        }
        let played = AVAudioFormat(standardFormatWithSampleRate: rate, channels: format.channelCount)
        engine.attach(source)
        engine.connect(source, to: engine.mainMixerNode, format: played)
        do {
            try engine.start()
        } catch {
            NSLog("kitokey-tone: %@", "\(error)")
            NSApp.terminate(nil)
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { NSApp.terminate(nil) }
    }
}

let app = NSApplication.shared
let delegate = Tone()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()

// D193's second probe: what the runner says when AssetInventory is asked, past kitokey-speech's
// guard on SpeechTranscriber.isAvailable. Prints each answer and each error, as said.
import Foundation
import Speech

print("SpeechTranscriber.isAvailable: \(SpeechTranscriber.isAvailable)")
let supported = await SpeechTranscriber.supportedLocales.map { $0.identifier(.bcp47) }
print("SpeechTranscriber.supportedLocales (\(supported.count)): \(supported.sorted().prefix(20))")
let installed = await SpeechTranscriber.installedLocales.map { $0.identifier(.bcp47) }
print("SpeechTranscriber.installedLocales (\(installed.count)): \(installed.sorted())")
let dictation = await DictationTranscriber.supportedLocales.map { $0.identifier(.bcp47) }
print("DictationTranscriber.supportedLocales (\(dictation.count)): \(dictation.sorted().prefix(20))")
for identifier in ["fr-FR", "en-US"] {
    let locale = Locale(identifier: identifier)
    do {
        try await AssetInventory.reserve(locale: locale)
        print("\(identifier): reserved")
    } catch {
        print("\(identifier): reserve failed: \(error)")
    }
    let transcriber = SpeechTranscriber(locale: locale, transcriptionOptions: [], reportingOptions: [], attributeOptions: [])
    do {
        print("\(identifier): status before: \(await AssetInventory.status(forModules: [transcriber]))")
        if let request = try await AssetInventory.assetInstallationRequest(supporting: [transcriber]) {
            print("\(identifier): installation request given, downloading")
            try await request.downloadAndInstall()
            print("\(identifier): installed")
        } else {
            print("\(identifier): no installation request (nothing to install, said AssetInventory)")
        }
        print("\(identifier): status after: \(await AssetInventory.status(forModules: [transcriber]))")
    } catch {
        print("\(identifier): installation failed: \(error)")
    }
}

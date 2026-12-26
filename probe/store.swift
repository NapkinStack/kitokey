import Foundation
import StoreKit
#if STORE_TEST
import StoreKitTest
#endif

let trial = "com.napkinstack.kitokey.probe.trial14"
let unlock = "com.napkinstack.kitokey.probe.unlock"

func say(_ line: String) {
    FileHandle.standardOutput.write(Data(("PROBE " + line + "\n").utf8))
}

/// One question, answered, refused or not answered in time: never a hang of the whole.
func ask(_ name: String, _ seconds: Double = 20, _ body: @escaping () async throws -> String) async {
    let once = Once()
    await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in
        Task.detached {
            let answer: String
            do { answer = "ok: " + (try await body()) } catch { answer = "error: \(error) | \((error as NSError).domain) \((error as NSError).code)" }
            if once.first() { say("\(name) = \(answer)"); done.resume() }
        }
        Task.detached {
            try? await Task.sleep(nanoseconds: UInt64(seconds * 1e9))
            if once.first() { say("\(name) = NO ANSWER in \(seconds) s"); done.resume() }
        }
    }
}

final class Once: @unchecked Sendable {
    private let lock = NSLock()
    private var taken = false
    func first() -> Bool { lock.lock(); defer { lock.unlock() }; if taken { return false }; taken = true; return true }
}

func owned() async -> String {
    var found: [String] = []
    for await result in Transaction.currentEntitlements {
        switch result {
        case .verified(let t): found.append("\(t.productID) bought \(t.purchaseDate) env \(t.environment.rawValue) VERIFIED")
        case .unverified(let t, let why): found.append("\(t.productID) UNVERIFIED \(why)")
        }
    }
    return found.isEmpty ? "nothing owned" : found.joined(separator: "; ")
}

func bought(_ id: String) async throws -> String {
    guard let product = try await Product.products(for: [id]).first else { return "no such product" }
    switch try await product.purchase() {
    case .success(let result):
        if case .verified(let t) = result { await t.finish(); return "success, verified, \(t.productID)" }
        return "success, unverified"
    case .userCancelled: return "cancelled"
    case .pending: return "pending"
    @unknown default: return "unknown"
    }
}

func everything() async {
    say("bundle = \(Bundle.main.bundleIdentifier ?? "none"), container = \(NSHomeDirectory())")
    #if STORE_TEST
    var session: SKTestSession?
    do {
        guard let file = Bundle.main.url(forResource: "Probe", withExtension: "storekit") else { say("no Probe.storekit in the bundle"); return }
        let made = try SKTestSession(contentsOf: file)
        made.resetToDefaultState()
        made.disableDialogs = true
        made.clearTransactions()
        session = made
        say("session = ok")
    } catch {
        say("session = error: \(error)")
    }
    #endif
    await ask("products") {
        let all = try await Product.products(for: [trial, unlock])
        return "\(all.count): " + all.map { "\($0.displayName) \($0.displayPrice)" }.joined(separator: ", ")
    }
    await ask("owned at first") { await owned() }
    await ask("app transaction") {
        switch try await AppTransaction.shared {
        case .verified(let a): return "verified, env \(a.environment.rawValue)"
        case .unverified(_, let why): return "unverified \(why)"
        }
    }
    #if STORE_TEST
    guard let session else { return }
    await ask("the app buys the trial") { try await bought(trial) }
    await ask("owned after the trial") { await owned() }
    await ask("the trial refunded") {
        guard let t = session.allTransactions().first else { return "no transaction" }
        try session.refundTransaction(identifier: UInt(t.identifier))
        try await Task.sleep(nanoseconds: 1_000_000_000)
        return await owned()
    }
    session.clearTransactions()
    #if PURCHASE_DATE
    await ask("a trial bought 15 days ago") {
        let day = Date(timeIntervalSinceNow: -15 * 86400)
        _ = try await session.buyProduct(identifier: trial, options: [.purchaseDate(day)])
        return await owned()
    }
    #endif
    await ask("the test buys the unlock") {
        _ = try await session.buyProduct(identifier: unlock)
        return await owned()
    }
    session.clearTransactions()
    await ask("a purchase that fails") {
        try await session.setSimulatedError(.generic(.networkError(URLError(.notConnectedToInternet))), forAPI: .purchase)
        return try await bought(unlock)
    }
    #endif
    await ask("restore") { try await AppStore.sync(); return await owned() }
}

@_cdecl("store_probe")
public func storeProbe() {
    let ended = DispatchSemaphore(value: 0)
    Task.detached { await everything(); ended.signal() }
    // The main thread keeps serving, as an app's does.
    while ended.wait(timeout: .now()) != .success { RunLoop.main.run(mode: .default, before: Date(timeIntervalSinceNow: 0.05)) }
    say("ended")
}

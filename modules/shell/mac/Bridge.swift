// Store.swift, as src/purchases.rs calls it: C functions that wait for the answer, never on the main thread, where
// Apple shows its dialogs. A code each: 0 nothing owned, 1 the trial (`since`, seconds since 1970), 2 the unlock,
// 3 cancelled, 4 waiting for an approval, -1 no answer in time, -2 no such product, -3 not read.
import Foundation
import StoreKit

private final class Said<Answer>: @unchecked Sendable {
    var answer: Result<Answer, Error>?
}

private func waited<Answer: Sendable>(_ asked: @escaping @Sendable () async throws -> Answer) -> Result<Answer, Error> {
    let said = Said<Answer>()
    let done = DispatchSemaphore(value: 0)
    Task.detached {
        do { said.answer = .success(try await asked()) } catch { said.answer = .failure(error) }
        done.signal()
    }
    done.wait()
    return said.answer!
}

private func code(_ error: Error) -> Int32 {
    switch error as? StoreFailure {
    case .noAnswer: return -1
    case .noProduct: return -2
    default: return -3
    }
}

private func code(_ owned: Owned, _ since: UnsafeMutablePointer<Int64>) -> Int32 {
    switch owned {
    case .nothing: return 0
    case .trial(let date):
        since.pointee = Int64(date.timeIntervalSince1970)
        return 1
    case .unlock: return 2
    }
}

private func code(_ answer: Result<Bought, Error>, _ since: UnsafeMutablePointer<Int64>) -> Int32 {
    switch answer {
    case .success(.bought(let owned)): return code(owned, since)
    case .success(.cancelled): return 3
    case .success(.pending): return 4
    case .failure(let error): return code(error)
    }
}

private func code(_ read: Result<Owned, Error>, _ since: UnsafeMutablePointer<Int64>) -> Int32 {
    switch read {
    case .success(let owned): return code(owned, since)
    case .failure(let error): return code(error)
    }
}

@_cdecl("kitokey_store_owned")
public func kitokeyStoreOwned(_ since: UnsafeMutablePointer<Int64>) -> Int32 {
    code(waited { try await Store.owned() }, since)
}

@_cdecl("kitokey_store_restore")
public func kitokeyStoreRestore(_ since: UnsafeMutablePointer<Int64>) -> Int32 {
    code(waited { try await Store.restore() }, since)
}

@_cdecl("kitokey_store_buy")
public func kitokeyStoreBuy(_ trial: Bool, _ since: UnsafeMutablePointer<Int64>) -> Int32 {
    code(waited { try await Store.buy(trial ? Store.trial : Store.unlock) }, since)
}

/// The unlock's price in UTF-8, its length answered.
@_cdecl("kitokey_store_price")
public func kitokeyStorePrice(_ into: UnsafeMutablePointer<CChar>, _ room: Int32) -> Int32 {
    switch waited({ try await Store.price(of: Store.unlock) }) {
    case .success(let price):
        let bytes = Array(price.utf8)
        guard bytes.count <= Int(room) else { return -3 }
        for (at, byte) in bytes.enumerated() { into[at] = CChar(bitPattern: byte) }
        return Int32(bytes.count)
    case .failure(let error): return code(error)
    }
}

/// Heard from the start and for as long as Kitokey runs, as Apple asks: a purchase approved, refunded or made elsewhere.
@_cdecl("kitokey_store_changed")
public func kitokeyStoreChanged(_ told: @escaping @convention(c) () -> Void) {
    Task.detached {
        for await update in Transaction.updates {
            guard case .verified(let one) = update else { continue }
            await one.finish()
            told()
        }
    }
}

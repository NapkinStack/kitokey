// What Kitokey asks of the Mac App Store, by StoreKit 2 (D139, PDR-0010, ADR-0022): what this Apple Account owns, the
// two products as Apple says them, a purchase, a restore. It judges nothing: the fourteen days are src/licence.rs's.
import Foundation
import StoreKit

/// What the account owns of Kitokey.
enum Owned: Equatable, Sendable {
    case unlock
    /// The trial, since the date Apple gives its first purchase.
    case trial(Date)
    case nothing
}

enum Bought: Equatable, Sendable {
    /// What it gives, as its own transaction says it: read again at once, the account still owns nothing (0.6 s on
    /// GitHub's Mac, 2026-12-26).
    case bought(Owned)
    case cancelled
    /// Waits for someone's approval (Ask to Buy): Apple says it later.
    case pending
}

enum StoreFailure: Error, Equatable {
    /// Nothing within the time given.
    case noAnswer
    /// Not told apart from a store that cannot be read: never « nothing owned ».
    case unread
    /// The store lists no such product.
    case noProduct
}

/// A purchase's two dates, as Apple gives them.
protocol Dated {
    var purchaseDate: Date { get }
    var originalPurchaseDate: Date { get }
}

extension Transaction: Dated {}

enum Store {
    static let trial = "com.napkinstack.kitokey.trial14"
    static let unlock = "com.napkinstack.kitokey.unlock"

    /// A recording waits on a reading: src/licence.rs's five seconds.
    static let reading: TimeInterval = 5
    /// A restore signs in with Apple: a person types. Outside the store, it never answers.
    static let restoring: TimeInterval = 120

    /// What is owned, a refund counted as nothing. An application not from the store is answered « nothing », without an
    /// error: its own transaction, read first, tells the two apart (seen on GitHub's Mac, 2026-12-26).
    /// Limit: Apple says that every transaction is there at the first launch on a new Mac, but not what is read before they
    /// have come, nor without a network. A buyer read as owning nothing there has « Restore ».
    static func owned(within seconds: TimeInterval = reading) async throws -> Owned {
        try await answered(within: seconds) {
            guard case .verified = try await AppTransaction.shared else { throw StoreFailure.unread }
            var found = Owned.nothing
            var unread = false
            for await entitled in Transaction.currentEntitlements {
                switch entitled {
                case .verified(let one):
                    let gives = given(by: one)
                    if gives == .unlock { return gives }
                    if gives != .nothing { found = gives }
                case .unverified: unread = true
                }
            }
            return try told(found, doubted: unread)
        }
    }

    /// `found`, unless an entitlement that could not be verified stood beside it: it may be the unlock, and a trial that
    /// is over would then refuse a recording on a doubt (PDR-0010).
    static func told(_ found: Owned, doubted: Bool) throws -> Owned {
        if doubted && found != .unlock { throw StoreFailure.unread }
        return found
    }

    /// A product's price, as Apple writes it for this account's country.
    static func price(of id: String, within seconds: TimeInterval = reading) async throws -> String {
        try await answered(within: seconds) { try await product(id).displayPrice }
    }

    /// Asks Apple for the purchase, its dialog shown: no limit once shown, a person reads it, and the window
    /// goes on meanwhile.
    static func buy(_ id: String, within seconds: TimeInterval = reading) async throws -> Bought {
        let offered = try await answered(within: seconds) { try await product(id) }
        switch try await offered.purchase() {
        case .success(.verified(let one)):
            await one.finish()
            return .bought(given(by: one))
        case .success(.unverified): throw StoreFailure.unread
        case .userCancelled: return .cancelled
        case .pending: return .pending
        @unknown default: throw StoreFailure.unread
        }
    }

    /// Asked by « Restore » alone: Apple may ask for the account's password.
    static func restore(within seconds: TimeInterval = restoring) async throws -> Bought {
        do { try await answered(within: seconds) { try await AppStore.sync() } } catch StoreKitError.userCancelled {
            return .cancelled
        }
        return .bought(try await owned())
    }

    /// The trial's first day: by Apple's page, `purchaseDate` may be a restoration's, and the fourteen days never start anew
    /// (PDR-0010).
    static func first(of one: some Dated) -> Date { one.originalPurchaseDate }

    private static func given(by one: Transaction) -> Owned {
        switch one.productID {
        case unlock: return .unlock
        case trial: return .trial(first(of: one))
        default: return .nothing
        }
    }

    private static func product(_ id: String) async throws -> Product {
        guard let one = try await Product.products(for: [id]).first else { throw StoreFailure.noProduct }
        return one
    }

    /// `body`'s answer, or `noAnswer` once the time is up. Never a task group: it waits for a call that never ends.
    static func answered<Answer: Sendable>(
        within seconds: TimeInterval, _ body: @escaping @Sendable () async throws -> Answer
    ) async throws -> Answer {
        let first = First()
        return try await withCheckedThrowingContinuation { waiting in
            let asked = Task.detached {
                let answer: Result<Answer, Error>
                do { answer = .success(try await body()) } catch { answer = .failure(error) }
                if first.taken() { waiting.resume(with: answer) }
            }
            Task.detached {
                try? await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
                if first.taken() {
                    asked.cancel()
                    waiting.resume(throwing: StoreFailure.noAnswer)
                }
            }
        }
    }
}

/// True for the first who asks.
private final class First: @unchecked Sendable {
    private let lock = NSLock()
    private var gone = false

    func taken() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        defer { gone = true }
        return !gone
    }
}

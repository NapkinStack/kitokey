// mac/Store.swift against StoreKit's test configuration (D139, criterion 1): run by scripts/mac-store.sh.
import StoreKit
import StoreKitTest
import XCTest

@testable import Host

final class StoreTests: XCTestCase {
    private var session: SKTestSession!

    override func setUp() async throws {
        let file = try XCTUnwrap(Bundle(for: StoreTests.self).url(forResource: "Kitokey", withExtension: "storekit"))
        session = try SKTestSession(contentsOf: file)
        session.resetToDefaultState()
        session.disableDialogs = true
        session.clearTransactions()
    }

    override func tearDown() { session.clearTransactions() }

    func testTheTrialIsListedAtNothingAndTheUnlockAtItsPrice() async throws {
        let trial = try await Product.products(for: [Store.trial])
        XCTAssertEqual(trial.map(\.price), [0])
        let price = try await Store.price(of: Store.unlock)
        XCTAssertTrue(price.contains("69"), price)
    }

    func testNothingIsOwnedAtFirst() async throws {
        let owned = try await Store.owned()
        XCTAssertEqual(owned, .nothing)
    }

    /// What the account owns, once `wanted` or five seconds later: a change is read a moment after it is made.
    private func owned(once wanted: (Owned) -> Bool) async throws -> Owned {
        for _ in 0..<50 {
            let read = try await Store.owned()
            if wanted(read) { return read }
            try await Task.sleep(nanoseconds: 100_000_000)
        }
        return try await Store.owned()
    }

    func testTheTrialIsBoughtAndReadWithItsDate() async throws {
        let before = Date()
        let bought = try await Store.buy(Store.trial)
        guard case .bought(.trial(let since)) = bought else { return XCTFail("\(bought)") }
        XCTAssertEqual(since.timeIntervalSince(before), 0, accuracy: 60)
        let read = try await owned { $0 != .nothing }
        XCTAssertEqual(read, .trial(since))
    }

    /// PDR-0010: a trial had back never starts its fourteen days anew. StoreKit's test session refuses a purchase dated in
    /// the past (« unknown », GitHub's Mac, 2026-12-27): the two dates are given here.
    func testATrialRestoredLaterCountsFromItsFirstPurchase() {
        struct Restored: Dated {
            let purchaseDate = Date(timeIntervalSince1970: 864_000)
            let originalPurchaseDate = Date(timeIntervalSince1970: 0)
        }
        XCTAssertEqual(Store.first(of: Restored()), Date(timeIntervalSince1970: 0))
    }

    func testTheUnlockIsBoughtOverTheTrialRestoredThenRefunded() async throws {
        _ = try await Store.buy(Store.trial)
        let bought = try await Store.buy(Store.unlock)
        XCTAssertEqual(bought, .bought(.unlock))
        let read = try await owned { $0 == .unlock }
        XCTAssertEqual(read, .unlock)
        let restored = try await Store.restore()
        XCTAssertEqual(restored, .bought(.unlock))
        let unlock = try XCTUnwrap(session.allTransactions().first { $0.productIdentifier == Store.unlock })
        try session.refundTransaction(identifier: UInt(unlock.identifier))
        let left = try await owned { $0 != .unlock }
        guard case .trial = left else { return XCTFail("refunded, the account owns \(left)") }
    }

    func testAnEntitlementNotVerifiedIsADoubtUnlessTheUnlockIsOwned() throws {
        let trial = Owned.trial(Date(timeIntervalSince1970: 0))
        for found in [Owned.nothing, trial] {
            XCTAssertThrowsError(try Store.told(found, doubted: true)) { XCTAssertEqual($0 as? StoreFailure, .unread) }
            XCTAssertEqual(try Store.told(found, doubted: false), found)
        }
        XCTAssertEqual(try Store.told(.unlock, doubted: true), .unlock)
    }

    func testAPurchaseThatWaitsForAnApprovalGivesNothingUntilItIsGiven() async throws {
        session.askToBuyEnabled = true
        let bought = try await Store.buy(Store.unlock)
        XCTAssertEqual(bought, .pending)
        let before = try await Store.owned()
        XCTAssertEqual(before, .nothing)
        let asked = try XCTUnwrap(session.allTransactions().first { $0.productIdentifier == Store.unlock })
        try session.approveAskToBuyTransaction(identifier: .init(asked.identifier))
        let after = try await owned { $0 == .unlock }
        XCTAssertEqual(after, .unlock)
    }

    func testAPurchaseThePersonClosedIsCancelled() async throws {
        try await session.setSimulatedError(.generic(.userCancelled), forAPI: .purchase)
        let bought = try await Store.buy(Store.unlock)
        XCTAssertEqual(bought, .cancelled)
        let owned = try await Store.owned()
        XCTAssertEqual(owned, .nothing)
    }

    func testARestoreThePersonClosedIsCancelled() async throws {
        try await session.setSimulatedError(.generic(.userCancelled), forAPI: .appStoreSync)
        let restored = try await Store.restore()
        XCTAssertEqual(restored, .cancelled)
    }

    func testAPurchaseNotVerifiedIsUnreadAndNeverGiven() async throws {
        try await session.setSimulatedError(.verification(.invalidSignature), forAPI: .verification)
        do {
            let bought = try await Store.buy(Store.unlock)
            XCTFail("\(bought)")
        } catch { XCTAssertEqual(error as? StoreFailure, .unread, "\(error)") }
    }

    func testACallThatNeverEndsIsNoAnswer() async throws {
        do {
            try await Store.answered(within: 0.2) { await withUnsafeContinuation { (_: UnsafeContinuation<Void, Never>) in } }
            XCTFail("answered")
        } catch { XCTAssertEqual(error as? StoreFailure, .noAnswer) }
    }

    func testAProductTheStoreDoesNotListIsSaid() async throws {
        do {
            _ = try await Store.buy("com.napkinstack.kitokey.none")
            XCTFail("bought")
        } catch { XCTAssertEqual(error as? StoreFailure, .noProduct) }
    }
}

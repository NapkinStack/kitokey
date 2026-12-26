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

    func testTheTrialIsBoughtAndReadWithItsDate() async throws {
        let before = Date()
        let bought = try await Store.buy(Store.trial)
        XCTAssertEqual(bought, .bought)
        guard case .trial(let since) = try await Store.owned() else { return XCTFail("the trial is not owned") }
        XCTAssertEqual(since.timeIntervalSince(before), 0, accuracy: 60)
    }

    func testATrialBoughtFifteenDaysAgoKeepsItsDate() async throws {
        let day = Date(timeIntervalSinceNow: -15 * 86_400)
        _ = try await session.buyProduct(identifier: Store.trial, options: [.purchaseDate(day)])
        guard case .trial(let since) = try await Store.owned() else { return XCTFail("the trial is not owned") }
        XCTAssertEqual(since.timeIntervalSince(day), 0, accuracy: 60)
    }

    func testTheUnlockIsBoughtOverTheTrialRestoredThenRefunded() async throws {
        _ = try await Store.buy(Store.trial)
        let bought = try await Store.buy(Store.unlock)
        XCTAssertEqual(bought, .bought)
        let owned = try await Store.owned()
        XCTAssertEqual(owned, .unlock)
        let restored = try await Store.restore()
        XCTAssertEqual(restored, .unlock)
        let unlock = try XCTUnwrap(session.allTransactions().first { $0.productIdentifier == Store.unlock })
        try session.refundTransaction(identifier: UInt(unlock.identifier))
        // Said by the store a moment later.
        for _ in 0..<50 {
            if case .trial = try await Store.owned() { return }
            try await Task.sleep(nanoseconds: 100_000_000)
        }
        XCTFail("refunded, the unlock is still owned")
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

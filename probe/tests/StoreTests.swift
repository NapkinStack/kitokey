import StoreKit
import StoreKitTest
import XCTest

final class StoreTests: XCTestCase {
    func testTheTrialIsBoughtAndRead() async throws {
        #if SWIFT_PACKAGE
        let bundle = Bundle.module
        #else
        let bundle = Bundle(for: StoreTests.self)
        #endif
        let session = try SKTestSession(contentsOf: XCTUnwrap(bundle.url(forResource: "Probe", withExtension: "storekit")))
        session.resetToDefaultState()
        session.disableDialogs = true
        session.clearTransactions()
        let id = "com.napkinstack.kitokey.probe.trial14"
        let products = try await Product.products(for: [id])
        print("PROBE hosted products =", products.map(\.displayPrice))
        _ = try await session.buyProduct(identifier: id)
        var owned: [String] = []
        for await case .verified(let t) in Transaction.currentEntitlements { owned.append(t.productID) }
        print("PROBE hosted owned =", owned)
        XCTAssertEqual(products.count, 1)
        XCTAssertEqual(owned, [id])
    }
}

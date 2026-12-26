// swift-tools-version:5.9
import PackageDescription
let package = Package(
    name: "Hostless", platforms: [.macOS(.v14)],
    targets: [.testTarget(name: "StoreTests", path: "tests", resources: [.copy("Probe.storekit")])])

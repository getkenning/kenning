// swift-tools-version:5.9
// For building and testing here, against build/KenningEngineFFI.xcframework
// (run build-xcframework.sh first). Apps use the package in
// getkenning/kenning-swift, which a release writes with the published
// XCFramework's URL and checksum.

import PackageDescription

let package = Package(
    name: "KenningEngine",
    platforms: [.iOS(.v13), .macOS(.v11)],
    products: [
        .library(name: "KenningEngine", targets: ["KenningEngine"]),
    ],
    targets: [
        .binaryTarget(name: "KenningEngineFFI", path: "build/KenningEngineFFI.xcframework"),
        .target(name: "KenningEngine", dependencies: ["KenningEngineFFI"]),
        .testTarget(name: "KenningEngineTests", dependencies: ["KenningEngine"]),
    ]
)

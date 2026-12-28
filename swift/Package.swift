// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathVerify",
    products: [
        .library(name: "RiceMathVerify", targets: ["RiceMathVerify"]),
        .executable(name: "RiceMathVerifyExample", targets: ["RiceMathVerifyExample"]),
    ],
    dependencies: [],
    targets: [
        .systemLibrary(name: "CRiceMathVerify", path: "Sources/CRiceMathVerify"),
        .target(
            name: "RiceMathVerify",
            dependencies: ["CRiceMathVerify"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .executableTarget(
            name: "RiceMathVerifyExample",
            dependencies: ["RiceMathVerify"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .testTarget(
            name: "RiceMathVerifyTests",
            dependencies: ["RiceMathVerify"],
            path: "tests/RiceMathVerifyTests",
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
    ]
)

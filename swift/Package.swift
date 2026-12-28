// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSections",
    products: [
        .library(name: "RiceMathSections", targets: ["RiceMathSections"]),
        .executable(name: "RiceMathSectionsExample", targets: ["RiceMathSectionsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSections", path: "Sources/CRiceMathSections"),
        .target(name: "RiceMathSections", dependencies: ["CRiceMathSections"]),
        .executableTarget(
            name: "RiceMathSectionsExample", dependencies: ["RiceMathSections"]),
        .testTarget(
            name: "RiceMathSectionsTests", dependencies: ["RiceMathSections"],
            path: "tests/RiceMathSectionsTests"),
    ],
    swiftLanguageModes: [.v6]
)

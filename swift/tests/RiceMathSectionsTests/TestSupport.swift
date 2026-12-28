import Foundation
import XCTest

@testable import RiceMathSections

/// The root of the repository, found from the path of this file.
func repoRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url = url.deletingLastPathComponent() }
    return url
}

/// Read the lines of a text file under the repository root. A missing file is an error.
func readLines(_ relative: String) throws -> [String] {
    let text = try String(contentsOf: repoRoot().appendingPathComponent(relative), encoding: .utf8)
    return text.components(separatedBy: "\n")
}

/// Read the whole text of a file under the repository root.
func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot().appendingPathComponent(relative), encoding: .utf8)
}

/// The Double with the bits that a hex text gives.
func fromBits(_ hex: String) -> Double {
    Double(bitPattern: UInt64(hex, radix: 16) ?? 0)
}

/// Compare two numbers by bits. All NaN values are equal.
func sameBits(_ a: Double, _ b: Double) -> Bool {
    (a.isNaN && b.isNaN) || a.bitPattern == b.bitPattern
}

/// Make a UInt32 from a replay number.
func u32(_ x: Double) -> UInt32 {
    x.isFinite && x >= 0 && x < 4_294_967_296 ? UInt32(x) : UInt32.max
}

/// Make composite parts from groups of 11 numbers: shape, 6 parameters, dx, dy, angle, weight.
func partsOf(_ a: [Double]) -> [Part] {
    stride(from: 0, to: a.count - a.count % 11, by: 11).map { j in
        Part(
            shape: u32(a[j]), params: Array(a[(j + 1)..<(j + 7)]),
            dx: a[j + 7], dy: a[j + 8], angle: a[j + 9], weight: a[j + 10])
    }
}

/// Make float composite parts from groups of 11 numbers.
func partsF32Of(_ a: [Double]) -> [PartF32] {
    stride(from: 0, to: a.count - a.count % 11, by: 11).map { j in
        PartF32(
            shape: u32(a[j]), params: a[(j + 1)..<(j + 7)].map { Float($0) },
            dx: Float(a[j + 7]), dy: Float(a[j + 8]), angle: Float(a[j + 9]),
            weight: Float(a[j + 10]))
    }
}

/// Make a Float from a Double.
func fl(_ x: Double) -> Float { Float(x) }

/// The names of the C functions in the headers, without the prefix.
func headerFunctions() throws -> [String] {
    var names: [String] = []
    let pattern = try NSRegularExpression(
        pattern: #"(?:int32_t|const char \*)\s*rm_sections_(\w+)\("#)
    for header in ["ricemath_sections.h", "ricemath_sections_uncertain.h"] {
        let text = try readText("capi/include/" + header)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}

/// The base name of a calculation: no float, measured or propagate ending.
func baseName(_ name: String) -> String {
    var text = name
    for ending in ["_propagate", "_u"] where text.hasSuffix(ending) {
        text = String(text.dropLast(ending.count))
    }
    return text.replacingOccurrences(of: "_f32", with: "")
}

/// Turn snake_case into lowerCamelCase.
func camel(_ text: String) -> String {
    let parts = text.split(separator: "_").map(String.init)
    return parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
}

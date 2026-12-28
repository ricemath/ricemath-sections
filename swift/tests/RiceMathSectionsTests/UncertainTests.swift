import XCTest

@testable import RiceMathSections

final class UncertainTests: XCTestCase {
    // Given exact inputs, when called, then the value has the bits of the plain call and the std dev is 0.
    func testExactInputsKeepPlainBits() throws {
        let plain = try Sections.torsionCircle(diameter: 10.0)
        let u = try Sections.torsionCircle(diameter: Measured(10.0))
        XCTAssertTrue(sameBits(u.value, plain))
        XCTAssertEqual(u.stdDev, 0.0)
        XCTAssertEqual(u.note, 0)
        let moments = try Sections.rotate(ixx: 5.0, iyy: 2.0, ixy: 0.5, angle: 0.3)
        let um = try Sections.rotate(ixx: Measured(5.0), iyy: Measured(2.0), ixy: Measured(0.5), angle: Measured(0.3))
        XCTAssertTrue(sameBits(um.ixx.value, moments.ixx) && sameBits(um.iyy.value, moments.iyy) && sameBits(um.ixy.value, moments.ixy))
        let f = try Sections.torsionCircle(diameter: MeasuredF32(10.0))
        XCTAssertTrue(f.value.isFinite)
    }

    private func call(_ name: String, _ v: [Double]) throws -> Propagation {
        let s = [Double](repeating: 1.0, count: v.count)
        switch name {
        case "torsion_circle": return try Sections.torsionCirclePropagate(value: v, stdDev: s)
        case "torsion_hollow_circle": return try Sections.torsionHollowCirclePropagate(value: v, stdDev: s)
        case "torsion_ellipse": return try Sections.torsionEllipsePropagate(value: v, stdDev: s)
        case "torsion_equilateral_triangle": return try Sections.torsionEquilateralTrianglePropagate(value: v, stdDev: s)
        case "torsion_rectangle": return try Sections.torsionRectanglePropagate(value: v, stdDev: s)
        case "shift": return try Sections.shiftPropagate(value: v, stdDev: s)
        case "rotate": return try Sections.rotatePropagate(value: v, stdDev: s)
        default:
            XCTFail("unknown function \(name)")
            return Propagation(value: [], stdDev: [], note: [], gradient: [])
        }
    }

    // Given the reference table, when replayed, then each gradient and std dev agrees within 1e-9.
    func testReferenceTable() throws {
        var count = 0
        for line in try readLines("tests/data/uncertain_reference.tsv") where !line.isEmpty && !line.hasPrefix("#") {
            let f = line.components(separatedBy: "\t")
            let v = f[2].components(separatedBy: ",").compactMap { Double($0) }
            let expected = f[3].components(separatedBy: ",").compactMap { Double($0) }
            let r = try call(f[0], v)
            let row = ["ixx": 0, "iyy": 1, "ixy": 2][f[1]] ?? 0
            let g = Array(r.gradient[(row * v.count)..<((row + 1) * v.count)])
            XCTAssertEqual(g.count, expected.count, line)
            var sum = 0.0
            for i in 0..<min(g.count, expected.count) {
                XCTAssertTrue(abs(g[i] - expected[i]) <= 1e-9 * max(abs(expected[i]), 1e-300), "\(f[0]) \(f[1]) gradient \(i): \(g[i])")
                sum += expected[i] * expected[i]
            }
            XCTAssertTrue(abs(r.stdDev[row] - sum.squareRoot()) <= 1e-9 * sum.squareRoot() + 1e-300, "\(f[0]) std dev")
            count += 1
        }
        XCTAssertGreaterThan(count, 20, "table rows")
    }

    // Given a bad std dev, a nominal value out of range or a bad array length, when called, then it throws.
    func testErrors() {
        for bad in [-1.0, Double.infinity, Double.nan] {
            XCTAssertThrowsError(try Sections.torsionCircle(diameter: Measured(1.0, stdDev: bad))) { error in
                XCTAssertEqual((error as? SectionsError)?.kind, .badStdDev, "std dev \(bad)")
            }
        }
        XCTAssertThrowsError(try Sections.torsionCircle(diameter: Measured(-1.0, stdDev: 0.1))) { error in
            let e = error as? SectionsError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "diameter")
        }
        XCTAssertThrowsError(try Sections.torsionCirclePropagate(value: [1.0, 2.0], stdDev: [0.1, 0.1])) { error in
            XCTAssertEqual((error as? SectionsError)?.field, "torsion_circle")
        }
        XCTAssertThrowsError(try Sections.torsionRectanglePropagate(value: [6.0, 4.0], stdDev: [0.1, 0.1], corr: [1.0])) { error in
            XCTAssertEqual((error as? SectionsError)?.kind, .badCorrelation)
        }
    }

    // Given an input near its limit, when called, then the note names the input; far from it the note is 0.
    func testNotesAndCorrelation() throws {
        let near = try Sections.torsionCircle(diameter: Measured(1.0, stdDev: 0.6))
        XCTAssertEqual(near.note & 255, 1)
        XCTAssertEqual(near.note >> 8, 1, "the note names input 1")
        XCTAssertNotNil(near.warning)
        XCTAssertTrue(near.stdDev.isFinite)
        let far = try Sections.torsionCircle(diameter: Measured(10.0, stdDev: 0.1))
        XCTAssertEqual(far.note, 0)
        XCTAssertNil(far.warning)
        let linked = try Sections.torsionRectanglePropagate(value: [6.0, 4.0], stdDev: [0.1, 0.1], corr: [1.0, 0.5, 0.5, 1.0])
        let free = try Sections.torsionRectanglePropagate(value: [6.0, 4.0], stdDev: [0.1, 0.1])
        let g = free.gradient
        let expected = (0.01 * (g[0] * g[0] + g[1] * g[1] + 2 * 0.5 * g[0] * g[1])).squareRoot()
        XCTAssertTrue(abs(linked.stdDev[0] - expected) <= 1e-12 * expected)
    }
}

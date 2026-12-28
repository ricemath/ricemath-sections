import XCTest

@testable import RiceMathSections

final class ReplayTests: XCTestCase {
    static let data = "target/swift/data"

    // Given the native fixture results, when replayed, then every bit and every error agrees.
    func testFixtureResults() throws {
        var rows = 0
        var ended = false
        var seen = Set<String>()
        for line in try readLines("\(Self.data)/fixture-results.tsv") where !line.isEmpty {
            XCTAssertFalse(ended, "data after END")
            if line.hasPrefix("END ") {
                XCTAssertEqual(rows, Int(line.dropFirst(4)), "END count")
                ended = true
                continue
            }
            let row = line.components(separatedBy: "\t")
            guard row.count == 8, row[0] == "R", row[1] == "f32" || row[1] == "f64" else {
                XCTFail("invalid record: \(line)")
                continue
            }
            let f32 = row[1] == "f32"
            seen.insert(row[2])
            let args = row[4] == "-" ? [] : row[4].components(separatedBy: ",").map(fromBits)
            let status = Int32(row[5]) ?? -1
            do {
                guard let values = try replayCall(row[2], f32: f32, args) else {
                    XCTFail("no Swift call for \(row[2])")
                    continue
                }
                XCTAssertEqual(status, 0, "expected an error: \(line)")
                let bits = row[6].components(separatedBy: ",").map(fromBits)
                XCTAssertEqual(values.count, bits.count, "result width: \(line)")
                for (i, pair) in zip(values, bits).enumerated() where !sameBits(pair.0, pair.1) {
                    XCTFail("\(row[1]) \(row[2]) \(row[3]) field \(i): \(pair.0) != \(pair.1)")
                }
            } catch let error as SectionsError {
                XCTAssertTrue(status != 0 && error.kind.rawValue == status, "wrong error \(line) \(error)")
                if status == 1 || status == 4 { XCTAssertEqual(error.field, row[7], "wrong field \(line)") }
                XCTAssertEqual(row[6], "-", "error on success row \(line)")
            }
            rows += 1
        }
        XCTAssertTrue(ended && rows > 0, "no END line or no rows")
        let known = Set(replayNames)
        XCTAssertTrue(seen.isSubset(of: known), "no call for \(seen.subtracting(known))")
        // The other tests replay these calls: ExtraTests (C results, fillets, tapers, mesh, moments),
        // UncertainTests (reference table, notes) and ErrorTests (decoders, version).
        let other: Set<String> = [
            "angle_filleted", "channel_filleted", "channel_tapered", "error_kind", "error_kind_name",
            "fem_shear_areas_cowper", "fem_shear_areas_pilkey", "fem_shear_centre",
            "fem_torsion_constant", "fem_warping_constant", "hollow_rectangle_rounded",
            "i_shape_symmetric_filleted", "i_shape_symmetric_tapered", "note_text", "principal",
            "rotate", "shift", "status_name", "tee_filleted", "version",
        ]
        let bases = Set(try headerFunctions().map(baseName))
        let without = bases.subtracting(seen).subtracting(other).sorted()
        // A function with no replay data is named here, with the reason. It is not a failure.
        print("replay: \(rows) rows. No replay data (no fixture row, no reference row): \(without.joined(separator: ", "))")
    }
}

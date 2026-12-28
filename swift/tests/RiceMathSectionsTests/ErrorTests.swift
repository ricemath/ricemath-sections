import XCTest

@testable import RiceMathSections

final class ErrorTests: XCTestCase {
    // Given a rejected width, when called, then kind, field, reason and position are readable.
    func testInvalidWidth() {
        XCTAssertThrowsError(try Sections.rectangle(width: -1.0, height: 2.0)) { error in
            guard let e = error as? SectionsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "width")
            XCTAssertEqual(e.reason, "must be finite and greater than 0")
            XCTAssertEqual(e.position, 0)
            XCTAssertTrue(e.description.contains("invalidInput"))
            XCTAssertNotEqual(e.code, 0)
            XCTAssertEqual(e.set, 0)
        }
    }

    // Given an empty polygon, when called, then the count detail is set.
    func testEmptyPolygon() {
        XCTAssertThrowsError(try Sections.polygon(xy: [Double]())) { error in
            guard let e = error as? SectionsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .tooFewVertices)
            XCTAssertTrue(e.set & 2 != 0)
            XCTAssertEqual(e.found, 0)
        }
        XCTAssertThrowsError(try Sections.polygon(xy: [Float(0), 0, 1, 1])) { error in
            guard let e = error as? SectionsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .tooFewVertices)
            XCTAssertEqual(e.found, 2)
        }
    }

    // Given an odd array length, when called, then an error names the array.
    func testOddArray() {
        XCTAssertThrowsError(try Sections.polygon(xy: [Float(0), 1, 2])) { error in
            guard let e = error as? SectionsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "xy")
        }
    }

    // Given an error, when the next call runs, then the process goes on.
    func testRecoveryAndDecoders() throws {
        XCTAssertThrowsError(try Sections.circle(diameter: 0.0))
        XCTAssertEqual(try Sections.rectangle(width: 2.0, height: 3.0).area, 6.0)
        XCTAssertEqual(Sections.errorKind(257), .invalidInput)
        XCTAssertEqual(Sections.errorKindName(257), "invalid_input")
        XCTAssertEqual(Sections.statusName(0), "ok")
        XCTAssertFalse(Sections.version().isEmpty)
    }
}

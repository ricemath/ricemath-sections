import XCTest

final class CoverageTests: XCTestCase {
    /// The functions that the package leaves out: name, reason.
    private func notInPackage() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readLines("swift/not-in-this-package.tsv") where !line.isEmpty {
            let parts = line.components(separatedBy: "\t")
            XCTAssertEqual(parts.count, 2, "a line needs a function, a tab and a reason: \(line)")
            if parts.count == 2 { out[parts[0]] = parts[1] }
        }
        return out
    }

    // Given the C headers, when the wrapper sources are read, then each function has a call or a reason.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "the headers gave no function")
        let left = try notInPackage()
        var sources = ""
        let dir = repoRoot().appendingPathComponent("swift/Sources/RiceMathSections")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
        XCTAssertFalse(files.isEmpty, "no wrapper source")
        for file in files where file.hasSuffix(".swift") {
            sources += try String(contentsOf: dir.appendingPathComponent(file), encoding: .utf8)
        }
        var missing: [String] = []
        for name in names where !sources.contains("rm_sections_\(name)(") && left["rm_sections_\(name)"] == nil {
            missing.append("rm_sections_\(name)")
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for (name, reason) in left {
            XCTAssertFalse(reason.isEmpty, "empty reason for \(name)")
            XCTAssertTrue(names.contains(String(name.dropFirst("rm_sections_".count))), "\(name) is not in the headers")
        }
    }

    // Given the page, when it is read, then each Swift function has a line in the table.
    func testEveryFunctionIsOnThePage() throws {
        let page = try readText("swift/README.md")
        let left = try notInPackage()
        var missing: [String] = []
        for name in try headerFunctions() where left["rm_sections_\(name)"] == nil {
            let swift = camel(baseName(name)) + (name.hasSuffix("_propagate") ? "Propagate" : "")
            let utility = ["error_kind", "error_kind_name", "status_name", "version", "note_text"]
            if utility.contains(name) || !page.contains("| `\(camel(baseName(name)))` |") {
                if !page.contains("| `\(swift)` |") && !page.contains("| `\(camel(name))` |") {
                    missing.append(swift)
                }
            }
        }
        XCTAssertTrue(missing.isEmpty, "not on the page: \(missing.joined(separator: ", "))")
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
    }
}

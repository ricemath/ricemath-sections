import XCTest

@testable import RiceMathSections

final class ExtraTests: XCTestCase {
    private let triangles = [0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4, 3, 4, 7, 3, 7, 6, 4, 5, 8, 4, 8, 7]
    private let nodes: [Double] = [0, 0, 1, 0, 2, 0, 0, 0.5, 1, 0.5, 2, 0.5, 0, 1, 1, 1, 2, 1]

    private func compare(_ values: [Double], _ line: String) {
        let fields = line.components(separatedBy: " ")
        XCTAssertEqual(values.count, fields.count - 1, line)
        for i in 0..<min(values.count, fields.count - 1) {
            let expected = Double(fields[i + 1]) ?? Double.nan
            XCTAssertTrue(sameBits(values[i], expected), "\(fields[0]) field \(i): \(values[i]) != \(expected)")
        }
    }

    // Given the independent C results, when the same calls run in Swift, then the bits agree.
    func testIndependentCResults() throws {
        let lines = try readLines("\(ReplayTests.data)/extra-results.txt").filter { !$0.isEmpty }
        var row = 0
        func next() -> String {
            defer { row += 1 }
            return row < lines.count ? lines[row] : ""
        }
        let nodesF = nodes.map { Float($0) }
        compare(try Sections.hollowRectangleRounded(width: 5.0, height: 8.0, thickness: 0.3, outerRadius: 0.6).fields, next())
        compare(try Sections.iShapeSymmetricFilleted(depth: 10.0, flangeWidth: 6.0, flangeThickness: 0.8, webThickness: 0.4, rootRadius: 0.2).fields, next())
        compare(try Sections.channelFilleted(depth: 10.0, flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 1.0, rootRadius: 0.25).fields, next())
        compare(try Sections.teeFilleted(depth: 10.0, flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 2.0, rootRadius: 0.25).fields, next())
        compare(try Sections.angleFilleted(legX: 4.0, legY: 3.0, thickness: 1.0, rootRadius: 0.25).fields, next())
        compare(try Sections.iShapeSymmetricTapered(depth: 10.0, flangeWidth: 6.0, flangeThickness: 1.0, webThickness: 0.5, slope: 0.1).fields, next())
        compare(try Sections.channelTapered(depth: 10.0, flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 1.0, slope: 0.1).fields, next())
        compare(try Sections.shift(ixx: 4.0, iyy: 2.0, ixy: 0.3, area: 5.0, dx: 2.0, dy: 3.0).fields, next())
        compare(try Sections.rotate(ixx: 4.0, iyy: 2.0, ixy: 0.3, angle: 0.7).fields, next())
        compare(try Sections.principal(ixx: 4.0, iyy: 2.0, ixy: 0.3).fields, next())
        compare([try Sections.femTorsionConstant(nodes: nodes, triangles: triangles)], next())
        compare([try Sections.femWarpingConstant(nodes: nodes, triangles: triangles)], next())
        let centre = try Sections.femShearCentre(nodes: nodes, triangles: triangles)
        compare([centre.x, centre.y], next())
        compare(try Sections.femShearAreasPilkey(nodes: nodes, triangles: triangles, poissonRatio: 0.3).fields, next())
        compare(try Sections.femShearAreasCowper(nodes: nodes, triangles: triangles, poissonRatio: 0.3).fields, next())
        compare(try Sections.hollowRectangleRounded(width: Float(5.0), height: 8.0, thickness: 0.3, outerRadius: 0.6).fields, next())
        compare(try Sections.iShapeSymmetricFilleted(depth: Float(10.0), flangeWidth: 6.0, flangeThickness: 0.8, webThickness: 0.4, rootRadius: 0.2).fields, next())
        compare(try Sections.channelFilleted(depth: Float(10.0), flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 1.0, rootRadius: 0.25).fields, next())
        compare(try Sections.teeFilleted(depth: Float(10.0), flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 2.0, rootRadius: 0.25).fields, next())
        compare(try Sections.angleFilleted(legX: Float(4.0), legY: 3.0, thickness: 1.0, rootRadius: 0.25).fields, next())
        compare(try Sections.iShapeSymmetricTapered(depth: Float(10.0), flangeWidth: 6.0, flangeThickness: 1.0, webThickness: 0.5, slope: 0.1).fields, next())
        compare(try Sections.channelTapered(depth: Float(10.0), flangeWidth: 4.0, flangeThickness: 1.0, webThickness: 1.0, slope: 0.1).fields, next())
        compare(try Sections.shift(ixx: Float(4.0), iyy: 2.0, ixy: 0.3, area: 5.0, dx: 2.0, dy: 3.0).fields, next())
        compare(try Sections.rotate(ixx: Float(4.0), iyy: 2.0, ixy: 0.3, angle: 0.7).fields, next())
        compare(try Sections.principal(ixx: Float(4.0), iyy: 2.0, ixy: 0.3).fields, next())
        compare([Double(try Sections.femTorsionConstant(nodes: nodesF, triangles: triangles))], next())
        compare([Double(try Sections.femWarpingConstant(nodes: nodesF, triangles: triangles))], next())
        let centreF = try Sections.femShearCentre(nodes: nodesF, triangles: triangles)
        compare([Double(centreF.x), Double(centreF.y)], next())
        compare(try Sections.femShearAreasPilkey(nodes: nodesF, triangles: triangles, poissonRatio: Float(0.3)).fields, next())
        compare(try Sections.femShearAreasCowper(nodes: nodesF, triangles: triangles, poissonRatio: Float(0.3)).fields, next())
        XCTAssertEqual(row, lines.count, "extra C result rows")
    }

    private func formed(_ name: String, _ a: [Double], single: Bool) throws -> [Double] {
        let f = a.map { Float($0) }
        switch (name, single) {
        case ("channelFilleted", false):
            return try Sections.channelFilleted(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], rootRadius: a[4]).fields
        case ("channelFilleted", true):
            return try Sections.channelFilleted(depth: f[0], flangeWidth: f[1], flangeThickness: f[2], webThickness: f[3], rootRadius: f[4]).fields
        case ("teeFilleted", false):
            return try Sections.teeFilleted(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], rootRadius: a[4]).fields
        case ("teeFilleted", true):
            return try Sections.teeFilleted(depth: f[0], flangeWidth: f[1], flangeThickness: f[2], webThickness: f[3], rootRadius: f[4]).fields
        case ("angleFilleted", false):
            return try Sections.angleFilleted(legX: a[0], legY: a[1], thickness: a[2], rootRadius: a[3]).fields
        case ("angleFilleted", true):
            return try Sections.angleFilleted(legX: f[0], legY: f[1], thickness: f[2], rootRadius: f[3]).fields
        case ("iShapeSymmetricTapered", false):
            return try Sections.iShapeSymmetricTapered(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], slope: a[4]).fields
        case ("iShapeSymmetricTapered", true):
            return try Sections.iShapeSymmetricTapered(depth: f[0], flangeWidth: f[1], flangeThickness: f[2], webThickness: f[3], slope: f[4]).fields
        case ("channelTapered", false):
            return try Sections.channelTapered(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], slope: a[4]).fields
        case ("channelTapered", true):
            return try Sections.channelTapered(depth: f[0], flangeWidth: f[1], flangeThickness: f[2], webThickness: f[3], slope: f[4]).fields
        default:
            XCTFail("unknown function \(name)")
            return []
        }
    }

    // Given the generated references of fillets and tapers, when called, then each result is inside 128 eps.
    func testFilletAndTaperReferences() throws {
        var count = 0
        for file in ["fillets", "tapered"] {
            for line in try readLines("tests/data/\(file).tsv") where !line.isEmpty && !line.hasPrefix("#") {
                let f = line.split(whereSeparator: { $0 == " " || $0 == "\t" }).map(String.init)
                let single = f[0] == "f32"
                let angle = f[1] == "angle"
                let name = file == "fillets" ? f[1] + "Filleted" : (f[1] == "i" ? "iShapeSymmetricTapered" : "channelTapered")
                let indices = angle ? [4, 3, 5, 7] : [3, 4, 5, 6, 7]
                var args = indices.map { Double(f[$0]) ?? .nan }
                if single { args = indices.map { Double(Float(f[$0]) ?? .nan) } }
                let got = try formed(name, args, single: single)
                let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
                for i in 0..<6 {
                    let expected = Double(f[8 + i]) ?? .nan
                    let scale = i == 5 ? got[3] + got[4] : abs(expected)
                    XCTAssertTrue(abs(got[i] - expected) <= 128 * eps * scale, "\(name) \(f[2]) field \(i)")
                }
                args[args.count - 1] = -1
                XCTAssertThrowsError(try formed(name, args, single: single), "negative radius or slope accepted")
                count += 1
            }
        }
        XCTAssertEqual(count, 28 + 14, "missing formed references")
    }
}

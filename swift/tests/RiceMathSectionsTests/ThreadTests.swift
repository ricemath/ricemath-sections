import Foundation
import XCTest

@testable import RiceMathSections

/// A counter of failures that four threads share.
private final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() {
        lock.lock()
        count += 1
        lock.unlock()
    }
    var value: Int {
        lock.lock()
        defer { lock.unlock() }
        return count
    }
}

final class ThreadTests: XCTestCase {
    // Given four threads, when calculations overlap, then successes and errors stay independent.
    func testFourThreads() {
        let failures = Failures()
        let group = DispatchGroup()
        for id in 0..<4 {
            group.enter()
            let thread = Thread {
                let width = Double(id + 1)
                for _ in 0..<100 {
                    if (try? Sections.rectangle(width: width, height: 2.0).area) != width * 2 {
                        failures.add()
                    }
                    if ((try? Sections.circle(diameter: Float(width)).area) ?? 0) <= 0 { failures.add() }
                    do {
                        _ = try Sections.rectangle(width: -width, height: 2.0)
                        failures.add()
                    } catch let error as SectionsError {
                        if error.field != "width" { failures.add() }
                    } catch {
                        failures.add()
                    }
                }
                group.leave()
            }
            thread.start()
        }
        group.wait()
        XCTAssertEqual(failures.value, 0)
    }
}

import RiceMathSections

do {
    let section = try Sections.rectangle(width: 0.2, height: 0.4)
    print("area = \(section.area)")
    print("ixx = \(section.ixx)")
    let j = try Sections.torsionCircle(diameter: Measured(0.1, stdDev: 0.001))
    print("j = \(j.value), std dev = \(j.stdDev), note = \(j.note)")
    do {
        _ = try Sections.rectangle(width: -1.0, height: 2.0)
    } catch let error as SectionsError {
        print("error: \(error.kind) on \(error.field): \(error.reason)")
    }
} catch {
    print("unexpected error: \(error)")
}

// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.

@testable import RiceMathSections

/// Call a plain function by its C name. Return nil for an unknown name.
func replayCall(_ item: String, f32: Bool, _ a: [Double]) throws -> [Double]? {
    switch (item, f32) {
    case ("rectangle", false): return try Sections.rectangle(width: a[0], height: a[1]).fields
    case ("rectangle", true): return try Sections.rectangle(width: Float(a[0]), height: Float(a[1])).fields
    case ("circle", false): return try Sections.circle(diameter: a[0]).fields
    case ("circle", true): return try Sections.circle(diameter: Float(a[0])).fields
    case ("hollow_circle", false): return try Sections.hollowCircle(diameter: a[0], thickness: a[1]).fields
    case ("hollow_circle", true): return try Sections.hollowCircle(diameter: Float(a[0]), thickness: Float(a[1])).fields
    case ("hollow_rectangle", false): return try Sections.hollowRectangle(width: a[0], height: a[1], thickness: a[2]).fields
    case ("hollow_rectangle", true): return try Sections.hollowRectangle(width: Float(a[0]), height: Float(a[1]), thickness: Float(a[2])).fields
    case ("hollow_rectangle_rounded", false): return try Sections.hollowRectangleRounded(width: a[0], height: a[1], thickness: a[2], outerRadius: a[3]).fields
    case ("hollow_rectangle_rounded", true): return try Sections.hollowRectangleRounded(width: Float(a[0]), height: Float(a[1]), thickness: Float(a[2]), outerRadius: Float(a[3])).fields
    case ("ellipse", false): return try Sections.ellipse(width: a[0], height: a[1]).fields
    case ("ellipse", true): return try Sections.ellipse(width: Float(a[0]), height: Float(a[1])).fields
    case ("hollow_ellipse", false): return try Sections.hollowEllipse(width: a[0], height: a[1], innerWidth: a[2], innerHeight: a[3]).fields
    case ("hollow_ellipse", true): return try Sections.hollowEllipse(width: Float(a[0]), height: Float(a[1]), innerWidth: Float(a[2]), innerHeight: Float(a[3])).fields
    case ("triangle", false): return try Sections.triangle(base: a[0], height: a[1], apexOffset: a[2]).fields
    case ("triangle", true): return try Sections.triangle(base: Float(a[0]), height: Float(a[1]), apexOffset: Float(a[2])).fields
    case ("trapezoid", false): return try Sections.trapezoid(bottomWidth: a[0], topWidth: a[1], height: a[2]).fields
    case ("trapezoid", true): return try Sections.trapezoid(bottomWidth: Float(a[0]), topWidth: Float(a[1]), height: Float(a[2])).fields
    case ("regular_polygon", false): return try Sections.regularPolygon(sides: u32(a[0]), circumradius: a[1]).fields
    case ("regular_polygon", true): return try Sections.regularPolygon(sides: u32(a[0]), circumradius: Float(a[1])).fields
    case ("circular_sector", false): return try Sections.circularSector(radius: a[0], halfAngle: a[1]).fields
    case ("circular_sector", true): return try Sections.circularSector(radius: Float(a[0]), halfAngle: Float(a[1])).fields
    case ("circular_segment", false): return try Sections.circularSegment(radius: a[0], halfAngle: a[1]).fields
    case ("circular_segment", true): return try Sections.circularSegment(radius: Float(a[0]), halfAngle: Float(a[1])).fields
    case ("semicircle", false): return try Sections.semicircle(diameter: a[0]).fields
    case ("semicircle", true): return try Sections.semicircle(diameter: Float(a[0])).fields
    case ("i_shape", false): return try Sections.iShape(depth: a[0], topWidth: a[1], topThickness: a[2], bottomWidth: a[3], bottomThickness: a[4], webThickness: a[5]).fields
    case ("i_shape", true): return try Sections.iShape(depth: Float(a[0]), topWidth: Float(a[1]), topThickness: Float(a[2]), bottomWidth: Float(a[3]), bottomThickness: Float(a[4]), webThickness: Float(a[5])).fields
    case ("i_shape_symmetric", false): return try Sections.iShapeSymmetric(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3]).fields
    case ("i_shape_symmetric", true): return try Sections.iShapeSymmetric(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3])).fields
    case ("i_shape_symmetric_filleted", false): return try Sections.iShapeSymmetricFilleted(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], rootRadius: a[4]).fields
    case ("i_shape_symmetric_filleted", true): return try Sections.iShapeSymmetricFilleted(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3]), rootRadius: Float(a[4])).fields
    case ("channel", false): return try Sections.channel(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3]).fields
    case ("channel", true): return try Sections.channel(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3])).fields
    case ("tee", false): return try Sections.tee(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3]).fields
    case ("tee", true): return try Sections.tee(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3])).fields
    case ("channel_filleted", false): return try Sections.channelFilleted(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], rootRadius: a[4]).fields
    case ("channel_filleted", true): return try Sections.channelFilleted(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3]), rootRadius: Float(a[4])).fields
    case ("tee_filleted", false): return try Sections.teeFilleted(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], rootRadius: a[4]).fields
    case ("tee_filleted", true): return try Sections.teeFilleted(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3]), rootRadius: Float(a[4])).fields
    case ("angle_filleted", false): return try Sections.angleFilleted(legX: a[0], legY: a[1], thickness: a[2], rootRadius: a[3]).fields
    case ("angle_filleted", true): return try Sections.angleFilleted(legX: Float(a[0]), legY: Float(a[1]), thickness: Float(a[2]), rootRadius: Float(a[3])).fields
    case ("i_shape_symmetric_tapered", false): return try Sections.iShapeSymmetricTapered(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], slope: a[4]).fields
    case ("i_shape_symmetric_tapered", true): return try Sections.iShapeSymmetricTapered(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3]), slope: Float(a[4])).fields
    case ("channel_tapered", false): return try Sections.channelTapered(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3], slope: a[4]).fields
    case ("channel_tapered", true): return try Sections.channelTapered(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3]), slope: Float(a[4])).fields
    case ("angle", false): return try Sections.angle(legX: a[0], legY: a[1], thickness: a[2]).fields
    case ("angle", true): return try Sections.angle(legX: Float(a[0]), legY: Float(a[1]), thickness: Float(a[2])).fields
    case ("angle_equal", false): return try Sections.angleEqual(leg: a[0], thickness: a[1]).fields
    case ("angle_equal", true): return try Sections.angleEqual(leg: Float(a[0]), thickness: Float(a[1])).fields
    case ("z_shape", false): return try Sections.zShape(depth: a[0], flangeWidth: a[1], flangeThickness: a[2], webThickness: a[3]).fields
    case ("z_shape", true): return try Sections.zShape(depth: Float(a[0]), flangeWidth: Float(a[1]), flangeThickness: Float(a[2]), webThickness: Float(a[3])).fields
    case ("polygon", false): return try Sections.polygon(xy: Array(a[0...])).fields
    case ("polygon_plastic", false): return try Sections.polygonPlastic(xy: Array(a[0...])).fields
    case ("composite", false): return try Sections.composite(parts: partsOf(a)).fields
    case ("polygon", true): return try Sections.polygon(xy: a[0...].map { Float($0) }).fields
    case ("polygon_plastic", true): return try Sections.polygonPlastic(xy: a[0...].map { Float($0) }).fields
    case ("composite", true): return try Sections.composite(parts: partsF32Of(a)).fields
    case ("torsion_circle", false): return [try Sections.torsionCircle(diameter: a[0])]
    case ("torsion_circle", true): return [Double(try Sections.torsionCircle(diameter: Float(a[0])))]
    case ("torsion_hollow_circle", false): return [try Sections.torsionHollowCircle(diameter: a[0], thickness: a[1])]
    case ("torsion_hollow_circle", true): return [Double(try Sections.torsionHollowCircle(diameter: Float(a[0]), thickness: Float(a[1])))]
    case ("torsion_ellipse", false): return [try Sections.torsionEllipse(width: a[0], height: a[1])]
    case ("torsion_ellipse", true): return [Double(try Sections.torsionEllipse(width: Float(a[0]), height: Float(a[1])))]
    case ("torsion_equilateral_triangle", false): return [try Sections.torsionEquilateralTriangle(side: a[0])]
    case ("torsion_equilateral_triangle", true): return [Double(try Sections.torsionEquilateralTriangle(side: Float(a[0])))]
    case ("torsion_rectangle", false): return [try Sections.torsionRectangle(width: a[0], height: a[1])]
    case ("torsion_rectangle", true): return [Double(try Sections.torsionRectangle(width: Float(a[0]), height: Float(a[1])))]
    case ("torsion_thin_wall_closed", false): return [try Sections.torsionThinWallClosed(enclosedArea: a[0], segments: Array(a[1...]))]
    case ("torsion_thin_wall_open_approx", false): return [try Sections.torsionThinWallOpenApprox(segments: Array(a[0...]))]
    case ("torsion_thin_wall_closed", true): return [Double(try Sections.torsionThinWallClosed(enclosedArea: Float(a[0]), segments: a[1...].map { Float($0) }))]
    case ("torsion_thin_wall_open_approx", true): return [Double(try Sections.torsionThinWallOpenApprox(segments: a[0...].map { Float($0) }))]
    case ("shift", false): return try Sections.shift(ixx: a[0], iyy: a[1], ixy: a[2], area: a[3], dx: a[4], dy: a[5]).fields
    case ("rotate", false): return try Sections.rotate(ixx: a[0], iyy: a[1], ixy: a[2], angle: a[3]).fields
    case ("principal", false): return try Sections.principal(ixx: a[0], iyy: a[1], ixy: a[2]).fields
    case ("shift", true): return try Sections.shift(ixx: Float(a[0]), iyy: Float(a[1]), ixy: Float(a[2]), area: Float(a[3]), dx: Float(a[4]), dy: Float(a[5])).fields
    case ("rotate", true): return try Sections.rotate(ixx: Float(a[0]), iyy: Float(a[1]), ixy: Float(a[2]), angle: Float(a[3])).fields
    case ("principal", true): return try Sections.principal(ixx: Float(a[0]), iyy: Float(a[1]), ixy: Float(a[2])).fields
    default: return nil
    }
}

/// The names that `replayCall` knows.
let replayNames: Set<String> = [
    "rectangle",
    "circle",
    "hollow_circle",
    "hollow_rectangle",
    "hollow_rectangle_rounded",
    "ellipse",
    "hollow_ellipse",
    "triangle",
    "trapezoid",
    "regular_polygon",
    "circular_sector",
    "circular_segment",
    "semicircle",
    "i_shape",
    "i_shape_symmetric",
    "i_shape_symmetric_filleted",
    "channel",
    "tee",
    "channel_filleted",
    "tee_filleted",
    "angle_filleted",
    "i_shape_symmetric_tapered",
    "channel_tapered",
    "angle",
    "angle_equal",
    "z_shape",
    "polygon",
    "polygon_plastic",
    "composite",
    "torsion_circle",
    "torsion_hollow_circle",
    "torsion_ellipse",
    "torsion_equilateral_triangle",
    "torsion_rectangle",
    "torsion_thin_wall_closed",
    "torsion_thin_wall_open_approx",
    "shift",
    "rotate",
    "principal",
]

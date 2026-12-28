// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.

import CRiceMathSections

extension Sections {
    /// Calls the C function `rm_sections_rectangle`.
    public static func rectangle(width: Double, height: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rectangle(width, height, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_rectangle_f32`.
    public static func rectangle(width: Float, height: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rectangle_f32(width, height, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_circle`.
    public static func circle(diameter: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circle(diameter, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_circle_f32`.
    public static func circle(diameter: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circle_f32(diameter, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_hollow_circle`.
    public static func hollowCircle(diameter: Double, thickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_circle(diameter, thickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_hollow_circle_f32`.
    public static func hollowCircle(diameter: Float, thickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_circle_f32(diameter, thickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_hollow_rectangle`.
    public static func hollowRectangle(width: Double, height: Double, thickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_rectangle(width, height, thickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_hollow_rectangle_f32`.
    public static func hollowRectangle(width: Float, height: Float, thickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_rectangle_f32(width, height, thickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_hollow_rectangle_rounded`.
    public static func hollowRectangleRounded(width: Double, height: Double, thickness: Double, outerRadius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_rectangle_rounded(width, height, thickness, outerRadius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_hollow_rectangle_rounded_f32`.
    public static func hollowRectangleRounded(width: Float, height: Float, thickness: Float, outerRadius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_rectangle_rounded_f32(width, height, thickness, outerRadius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_ellipse`.
    public static func ellipse(width: Double, height: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_ellipse(width, height, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_ellipse_f32`.
    public static func ellipse(width: Float, height: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_ellipse_f32(width, height, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_hollow_ellipse`.
    public static func hollowEllipse(width: Double, height: Double, innerWidth: Double, innerHeight: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_ellipse(width, height, innerWidth, innerHeight, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_hollow_ellipse_f32`.
    public static func hollowEllipse(width: Float, height: Float, innerWidth: Float, innerHeight: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_hollow_ellipse_f32(width, height, innerWidth, innerHeight, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_triangle`.
    public static func triangle(base: Double, height: Double, apexOffset: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_triangle(base, height, apexOffset, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_triangle_f32`.
    public static func triangle(base: Float, height: Float, apexOffset: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_triangle_f32(base, height, apexOffset, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_trapezoid`.
    public static func trapezoid(bottomWidth: Double, topWidth: Double, height: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_trapezoid(bottomWidth, topWidth, height, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_trapezoid_f32`.
    public static func trapezoid(bottomWidth: Float, topWidth: Float, height: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_trapezoid_f32(bottomWidth, topWidth, height, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_regular_polygon`.
    public static func regularPolygon(sides: UInt32, circumradius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_regular_polygon(sides, circumradius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_regular_polygon_f32`.
    public static func regularPolygon(sides: UInt32, circumradius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_regular_polygon_f32(sides, circumradius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_circular_sector`.
    public static func circularSector(radius: Double, halfAngle: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circular_sector(radius, halfAngle, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_circular_sector_f32`.
    public static func circularSector(radius: Float, halfAngle: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circular_sector_f32(radius, halfAngle, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_circular_segment`.
    public static func circularSegment(radius: Double, halfAngle: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circular_segment(radius, halfAngle, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_circular_segment_f32`.
    public static func circularSegment(radius: Float, halfAngle: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_circular_segment_f32(radius, halfAngle, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_semicircle`.
    public static func semicircle(diameter: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_semicircle(diameter, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_semicircle_f32`.
    public static func semicircle(diameter: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_semicircle_f32(diameter, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_i_shape`.
    public static func iShape(depth: Double, topWidth: Double, topThickness: Double, bottomWidth: Double, bottomThickness: Double, webThickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_i_shape_f32`.
    public static func iShape(depth: Float, topWidth: Float, topThickness: Float, bottomWidth: Float, bottomThickness: Float, webThickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_f32(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric`.
    public static func iShapeSymmetric(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric_f32`.
    public static func iShapeSymmetric(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric_f32(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric_filleted`.
    public static func iShapeSymmetricFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric_filleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric_filleted_f32`.
    public static func iShapeSymmetricFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric_filleted_f32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_channel`.
    public static func channel(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_channel_f32`.
    public static func channel(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel_f32(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_tee`.
    public static func tee(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_tee(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_tee_f32`.
    public static func tee(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_tee_f32(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_channel_filleted`.
    public static func channelFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel_filleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_channel_filleted_f32`.
    public static func channelFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel_filleted_f32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_tee_filleted`.
    public static func teeFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_tee_filleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_tee_filleted_f32`.
    public static func teeFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_tee_filleted_f32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_angle_filleted`.
    public static func angleFilleted(legX: Double, legY: Double, thickness: Double, rootRadius: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle_filleted(legX, legY, thickness, rootRadius, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_angle_filleted_f32`.
    public static func angleFilleted(legX: Float, legY: Float, thickness: Float, rootRadius: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle_filleted_f32(legX, legY, thickness, rootRadius, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric_tapered`.
    public static func iShapeSymmetricTapered(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, slope: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric_tapered(depth, flangeWidth, flangeThickness, webThickness, slope, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_i_shape_symmetric_tapered_f32`.
    public static func iShapeSymmetricTapered(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, slope: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_i_shape_symmetric_tapered_f32(depth, flangeWidth, flangeThickness, webThickness, slope, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_channel_tapered`.
    public static func channelTapered(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, slope: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel_tapered(depth, flangeWidth, flangeThickness, webThickness, slope, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_channel_tapered_f32`.
    public static func channelTapered(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, slope: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_channel_tapered_f32(depth, flangeWidth, flangeThickness, webThickness, slope, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_angle`.
    public static func angle(legX: Double, legY: Double, thickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle(legX, legY, thickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_angle_f32`.
    public static func angle(legX: Float, legY: Float, thickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle_f32(legX, legY, thickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_angle_equal`.
    public static func angleEqual(leg: Double, thickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle_equal(leg, thickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_angle_equal_f32`.
    public static func angleEqual(leg: Float, thickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_angle_equal_f32(leg, thickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_z_shape`.
    public static func zShape(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double) throws -> Section {
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_z_shape(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_z_shape_f32`.
    public static func zShape(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float) throws -> SectionF32 {
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_z_shape_f32(depth, flangeWidth, flangeThickness, webThickness, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_polygon`.
    public static func polygon(xy: [Double]) throws -> Section {
        let xyCount = try groupCount(xy.count, 2, "xy")
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_polygon(xy, xyCount, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_polygon_plastic`.
    public static func polygonPlastic(xy: [Double]) throws -> Plastic {
        let xyCount = try groupCount(xy.count, 2, "xy")
        var out = rm_sections_plastic()
        var detail = rm_sections_error_detail()
        let code = rm_sections_polygon_plastic(xy, xyCount, &out, &detail)
        try check(code, detail)
        return Plastic(out)
    }

    /// Calls the C function `rm_sections_composite`.
    public static func composite(parts: [Part]) throws -> Section {
        let partsCount = try groupCount(parts.count, 1, "parts")
        let partsC = try parts.map { try $0.cValue() }
        var out = rm_sections_section()
        var detail = rm_sections_error_detail()
        let code = rm_sections_composite(partsC, partsCount, &out, &detail)
        try check(code, detail)
        return Section(out)
    }

    /// Calls the C function `rm_sections_polygon_f32`.
    public static func polygon(xy: [Float]) throws -> SectionF32 {
        let xyCount = try groupCount(xy.count, 2, "xy")
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_polygon_f32(xy, xyCount, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_polygon_plastic_f32`.
    public static func polygonPlastic(xy: [Float]) throws -> PlasticF32 {
        let xyCount = try groupCount(xy.count, 2, "xy")
        var out = rm_sections_plastic_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_polygon_plastic_f32(xy, xyCount, &out, &detail)
        try check(code, detail)
        return PlasticF32(out)
    }

    /// Calls the C function `rm_sections_composite_f32`.
    public static func composite(parts: [PartF32]) throws -> SectionF32 {
        let partsCount = try groupCount(parts.count, 1, "parts")
        let partsC = try parts.map { try $0.cValue() }
        var out = rm_sections_section_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_composite_f32(partsC, partsCount, &out, &detail)
        try check(code, detail)
        return SectionF32(out)
    }

    /// Calls the C function `rm_sections_torsion_circle`.
    public static func torsionCircle(diameter: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle(diameter, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_circle_f32`.
    public static func torsionCircle(diameter: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle_f32(diameter, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle`.
    public static func torsionHollowCircle(diameter: Double, thickness: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle(diameter, thickness, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle_f32`.
    public static func torsionHollowCircle(diameter: Float, thickness: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle_f32(diameter, thickness, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_ellipse`.
    public static func torsionEllipse(width: Double, height: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse(width, height, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_ellipse_f32`.
    public static func torsionEllipse(width: Float, height: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse_f32(width, height, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle`.
    public static func torsionEquilateralTriangle(side: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle(side, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle_f32`.
    public static func torsionEquilateralTriangle(side: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle_f32(side, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_rectangle`.
    public static func torsionRectangle(width: Double, height: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle(width, height, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_rectangle_f32`.
    public static func torsionRectangle(width: Float, height: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle_f32(width, height, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_thin_wall_closed`.
    public static func torsionThinWallClosed(enclosedArea: Double, segments: [Double]) throws -> Double {
        let segmentsCount = try groupCount(segments.count, 2, "segments")
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_thin_wall_closed(enclosedArea, segments, segmentsCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_thin_wall_open_approx`.
    public static func torsionThinWallOpenApprox(segments: [Double]) throws -> Double {
        let segmentsCount = try groupCount(segments.count, 2, "segments")
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_thin_wall_open_approx(segments, segmentsCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_thin_wall_closed_f32`.
    public static func torsionThinWallClosed(enclosedArea: Float, segments: [Float]) throws -> Float {
        let segmentsCount = try groupCount(segments.count, 2, "segments")
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_thin_wall_closed_f32(enclosedArea, segments, segmentsCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_torsion_thin_wall_open_approx_f32`.
    public static func torsionThinWallOpenApprox(segments: [Float]) throws -> Float {
        let segmentsCount = try groupCount(segments.count, 2, "segments")
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_thin_wall_open_approx_f32(segments, segmentsCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_fem_torsion_constant`.
    public static func femTorsionConstant(nodes: [Double], triangles: [Int]) throws -> Double {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_torsion_constant(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_fem_warping_constant`.
    public static func femWarpingConstant(nodes: [Double], triangles: [Int]) throws -> Double {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out: Double = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_warping_constant(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_fem_shear_centre`.
    public static func femShearCentre(nodes: [Double], triangles: [Int]) throws -> (x: Double, y: Double) {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = [Double](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_centre(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return (x: out[0], y: out[1])
    }

    /// Calls the C function `rm_sections_fem_shear_areas_pilkey`.
    public static func femShearAreasPilkey(nodes: [Double], triangles: [Int], poissonRatio: Double) throws -> ShearAreas {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = rm_sections_shear_areas()
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_areas_pilkey(nodes, nodesCount, triangles, trianglesCount, poissonRatio, &out, &detail)
        try check(code, detail)
        return ShearAreas(out)
    }

    /// Calls the C function `rm_sections_fem_shear_areas_cowper`.
    public static func femShearAreasCowper(nodes: [Double], triangles: [Int], poissonRatio: Double) throws -> ShearAreas {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = rm_sections_shear_areas()
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_areas_cowper(nodes, nodesCount, triangles, trianglesCount, poissonRatio, &out, &detail)
        try check(code, detail)
        return ShearAreas(out)
    }

    /// Calls the C function `rm_sections_fem_torsion_constant_f32`.
    public static func femTorsionConstant(nodes: [Float], triangles: [Int]) throws -> Float {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_torsion_constant_f32(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_fem_warping_constant_f32`.
    public static func femWarpingConstant(nodes: [Float], triangles: [Int]) throws -> Float {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out: Float = 0
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_warping_constant_f32(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return out
    }

    /// Calls the C function `rm_sections_fem_shear_centre_f32`.
    public static func femShearCentre(nodes: [Float], triangles: [Int]) throws -> (x: Float, y: Float) {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = [Float](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_centre_f32(nodes, nodesCount, triangles, trianglesCount, &out, &detail)
        try check(code, detail)
        return (x: out[0], y: out[1])
    }

    /// Calls the C function `rm_sections_fem_shear_areas_pilkey_f32`.
    public static func femShearAreasPilkey(nodes: [Float], triangles: [Int], poissonRatio: Float) throws -> ShearAreasF32 {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = rm_sections_shear_areas_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_areas_pilkey_f32(nodes, nodesCount, triangles, trianglesCount, poissonRatio, &out, &detail)
        try check(code, detail)
        return ShearAreasF32(out)
    }

    /// Calls the C function `rm_sections_fem_shear_areas_cowper_f32`.
    public static func femShearAreasCowper(nodes: [Float], triangles: [Int], poissonRatio: Float) throws -> ShearAreasF32 {
        let nodesCount = try groupCount(nodes.count, 2, "nodes")
        let trianglesCount = try groupCount(triangles.count, 3, "triangles")
        var out = rm_sections_shear_areas_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_fem_shear_areas_cowper_f32(nodes, nodesCount, triangles, trianglesCount, poissonRatio, &out, &detail)
        try check(code, detail)
        return ShearAreasF32(out)
    }

    /// Calls the C function `rm_sections_shift`.
    public static func shift(ixx: Double, iyy: Double, ixy: Double, area: Double, dx: Double, dy: Double) throws -> Moments {
        var out = rm_sections_moments()
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift(ixx, iyy, ixy, area, dx, dy, &out, &detail)
        try check(code, detail)
        return Moments(out)
    }

    /// Calls the C function `rm_sections_rotate`.
    public static func rotate(ixx: Double, iyy: Double, ixy: Double, angle: Double) throws -> Moments {
        var out = rm_sections_moments()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate(ixx, iyy, ixy, angle, &out, &detail)
        try check(code, detail)
        return Moments(out)
    }

    /// Calls the C function `rm_sections_principal`.
    public static func principal(ixx: Double, iyy: Double, ixy: Double) throws -> Principal {
        var out = rm_sections_principal()
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal(ixx, iyy, ixy, &out, &detail)
        try check(code, detail)
        return Principal(out)
    }

    /// Calls the C function `rm_sections_shift_f32`.
    public static func shift(ixx: Float, iyy: Float, ixy: Float, area: Float, dx: Float, dy: Float) throws -> MomentsF32 {
        var out = rm_sections_moments_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift_f32(ixx, iyy, ixy, area, dx, dy, &out, &detail)
        try check(code, detail)
        return MomentsF32(out)
    }

    /// Calls the C function `rm_sections_rotate_f32`.
    public static func rotate(ixx: Float, iyy: Float, ixy: Float, angle: Float) throws -> MomentsF32 {
        var out = rm_sections_moments_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate_f32(ixx, iyy, ixy, angle, &out, &detail)
        try check(code, detail)
        return MomentsF32(out)
    }

    /// Calls the C function `rm_sections_principal_f32`.
    public static func principal(ixx: Float, iyy: Float, ixy: Float) throws -> PrincipalF32 {
        var out = rm_sections_principal_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal_f32(ixx, iyy, ixy, &out, &detail)
        try check(code, detail)
        return PrincipalF32(out)
    }

}

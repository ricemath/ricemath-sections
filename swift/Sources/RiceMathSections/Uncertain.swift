// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.

import CRiceMathSections

extension Sections {
    /// Calls the C function `rm_sections_torsion_circle_u`.
    public static func torsionCircle(diameter: Measured) throws -> MeasuredOut {
        var out = rm_measured_out()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle_u(diameter.c, &out, &detail)
        try check(code, detail)
        return MeasuredOut(out)
    }

    /// Calls the C function `rm_sections_torsion_circle_f32_u`.
    public static func torsionCircle(diameter: MeasuredF32) throws -> MeasuredOutF32 {
        var out = rm_measured_out_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle_f32_u(diameter.c, &out, &detail)
        try check(code, detail)
        return MeasuredOutF32(out)
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle_u`.
    public static func torsionHollowCircle(diameter: Measured, thickness: Measured) throws -> MeasuredOut {
        var out = rm_measured_out()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle_u(diameter.c, thickness.c, &out, &detail)
        try check(code, detail)
        return MeasuredOut(out)
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle_f32_u`.
    public static func torsionHollowCircle(diameter: MeasuredF32, thickness: MeasuredF32) throws -> MeasuredOutF32 {
        var out = rm_measured_out_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle_f32_u(diameter.c, thickness.c, &out, &detail)
        try check(code, detail)
        return MeasuredOutF32(out)
    }

    /// Calls the C function `rm_sections_torsion_ellipse_u`.
    public static func torsionEllipse(width: Measured, height: Measured) throws -> MeasuredOut {
        var out = rm_measured_out()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse_u(width.c, height.c, &out, &detail)
        try check(code, detail)
        return MeasuredOut(out)
    }

    /// Calls the C function `rm_sections_torsion_ellipse_f32_u`.
    public static func torsionEllipse(width: MeasuredF32, height: MeasuredF32) throws -> MeasuredOutF32 {
        var out = rm_measured_out_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse_f32_u(width.c, height.c, &out, &detail)
        try check(code, detail)
        return MeasuredOutF32(out)
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle_u`.
    public static func torsionEquilateralTriangle(side: Measured) throws -> MeasuredOut {
        var out = rm_measured_out()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle_u(side.c, &out, &detail)
        try check(code, detail)
        return MeasuredOut(out)
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle_f32_u`.
    public static func torsionEquilateralTriangle(side: MeasuredF32) throws -> MeasuredOutF32 {
        var out = rm_measured_out_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle_f32_u(side.c, &out, &detail)
        try check(code, detail)
        return MeasuredOutF32(out)
    }

    /// Calls the C function `rm_sections_torsion_rectangle_u`.
    public static func torsionRectangle(width: Measured, height: Measured) throws -> MeasuredOut {
        var out = rm_measured_out()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle_u(width.c, height.c, &out, &detail)
        try check(code, detail)
        return MeasuredOut(out)
    }

    /// Calls the C function `rm_sections_torsion_rectangle_f32_u`.
    public static func torsionRectangle(width: MeasuredF32, height: MeasuredF32) throws -> MeasuredOutF32 {
        var out = rm_measured_out_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle_f32_u(width.c, height.c, &out, &detail)
        try check(code, detail)
        return MeasuredOutF32(out)
    }

    /// Calls the C function `rm_sections_shift_u`.
    public static func shift(ixx: Measured, iyy: Measured, ixy: Measured, area: Measured, dx: Measured, dy: Measured) throws -> MomentsU {
        var out = rm_sections_moments_u()
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift_u(ixx.c, iyy.c, ixy.c, area.c, dx.c, dy.c, &out, &detail)
        try check(code, detail)
        return MomentsU(out)
    }

    /// Calls the C function `rm_sections_shift_f32_u`.
    public static func shift(ixx: MeasuredF32, iyy: MeasuredF32, ixy: MeasuredF32, area: MeasuredF32, dx: MeasuredF32, dy: MeasuredF32) throws -> MomentsUF32 {
        var out = rm_sections_moments_u_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift_f32_u(ixx.c, iyy.c, ixy.c, area.c, dx.c, dy.c, &out, &detail)
        try check(code, detail)
        return MomentsUF32(out)
    }

    /// Calls the C function `rm_sections_rotate_u`.
    public static func rotate(ixx: Measured, iyy: Measured, ixy: Measured, angle: Measured) throws -> MomentsU {
        var out = rm_sections_moments_u()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate_u(ixx.c, iyy.c, ixy.c, angle.c, &out, &detail)
        try check(code, detail)
        return MomentsU(out)
    }

    /// Calls the C function `rm_sections_rotate_f32_u`.
    public static func rotate(ixx: MeasuredF32, iyy: MeasuredF32, ixy: MeasuredF32, angle: MeasuredF32) throws -> MomentsUF32 {
        var out = rm_sections_moments_u_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate_f32_u(ixx.c, iyy.c, ixy.c, angle.c, &out, &detail)
        try check(code, detail)
        return MomentsUF32(out)
    }

    /// Calls the C function `rm_sections_principal_u`.
    public static func principal(ixx: Measured, iyy: Measured, ixy: Measured) throws -> PrincipalUout {
        var out = rm_sections_principal_uout()
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal_u(ixx.c, iyy.c, ixy.c, &out, &detail)
        try check(code, detail)
        return PrincipalUout(out)
    }

    /// Calls the C function `rm_sections_principal_f32_u`.
    public static func principal(ixx: MeasuredF32, iyy: MeasuredF32, ixy: MeasuredF32) throws -> PrincipalUoutF32 {
        var out = rm_sections_principal_uout_f32()
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal_f32_u(ixx.c, iyy.c, ixy.c, &out, &detail)
        try check(code, detail)
        return PrincipalUoutF32(out)
    }

    /// Calls the C function `rm_sections_torsion_circle_propagate`.
    public static func torsionCirclePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 1, "torsion_circle")
        var outValue = [Double](repeating: 0, count: 1)
        var outStdDev = [Double](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Double](repeating: 0, count: 1)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_circle_f32_propagate`.
    public static func torsionCirclePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 1, "torsion_circle")
        var outValue = [Float](repeating: 0, count: 1)
        var outStdDev = [Float](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Float](repeating: 0, count: 1)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_circle_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle_propagate`.
    public static func torsionHollowCirclePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_hollow_circle")
        var outValue = [Double](repeating: 0, count: 1)
        var outStdDev = [Double](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Double](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_hollow_circle_f32_propagate`.
    public static func torsionHollowCirclePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_hollow_circle")
        var outValue = [Float](repeating: 0, count: 1)
        var outStdDev = [Float](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Float](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_hollow_circle_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_ellipse_propagate`.
    public static func torsionEllipsePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_ellipse")
        var outValue = [Double](repeating: 0, count: 1)
        var outStdDev = [Double](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Double](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_ellipse_f32_propagate`.
    public static func torsionEllipsePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_ellipse")
        var outValue = [Float](repeating: 0, count: 1)
        var outStdDev = [Float](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Float](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_ellipse_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle_propagate`.
    public static func torsionEquilateralTrianglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 1, "torsion_equilateral_triangle")
        var outValue = [Double](repeating: 0, count: 1)
        var outStdDev = [Double](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Double](repeating: 0, count: 1)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_equilateral_triangle_f32_propagate`.
    public static func torsionEquilateralTrianglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 1, "torsion_equilateral_triangle")
        var outValue = [Float](repeating: 0, count: 1)
        var outStdDev = [Float](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Float](repeating: 0, count: 1)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_equilateral_triangle_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_rectangle_propagate`.
    public static func torsionRectanglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_rectangle")
        var outValue = [Double](repeating: 0, count: 1)
        var outStdDev = [Double](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Double](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_torsion_rectangle_f32_propagate`.
    public static func torsionRectanglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 2, "torsion_rectangle")
        var outValue = [Float](repeating: 0, count: 1)
        var outStdDev = [Float](repeating: 0, count: 1)
        var outNote = [Int32](repeating: 0, count: 1)
        var outGrad = [Float](repeating: 0, count: 2)
        var detail = rm_sections_error_detail()
        let code = rm_sections_torsion_rectangle_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_shift_propagate`.
    public static func shiftPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 6, "shift")
        var outValue = [Double](repeating: 0, count: 3)
        var outStdDev = [Double](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Double](repeating: 0, count: 18)
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_shift_f32_propagate`.
    public static func shiftPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 6, "shift")
        var outValue = [Float](repeating: 0, count: 3)
        var outStdDev = [Float](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Float](repeating: 0, count: 18)
        var detail = rm_sections_error_detail()
        let code = rm_sections_shift_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_rotate_propagate`.
    public static func rotatePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 4, "rotate")
        var outValue = [Double](repeating: 0, count: 3)
        var outStdDev = [Double](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Double](repeating: 0, count: 12)
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_rotate_f32_propagate`.
    public static func rotatePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 4, "rotate")
        var outValue = [Float](repeating: 0, count: 3)
        var outStdDev = [Float](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Float](repeating: 0, count: 12)
        var detail = rm_sections_error_detail()
        let code = rm_sections_rotate_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_principal_propagate`.
    public static func principalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 3, "principal")
        var outValue = [Double](repeating: 0, count: 3)
        var outStdDev = [Double](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Double](repeating: 0, count: 9)
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return Propagation(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

    /// Calls the C function `rm_sections_principal_f32_propagate`.
    public static func principalPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil) throws -> PropagationF32 {
        try checkPropagate((value.count, stdDev.count, corr?.count), inputs: 3, "principal")
        var outValue = [Float](repeating: 0, count: 3)
        var outStdDev = [Float](repeating: 0, count: 3)
        var outNote = [Int32](repeating: 0, count: 3)
        var outGrad = [Float](repeating: 0, count: 9)
        var detail = rm_sections_error_detail()
        let code = rm_sections_principal_f32_propagate(value, stdDev, corr, &outValue, &outStdDev,
            &outNote, &outGrad, &detail)
        try check(code, detail)
        return PropagationF32(value: outValue, stdDev: outStdDev, note: outNote, gradient: outGrad)
    }

}

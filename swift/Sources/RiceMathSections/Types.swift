// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.

import CRiceMathSections

/// A result of the C type `rm_sections_section`.
public struct Section: Sendable {
    public let area: Double
    public let cx: Double
    public let cy: Double
    public let ixx: Double
    public let iyy: Double
    public let ixy: Double
    public let polar: Double
    public let i1: Double
    public let i2: Double
    public let theta: Double
    public let rx: Double
    public let ry: Double
    public let r1: Double
    public let r2: Double
    public let cLeft: Double
    public let cRight: Double
    public let cBottom: Double
    public let cTop: Double
    public let zxBottom: Double
    public let zxTop: Double
    public let zyLeft: Double
    public let zyRight: Double
    public let zpx: Double
    public let zpy: Double

    init(_ c: rm_sections_section) {
        area = c.area
        cx = c.cx
        cy = c.cy
        ixx = c.ixx
        iyy = c.iyy
        ixy = c.ixy
        polar = c.polar
        i1 = c.i1
        i2 = c.i2
        theta = c.theta
        rx = c.rx
        ry = c.ry
        r1 = c.r1
        r2 = c.r2
        cLeft = c.c_left
        cRight = c.c_right
        cBottom = c.c_bottom
        cTop = c.c_top
        zxBottom = c.zx_bottom
        zxTop = c.zx_top
        zyLeft = c.zy_left
        zyRight = c.zy_right
        zpx = c.zpx
        zpy = c.zpy
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(area), Double(cx), Double(cy), Double(ixx), Double(iyy), Double(ixy), Double(polar), Double(i1), Double(i2), Double(theta), Double(rx), Double(ry), Double(r1), Double(r2), Double(cLeft), Double(cRight), Double(cBottom), Double(cTop), Double(zxBottom), Double(zxTop), Double(zyLeft), Double(zyRight), Double(zpx), Double(zpy)] }
}

/// A result of the C type `rm_sections_section_f32`.
public struct SectionF32: Sendable {
    public let area: Float
    public let cx: Float
    public let cy: Float
    public let ixx: Float
    public let iyy: Float
    public let ixy: Float
    public let polar: Float
    public let i1: Float
    public let i2: Float
    public let theta: Float
    public let rx: Float
    public let ry: Float
    public let r1: Float
    public let r2: Float
    public let cLeft: Float
    public let cRight: Float
    public let cBottom: Float
    public let cTop: Float
    public let zxBottom: Float
    public let zxTop: Float
    public let zyLeft: Float
    public let zyRight: Float
    public let zpx: Float
    public let zpy: Float

    init(_ c: rm_sections_section_f32) {
        area = c.area
        cx = c.cx
        cy = c.cy
        ixx = c.ixx
        iyy = c.iyy
        ixy = c.ixy
        polar = c.polar
        i1 = c.i1
        i2 = c.i2
        theta = c.theta
        rx = c.rx
        ry = c.ry
        r1 = c.r1
        r2 = c.r2
        cLeft = c.c_left
        cRight = c.c_right
        cBottom = c.c_bottom
        cTop = c.c_top
        zxBottom = c.zx_bottom
        zxTop = c.zx_top
        zyLeft = c.zy_left
        zyRight = c.zy_right
        zpx = c.zpx
        zpy = c.zpy
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(area), Double(cx), Double(cy), Double(ixx), Double(iyy), Double(ixy), Double(polar), Double(i1), Double(i2), Double(theta), Double(rx), Double(ry), Double(r1), Double(r2), Double(cLeft), Double(cRight), Double(cBottom), Double(cTop), Double(zxBottom), Double(zxTop), Double(zyLeft), Double(zyRight), Double(zpx), Double(zpy)] }
}

/// A result of the C type `rm_sections_plastic`.
public struct Plastic: Sendable {
    public let zpx: Double
    public let zpy: Double
    public let xPna: Double
    public let yPna: Double

    init(_ c: rm_sections_plastic) {
        zpx = c.zpx
        zpy = c.zpy
        xPna = c.x_pna
        yPna = c.y_pna
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(zpx), Double(zpy), Double(xPna), Double(yPna)] }
}

/// A result of the C type `rm_sections_plastic_f32`.
public struct PlasticF32: Sendable {
    public let zpx: Float
    public let zpy: Float
    public let xPna: Float
    public let yPna: Float

    init(_ c: rm_sections_plastic_f32) {
        zpx = c.zpx
        zpy = c.zpy
        xPna = c.x_pna
        yPna = c.y_pna
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(zpx), Double(zpy), Double(xPna), Double(yPna)] }
}

/// A result of the C type `rm_sections_shear_areas`.
public struct ShearAreas: Sendable {
    public let asy: Double
    public let asz: Double
    public let ky: Double
    public let kz: Double

    init(_ c: rm_sections_shear_areas) {
        asy = c.asy
        asz = c.asz
        ky = c.ky
        kz = c.kz
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(asy), Double(asz), Double(ky), Double(kz)] }
}

/// A result of the C type `rm_sections_shear_areas_f32`.
public struct ShearAreasF32: Sendable {
    public let asy: Float
    public let asz: Float
    public let ky: Float
    public let kz: Float

    init(_ c: rm_sections_shear_areas_f32) {
        asy = c.asy
        asz = c.asz
        ky = c.ky
        kz = c.kz
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(asy), Double(asz), Double(ky), Double(kz)] }
}

/// A result of the C type `rm_sections_moments`.
public struct Moments: Sendable {
    public let ixx: Double
    public let iyy: Double
    public let ixy: Double

    init(_ c: rm_sections_moments) {
        ixx = c.ixx
        iyy = c.iyy
        ixy = c.ixy
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(ixx), Double(iyy), Double(ixy)] }
}

/// A result of the C type `rm_sections_moments_f32`.
public struct MomentsF32: Sendable {
    public let ixx: Float
    public let iyy: Float
    public let ixy: Float

    init(_ c: rm_sections_moments_f32) {
        ixx = c.ixx
        iyy = c.iyy
        ixy = c.ixy
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(ixx), Double(iyy), Double(ixy)] }
}

/// A result of the C type `rm_sections_principal`.
public struct Principal: Sendable {
    public let i1: Double
    public let i2: Double
    public let theta: Double

    init(_ c: struct rm_sections_principal) {
        i1 = c.i1
        i2 = c.i2
        theta = c.theta
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(i1), Double(i2), Double(theta)] }
}

/// A result of the C type `rm_sections_principal_f32`.
public struct PrincipalF32: Sendable {
    public let i1: Float
    public let i2: Float
    public let theta: Float

    init(_ c: rm_sections_principal_f32) {
        i1 = c.i1
        i2 = c.i2
        theta = c.theta
    }

    /// All the fields, as `Double`, in the order of the C struct.
    public var fields: [Double] { [Double(i1), Double(i2), Double(theta)] }
}

/// A result of the C type `rm_sections_moments_u`.
public struct MomentsU: Sendable {
    public let ixx: MeasuredOut
    public let iyy: MeasuredOut
    public let ixy: MeasuredOut

    init(_ c: rm_sections_moments_u) {
        ixx = MeasuredOut(c.ixx)
        iyy = MeasuredOut(c.iyy)
        ixy = MeasuredOut(c.ixy)
    }
}

/// A result of the C type `rm_sections_moments_u_f32`.
public struct MomentsUF32: Sendable {
    public let ixx: MeasuredOutF32
    public let iyy: MeasuredOutF32
    public let ixy: MeasuredOutF32

    init(_ c: rm_sections_moments_u_f32) {
        ixx = MeasuredOutF32(c.ixx)
        iyy = MeasuredOutF32(c.iyy)
        ixy = MeasuredOutF32(c.ixy)
    }
}

/// A result of the C type `rm_sections_principal_uout`.
public struct PrincipalUout: Sendable {
    public let i1: MeasuredOut
    public let i2: MeasuredOut
    public let theta: MeasuredOut

    init(_ c: rm_sections_principal_uout) {
        i1 = MeasuredOut(c.i1)
        i2 = MeasuredOut(c.i2)
        theta = MeasuredOut(c.theta)
    }
}

/// A result of the C type `rm_sections_principal_uout_f32`.
public struct PrincipalUoutF32: Sendable {
    public let i1: MeasuredOutF32
    public let i2: MeasuredOutF32
    public let theta: MeasuredOutF32

    init(_ c: rm_sections_principal_uout_f32) {
        i1 = MeasuredOutF32(c.i1)
        i2 = MeasuredOutF32(c.i2)
        theta = MeasuredOutF32(c.theta)
    }
}


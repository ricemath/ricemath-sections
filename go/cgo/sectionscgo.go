//go:build cgo

package sectionscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sections_capi.a -ldl -lpthread -lm
#include "ricemath_sections.h"
// Empty buffers use a local sentinel: C rejects NULL even for zero count.
#define BRIDGE(T,S) \
static int32_t bridge##S(int op, const double *a, const void *xy, size_t n, const void *parts, double *out, rm_sections_error_detail *d) { \
 rm_sections_section##S s = {0}; rm_sections_plastic##S p = {0}; rm_sections_moments##S m = {0}; struct rm_sections_principal##S q = {0}; T j = 0; int32_t code; \
 T empty_xy = 0; rm_sections_part##S empty_part = {0}; \
 if (n == 0) { xy = &empty_xy; parts = &empty_part; } \
 switch(op) { \
 case 0: code = rm_sections_rectangle##S((T)a[0], (T)a[1], &s, d); break; \
 case 1: code = rm_sections_circle##S((T)a[0], &s, d); break; \
 case 2: code = rm_sections_hollow_circle##S((T)a[0], (T)a[1], &s, d); break; \
 case 3: code = rm_sections_hollow_rectangle##S((T)a[0], (T)a[1], (T)a[2], &s, d); break; \
 case 4: code = rm_sections_ellipse##S((T)a[0], (T)a[1], &s, d); break; \
 case 5: code = rm_sections_hollow_ellipse##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &s, d); break; \
 case 6: code = rm_sections_triangle##S((T)a[0], (T)a[1], (T)a[2], &s, d); break; \
 case 7: code = rm_sections_trapezoid##S((T)a[0], (T)a[1], (T)a[2], &s, d); break; \
 case 8: code = rm_sections_regular_polygon##S((uint32_t)n, (T)a[0], &s, d); break; \
 case 9: code = rm_sections_circular_sector##S((T)a[0], (T)a[1], &s, d); break; \
 case 10: code = rm_sections_circular_segment##S((T)a[0], (T)a[1], &s, d); break; \
 case 11: code = rm_sections_semicircle##S((T)a[0], &s, d); break; \
 case 12: code = rm_sections_i_shape##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], (T)a[4], (T)a[5], &s, d); break; \
 case 13: code = rm_sections_i_shape_symmetric##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &s, d); break; \
 case 14: code = rm_sections_channel##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &s, d); break; \
 case 15: code = rm_sections_tee##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &s, d); break; \
 case 16: code = rm_sections_angle##S((T)a[0], (T)a[1], (T)a[2], &s, d); break; \
 case 17: code = rm_sections_angle_equal##S((T)a[0], (T)a[1], &s, d); break; \
 case 18: code = rm_sections_z_shape##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &s, d); break; \
 case 19: code = rm_sections_polygon##S((const T *)xy, n, &s, d); break; \
 case 20: code = rm_sections_polygon_plastic##S((const T *)xy, n, &p, d); break; \
 case 21: code = rm_sections_composite##S((const rm_sections_part##S *)parts, n, &s, d); break; \
 case 22: code = rm_sections_torsion_circle##S((T)a[0], &j, d); break; \
 case 23: code = rm_sections_torsion_hollow_circle##S((T)a[0], (T)a[1], &j, d); break; \
 case 24: code = rm_sections_torsion_ellipse##S((T)a[0], (T)a[1], &j, d); break; \
 case 25: code = rm_sections_torsion_equilateral_triangle##S((T)a[0], &j, d); break; \
 case 26: code = rm_sections_torsion_rectangle##S((T)a[0], (T)a[1], &j, d); break; \
 case 27: code = rm_sections_torsion_thin_wall_closed##S((T)a[0], (const T *)xy, n, &j, d); break; \
 case 28: code = rm_sections_torsion_thin_wall_open_approx##S((const T *)xy, n, &j, d); break; \
 case 29: code = rm_sections_shift##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], (T)a[4], (T)a[5], &m, d); break; \
 case 30: code = rm_sections_rotate##S((T)a[0], (T)a[1], (T)a[2], (T)a[3], &m, d); break; \
 case 31: code = rm_sections_principal##S((T)a[0], (T)a[1], (T)a[2], &q, d); break; \
 default: return RM_SECTIONS_UNKNOWN_ERROR; \
 } \
 if (code) return code; \
 double values[24] = {s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy, s.polar, s.i1, s.i2, s.theta, s.rx, s.ry, s.r1, s.r2, s.c_left, s.c_right, s.c_bottom, s.c_top, s.zx_bottom, s.zx_top, s.zy_left, s.zy_right, s.zpx, s.zpy}; \
 for (int i=0; i<24; ++i) out[i]=values[i]; \
 if (op >= 22 && op <= 28) out[0]=j; \
 switch(op) { \
 case 20: out[0]=p.zpx; out[1]=p.zpy; out[2]=p.x_pna; out[3]=p.y_pna; break; \
 case 29: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break; \
 case 30: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break; \
 case 31: out[0]=q.i1; out[1]=q.i2; out[2]=q.theta; break; \
 default: break; \
 } \
 return 0; \
}
BRIDGE(double,)
BRIDGE(float,_f32)
*/
import "C"

import (
	"unsafe"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

// part is the C shape number, constructor arguments, and placement of one composite part.
type (
	part[T sections.Float] struct {
		Shape                 uint32
		Params                [6]T
		Dx, Dy, Angle, Weight T
	}
	// Part describes one double-precision composite part; shape numbers are those of the C header.
	Part = part[float64]
	// PartF32 describes one single-precision composite part.
	PartF32 = part[float32]
)

// run keeps all borrowed buffers alive for the synchronous C call. C retains no pointer.
func run[T sections.Float](op int, params []T, xy [][2]T, parts unsafe.Pointer, count int) ([24]T, error) {
	var a [6]C.double
	for i, v := range params {
		a[i] = C.double(v)
	}
	var ptr unsafe.Pointer
	if len(xy) > 0 {
		ptr = unsafe.Pointer(&xy[0])
		count = len(xy)
	}
	var out [24]C.double
	var d C.rm_sections_error_detail
	var code C.int32_t
	if unsafe.Sizeof(T(0)) == 4 {
		code = C.bridge_f32(C.int(op), &a[0], ptr, C.size_t(count), parts, &out[0], &d)
	} else {
		code = C.bridge(C.int(op), &a[0], ptr, C.size_t(count), parts, &out[0], &d)
	}
	var values [24]T
	if err := statusError(code, &d); err != nil {
		return values, err
	}
	for i, v := range out {
		values[i] = T(v)
	}
	return values, nil
}

func shapeCall[T sections.Float](op int, p ...T) (sections.Section[T], error) {
	v, e := run[T](op, p, nil, nil, 0)
	if e != nil {
		return sections.Section[T]{}, e
	}
	return section(v), nil
}

func scalarCall[T sections.Float](op int, xy [][2]T, p ...T) (T, error) {
	v, e := run(op, p, xy, nil, 0)
	return v[0], e
}

func plasticCall[T sections.Float](op int, xy [][2]T) (sections.Plastic[T], error) {
	v, e := run[T](op, nil, xy, nil, 0)
	return sections.Plastic[T]{Zpx: v[0], Zpy: v[1], XPna: v[2], YPna: v[3]}, e
}

func compositeCall[T sections.Float](op int, parts []part[T]) (sections.Section[T], error) {
	// Explicit C records avoid assuming that Go and C use the same padding.
	a := make([]C.rm_sections_part, len(parts))
	b := make([]C.rm_sections_part_f32, len(parts))
	for i, p := range parts {
		a[i].shape = C.uint32_t(p.Shape)
		b[i].shape = C.uint32_t(p.Shape)
		for j, x := range p.Params {
			a[i].params[j] = C.double(x)
			b[i].params[j] = C.float(x)
		}
		a[i].dx = C.double(p.Dx)
		a[i].dy = C.double(p.Dy)
		a[i].angle = C.double(p.Angle)
		a[i].weight = C.double(p.Weight)
		b[i].dx = C.float(p.Dx)
		b[i].dy = C.float(p.Dy)
		b[i].angle = C.float(p.Angle)
		b[i].weight = C.float(p.Weight)
	}
	var ptr unsafe.Pointer
	if len(parts) > 0 {
		if unsafe.Sizeof(T(0)) == 4 {
			ptr = unsafe.Pointer(&b[0])
		} else {
			ptr = unsafe.Pointer(&a[0])
		}
	}
	v, e := run[T](op, nil, nil, ptr, len(parts))
	if e != nil {
		return sections.Section[T]{}, e
	}
	return section(v), nil
}

// Rectangle calls the Rust rectangle calculation.
func Rectangle(width, height float64) (sections.Section[float64], error) {
	return shapeCall(0, width, height)
}

// RectangleF32 calls the Rust rectangle calculation in single precision.
func RectangleF32(width, height float32) (sections.Section[float32], error) {
	return shapeCall(0, width, height)
}

// Circle calls the Rust circle calculation.
func Circle(diameter float64) (sections.Section[float64], error) { return shapeCall(1, diameter) }

// CircleF32 calls the Rust circle calculation in single precision.
func CircleF32(diameter float32) (sections.Section[float32], error) { return shapeCall(1, diameter) }

// HollowCircle calls the Rust hollow_circle calculation.
func HollowCircle(diameter, thickness float64) (sections.Section[float64], error) {
	return shapeCall(2, diameter, thickness)
}

// HollowCircleF32 calls the Rust hollow_circle calculation in single precision.
func HollowCircleF32(diameter, thickness float32) (sections.Section[float32], error) {
	return shapeCall(2, diameter, thickness)
}

// HollowRectangle calls the Rust hollow_rectangle calculation.
func HollowRectangle(width, height, thickness float64) (sections.Section[float64], error) {
	return shapeCall(3, width, height, thickness)
}

// HollowRectangleF32 calls the Rust hollow_rectangle calculation in single precision.
func HollowRectangleF32(width, height, thickness float32) (sections.Section[float32], error) {
	return shapeCall(3, width, height, thickness)
}

// Ellipse calls the Rust ellipse calculation.
func Ellipse(width, height float64) (sections.Section[float64], error) {
	return shapeCall(4, width, height)
}

// EllipseF32 calls the Rust ellipse calculation in single precision.
func EllipseF32(width, height float32) (sections.Section[float32], error) {
	return shapeCall(4, width, height)
}

// HollowEllipse calls the Rust hollow_ellipse calculation.
func HollowEllipse(width, height, innerWidth, innerHeight float64) (sections.Section[float64], error) {
	return shapeCall(5, width, height, innerWidth, innerHeight)
}

// HollowEllipseF32 calls the Rust hollow_ellipse calculation in single precision.
func HollowEllipseF32(width, height, innerWidth, innerHeight float32) (sections.Section[float32], error) {
	return shapeCall(5, width, height, innerWidth, innerHeight)
}

// Triangle calls the Rust triangle calculation.
func Triangle(base, height, apexOffset float64) (sections.Section[float64], error) {
	return shapeCall(6, base, height, apexOffset)
}

// TriangleF32 calls the Rust triangle calculation in single precision.
func TriangleF32(base, height, apexOffset float32) (sections.Section[float32], error) {
	return shapeCall(6, base, height, apexOffset)
}

// Trapezoid calls the Rust trapezoid calculation.
func Trapezoid(bottomWidth, topWidth, height float64) (sections.Section[float64], error) {
	return shapeCall(7, bottomWidth, topWidth, height)
}

// TrapezoidF32 calls the Rust trapezoid calculation in single precision.
func TrapezoidF32(bottomWidth, topWidth, height float32) (sections.Section[float32], error) {
	return shapeCall(7, bottomWidth, topWidth, height)
}

// RegularPolygon calls the Rust regular_polygon calculation.
func RegularPolygon(sides uint32, circumradius float64) (sections.Section[float64], error) {
	v, e := run(8, []float64{circumradius}, nil, nil, int(sides))
	return section(v), e
}

// RegularPolygonF32 calls the Rust regular_polygon calculation in single precision.
func RegularPolygonF32(sides uint32, circumradius float32) (sections.Section[float32], error) {
	v, e := run(8, []float32{circumradius}, nil, nil, int(sides))
	return section(v), e
}

// CircularSector calls the Rust circular_sector calculation.
func CircularSector(radius, halfAngle float64) (sections.Section[float64], error) {
	return shapeCall(9, radius, halfAngle)
}

// CircularSectorF32 calls the Rust circular_sector calculation in single precision.
func CircularSectorF32(radius, halfAngle float32) (sections.Section[float32], error) {
	return shapeCall(9, radius, halfAngle)
}

// CircularSegment calls the Rust circular_segment calculation.
func CircularSegment(radius, halfAngle float64) (sections.Section[float64], error) {
	return shapeCall(10, radius, halfAngle)
}

// CircularSegmentF32 calls the Rust circular_segment calculation in single precision.
func CircularSegmentF32(radius, halfAngle float32) (sections.Section[float32], error) {
	return shapeCall(10, radius, halfAngle)
}

// Semicircle calls the Rust semicircle calculation.
func Semicircle(diameter float64) (sections.Section[float64], error) { return shapeCall(11, diameter) }

// SemicircleF32 calls the Rust semicircle calculation in single precision.
func SemicircleF32(diameter float32) (sections.Section[float32], error) {
	return shapeCall(11, diameter)
}

// IShape calls the Rust i_shape calculation.
func IShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness float64) (sections.Section[float64], error) {
	return shapeCall(12, depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)
}

// IShapeF32 calls the Rust i_shape calculation in single precision.
func IShapeF32(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness float32) (sections.Section[float32], error) {
	return shapeCall(12, depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)
}

// IShapeSymmetric calls the Rust i_shape_symmetric calculation.
func IShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness float64) (sections.Section[float64], error) {
	return shapeCall(13, depth, flangeWidth, flangeThickness, webThickness)
}

// IShapeSymmetricF32 calls the Rust i_shape_symmetric calculation in single precision.
func IShapeSymmetricF32(depth, flangeWidth, flangeThickness, webThickness float32) (sections.Section[float32], error) {
	return shapeCall(13, depth, flangeWidth, flangeThickness, webThickness)
}

// Channel calls the Rust channel calculation.
func Channel(depth, flangeWidth, flangeThickness, webThickness float64) (sections.Section[float64], error) {
	return shapeCall(14, depth, flangeWidth, flangeThickness, webThickness)
}

// ChannelF32 calls the Rust channel calculation in single precision.
func ChannelF32(depth, flangeWidth, flangeThickness, webThickness float32) (sections.Section[float32], error) {
	return shapeCall(14, depth, flangeWidth, flangeThickness, webThickness)
}

// Tee calls the Rust tee calculation.
func Tee(depth, flangeWidth, flangeThickness, webThickness float64) (sections.Section[float64], error) {
	return shapeCall(15, depth, flangeWidth, flangeThickness, webThickness)
}

// TeeF32 calls the Rust tee calculation in single precision.
func TeeF32(depth, flangeWidth, flangeThickness, webThickness float32) (sections.Section[float32], error) {
	return shapeCall(15, depth, flangeWidth, flangeThickness, webThickness)
}

// Angle calls the Rust angle calculation.
func Angle(legX, legY, thickness float64) (sections.Section[float64], error) {
	return shapeCall(16, legX, legY, thickness)
}

// AngleF32 calls the Rust angle calculation in single precision.
func AngleF32(legX, legY, thickness float32) (sections.Section[float32], error) {
	return shapeCall(16, legX, legY, thickness)
}

// AngleEqual calls the Rust angle_equal calculation.
func AngleEqual(leg, thickness float64) (sections.Section[float64], error) {
	return shapeCall(17, leg, thickness)
}

// AngleEqualF32 calls the Rust angle_equal calculation in single precision.
func AngleEqualF32(leg, thickness float32) (sections.Section[float32], error) {
	return shapeCall(17, leg, thickness)
}

// ZShape calls the Rust z_shape calculation.
func ZShape(depth, flangeWidth, flangeThickness, webThickness float64) (sections.Section[float64], error) {
	return shapeCall(18, depth, flangeWidth, flangeThickness, webThickness)
}

// ZShapeF32 calls the Rust z_shape calculation in single precision.
func ZShapeF32(depth, flangeWidth, flangeThickness, webThickness float32) (sections.Section[float32], error) {
	return shapeCall(18, depth, flangeWidth, flangeThickness, webThickness)
}

// Polygon calls the Rust polygon calculation.
func Polygon(vertices [][2]float64) (sections.Section[float64], error) {
	v, e := run[float64](19, nil, vertices, nil, 0)
	return section(v), e
}

// PolygonF32 calls the Rust polygon calculation in single precision.
func PolygonF32(vertices [][2]float32) (sections.Section[float32], error) {
	v, e := run[float32](19, nil, vertices, nil, 0)
	return section(v), e
}

// PolygonPlastic calls the Rust polygon_plastic calculation.
func PolygonPlastic(vertices [][2]float64) (sections.Plastic[float64], error) {
	return plasticCall(20, vertices)
}

// PolygonPlasticF32 calls the Rust polygon_plastic calculation in single precision.
func PolygonPlasticF32(vertices [][2]float32) (sections.Plastic[float32], error) {
	return plasticCall(20, vertices)
}

// Composite calls the Rust composite calculation.
func Composite(parts []Part) (sections.Section[float64], error) { return compositeCall(21, parts) }

// CompositeF32 calls the Rust composite calculation in single precision.
func CompositeF32(parts []PartF32) (sections.Section[float32], error) {
	return compositeCall(21, parts)
}

// TorsionCircle calls the Rust torsion_circle calculation.
func TorsionCircle(diameter float64) (float64, error) { return scalarCall(22, nil, diameter) }

// TorsionCircleF32 calls the Rust torsion_circle calculation in single precision.
func TorsionCircleF32(diameter float32) (float32, error) { return scalarCall(22, nil, diameter) }

// TorsionHollowCircle calls the Rust torsion_hollow_circle calculation.
func TorsionHollowCircle(diameter, thickness float64) (float64, error) {
	return scalarCall(23, nil, diameter, thickness)
}

// TorsionHollowCircleF32 calls the Rust torsion_hollow_circle calculation in single precision.
func TorsionHollowCircleF32(diameter, thickness float32) (float32, error) {
	return scalarCall(23, nil, diameter, thickness)
}

// TorsionEllipse calls the Rust torsion_ellipse calculation.
func TorsionEllipse(width, height float64) (float64, error) {
	return scalarCall(24, nil, width, height)
}

// TorsionEllipseF32 calls the Rust torsion_ellipse calculation in single precision.
func TorsionEllipseF32(width, height float32) (float32, error) {
	return scalarCall(24, nil, width, height)
}

// TorsionEquilateralTriangle calls the Rust torsion_equilateral_triangle calculation.
func TorsionEquilateralTriangle(side float64) (float64, error) { return scalarCall(25, nil, side) }

// TorsionEquilateralTriangleF32 calls the Rust torsion_equilateral_triangle calculation in single precision.
func TorsionEquilateralTriangleF32(side float32) (float32, error) { return scalarCall(25, nil, side) }

// TorsionRectangle calls the Rust torsion_rectangle calculation.
func TorsionRectangle(width, height float64) (float64, error) {
	return scalarCall(26, nil, width, height)
}

// TorsionRectangleF32 calls the Rust torsion_rectangle calculation in single precision.
func TorsionRectangleF32(width, height float32) (float32, error) {
	return scalarCall(26, nil, width, height)
}

// TorsionThinWallClosed calls the Rust torsion_thin_wall_closed calculation.
func TorsionThinWallClosed(enclosedArea float64, segments [][2]float64) (float64, error) {
	return scalarCall(27, segments, enclosedArea)
}

// TorsionThinWallClosedF32 calls the Rust torsion_thin_wall_closed calculation in single precision.
func TorsionThinWallClosedF32(enclosedArea float32, segments [][2]float32) (float32, error) {
	return scalarCall(27, segments, enclosedArea)
}

// TorsionThinWallOpenApprox calls the Rust torsion_thin_wall_open_approx calculation.
func TorsionThinWallOpenApprox(segments [][2]float64) (float64, error) {
	return scalarCall[float64](28, segments)
}

// TorsionThinWallOpenApproxF32 calls the Rust torsion_thin_wall_open_approx calculation in single precision.
func TorsionThinWallOpenApproxF32(segments [][2]float32) (float32, error) {
	return scalarCall[float32](28, segments)
}

// Shift calls the Rust shift calculation.
func Shift(m sections.Moments[float64], area, dx, dy float64) (sections.Moments[float64], error) {
	v, e := run[float64](29, []float64{m.Ixx, m.Iyy, m.Ixy, area, dx, dy}, nil, nil, 0)
	return sections.Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// ShiftF32 calls the Rust shift calculation in single precision.
func ShiftF32(m sections.Moments[float32], area, dx, dy float32) (sections.Moments[float32], error) {
	v, e := run[float32](29, []float32{m.Ixx, m.Iyy, m.Ixy, area, dx, dy}, nil, nil, 0)
	return sections.Moments[float32]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// Rotate calls the Rust rotate calculation.
func Rotate(m sections.Moments[float64], angle float64) (sections.Moments[float64], error) {
	v, e := run[float64](30, []float64{m.Ixx, m.Iyy, m.Ixy, angle}, nil, nil, 0)
	return sections.Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// RotateF32 calls the Rust rotate calculation in single precision.
func RotateF32(m sections.Moments[float32], angle float32) (sections.Moments[float32], error) {
	v, e := run[float32](30, []float32{m.Ixx, m.Iyy, m.Ixy, angle}, nil, nil, 0)
	return sections.Moments[float32]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// PrincipalOf calls the Rust principal calculation.
func PrincipalOf(m sections.Moments[float64]) (sections.Principal[float64], error) {
	v, e := run[float64](31, []float64{m.Ixx, m.Iyy, m.Ixy}, nil, nil, 0)
	return sections.Principal[float64]{I1: v[0], I2: v[1], Theta: v[2]}, e
}

// PrincipalOfF32 calls the Rust principal calculation in single precision.
func PrincipalOfF32(m sections.Moments[float32]) (sections.Principal[float32], error) {
	v, e := run[float32](31, []float32{m.Ixx, m.Iyy, m.Ixy}, nil, nil, 0)
	return sections.Principal[float32]{I1: v[0], I2: v[1], Theta: v[2]}, e
}

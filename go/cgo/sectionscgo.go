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

	s "github.com/ricemath/ricemath-sections-rust/go"
)

// part is the C shape number, constructor arguments, and placement of one composite part.
type (
	part[T s.Float] struct {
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
func run[T s.Float](op int, params []T, xy [][2]T, parts unsafe.Pointer, count int) ([24]T, error) {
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

func sec[T s.Float](op int, p ...T) (s.Section[T], error) {
	v, e := run[T](op, p, nil, nil, 0)
	if e != nil {
		return s.Section[T]{}, e
	}
	return section(v), nil
}

func val[T s.Float](op int, xy [][2]T, p ...T) (T, error) {
	v, e := run(op, p, xy, nil, 0)
	return v[0], e
}

func plasticCall[T s.Float](op int, xy [][2]T) (s.Plastic[T], error) {
	v, e := run[T](op, nil, xy, nil, 0)
	return s.Plastic[T]{Zpx: v[0], Zpy: v[1], XPna: v[2], YPna: v[3]}, e
}

func compositeCall[T s.Float](op int, parts []part[T]) (s.Section[T], error) {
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
		return s.Section[T]{}, e
	}
	return section(v), nil
}

// Rectangle calls Rust rectangle.
func Rectangle(w, h float64) (s.Section[float64], error) { return sec(0, w, h) }

// RectangleF32 calls Rust rectangle with float32 inputs.
func RectangleF32(w, h float32) (s.Section[float32], error) { return sec(0, w, h) }

// Circle calls Rust circle.
func Circle(d float64) (s.Section[float64], error) { return sec(1, d) }

// CircleF32 calls Rust circle with float32 inputs.
func CircleF32(d float32) (s.Section[float32], error) { return sec(1, d) }

// HollowCircle calls Rust hollow_circle.
func HollowCircle(d, t float64) (s.Section[float64], error) { return sec(2, d, t) }

// HollowCircleF32 calls Rust hollow_circle with float32 inputs.
func HollowCircleF32(d, t float32) (s.Section[float32], error) { return sec(2, d, t) }

// HollowRectangle calls Rust hollow_rectangle.
func HollowRectangle(w, h, t float64) (s.Section[float64], error) { return sec(3, w, h, t) }

// HollowRectangleF32 calls Rust hollow_rectangle with float32 inputs.
func HollowRectangleF32(w, h, t float32) (s.Section[float32], error) { return sec(3, w, h, t) }

// Ellipse calls Rust ellipse.
func Ellipse(w, h float64) (s.Section[float64], error) { return sec(4, w, h) }

// EllipseF32 calls Rust ellipse with float32 inputs.
func EllipseF32(w, h float32) (s.Section[float32], error) { return sec(4, w, h) }

// HollowEllipse calls Rust hollow_ellipse.
func HollowEllipse(w, h, wi, hi float64) (s.Section[float64], error) { return sec(5, w, h, wi, hi) }

// HollowEllipseF32 calls Rust hollow_ellipse with float32 inputs.
func HollowEllipseF32(w, h, wi, hi float32) (s.Section[float32], error) { return sec(5, w, h, wi, hi) }

// Triangle calls Rust triangle.
func Triangle(b, h, a float64) (s.Section[float64], error) { return sec(6, b, h, a) }

// TriangleF32 calls Rust triangle with float32 inputs.
func TriangleF32(b, h, a float32) (s.Section[float32], error) { return sec(6, b, h, a) }

// Trapezoid calls Rust trapezoid.
func Trapezoid(wb, wt, h float64) (s.Section[float64], error) { return sec(7, wb, wt, h) }

// TrapezoidF32 calls Rust trapezoid with float32 inputs.
func TrapezoidF32(wb, wt, h float32) (s.Section[float32], error) { return sec(7, wb, wt, h) }

// RegularPolygon calls Rust regular_polygon.
func RegularPolygon(n uint32, r float64) (s.Section[float64], error) {
	v, e := run(8, []float64{r}, nil, nil, int(n))
	return section(v), e
}

// RegularPolygonF32 calls Rust regular_polygon with float32 inputs.
func RegularPolygonF32(n uint32, r float32) (s.Section[float32], error) {
	v, e := run(8, []float32{r}, nil, nil, int(n))
	return section(v), e
}

// CircularSector calls Rust circular_sector.
func CircularSector(r, a float64) (s.Section[float64], error) { return sec(9, r, a) }

// CircularSectorF32 calls Rust circular_sector with float32 inputs.
func CircularSectorF32(r, a float32) (s.Section[float32], error) { return sec(9, r, a) }

// CircularSegment calls Rust circular_segment.
func CircularSegment(r, a float64) (s.Section[float64], error) { return sec(10, r, a) }

// CircularSegmentF32 calls Rust circular_segment with float32 inputs.
func CircularSegmentF32(r, a float32) (s.Section[float32], error) { return sec(10, r, a) }

// Semicircle calls Rust semicircle.
func Semicircle(d float64) (s.Section[float64], error) { return sec(11, d) }

// SemicircleF32 calls Rust semicircle with float32 inputs.
func SemicircleF32(d float32) (s.Section[float32], error) { return sec(11, d) }

// IShape calls Rust i_shape.
func IShape(d, wt, tt, wb, tb, tw float64) (s.Section[float64], error) {
	return sec(12, d, wt, tt, wb, tb, tw)
}

// IShapeF32 calls Rust i_shape with float32 inputs.
func IShapeF32(d, wt, tt, wb, tb, tw float32) (s.Section[float32], error) {
	return sec(12, d, wt, tt, wb, tb, tw)
}

// IShapeSymmetric calls Rust i_shape_symmetric.
func IShapeSymmetric(d, w, tf, tw float64) (s.Section[float64], error) { return sec(13, d, w, tf, tw) }

// IShapeSymmetricF32 calls Rust i_shape_symmetric with float32 inputs.
func IShapeSymmetricF32(d, w, tf, tw float32) (s.Section[float32], error) {
	return sec(13, d, w, tf, tw)
}

// Channel calls Rust channel.
func Channel(d, w, tf, tw float64) (s.Section[float64], error) { return sec(14, d, w, tf, tw) }

// ChannelF32 calls Rust channel with float32 inputs.
func ChannelF32(d, w, tf, tw float32) (s.Section[float32], error) { return sec(14, d, w, tf, tw) }

// Tee calls Rust tee.
func Tee(d, w, tf, tw float64) (s.Section[float64], error) { return sec(15, d, w, tf, tw) }

// TeeF32 calls Rust tee with float32 inputs.
func TeeF32(d, w, tf, tw float32) (s.Section[float32], error) { return sec(15, d, w, tf, tw) }

// Angle calls Rust angle.
func Angle(x, y, t float64) (s.Section[float64], error) { return sec(16, x, y, t) }

// AngleF32 calls Rust angle with float32 inputs.
func AngleF32(x, y, t float32) (s.Section[float32], error) { return sec(16, x, y, t) }

// AngleEqual calls Rust angle_equal.
func AngleEqual(l, t float64) (s.Section[float64], error) { return sec(17, l, t) }

// AngleEqualF32 calls Rust angle_equal with float32 inputs.
func AngleEqualF32(l, t float32) (s.Section[float32], error) { return sec(17, l, t) }

// ZShape calls Rust z_shape.
func ZShape(d, w, tf, tw float64) (s.Section[float64], error) { return sec(18, d, w, tf, tw) }

// ZShapeF32 calls Rust z_shape with float32 inputs.
func ZShapeF32(d, w, tf, tw float32) (s.Section[float32], error) { return sec(18, d, w, tf, tw) }

// Polygon calls Rust polygon.
func Polygon(v [][2]float64) (s.Section[float64], error) {
	out, e := run[float64](19, nil, v, nil, 0)
	return section(out), e
}

// PolygonF32 calls Rust polygon with float32 inputs.
func PolygonF32(v [][2]float32) (s.Section[float32], error) {
	out, e := run[float32](19, nil, v, nil, 0)
	return section(out), e
}

// PolygonPlastic calls Rust polygon_plastic.
func PolygonPlastic(v [][2]float64) (s.Plastic[float64], error) { return plasticCall(20, v) }

// PolygonPlasticF32 calls Rust polygon_plastic with float32 inputs.
func PolygonPlasticF32(v [][2]float32) (s.Plastic[float32], error) { return plasticCall(20, v) }

// Composite calls Rust composite.
func Composite(parts []Part) (s.Section[float64], error) { return compositeCall(21, parts) }

// CompositeF32 calls Rust composite with float32 inputs.
func CompositeF32(parts []PartF32) (s.Section[float32], error) { return compositeCall(21, parts) }

// TorsionCircle calls Rust torsion_circle.
func TorsionCircle(d float64) (float64, error) { return val(22, nil, d) }

// TorsionCircleF32 calls Rust torsion_circle with float32 inputs.
func TorsionCircleF32(d float32) (float32, error) { return val(22, nil, d) }

// TorsionHollowCircle calls Rust torsion_hollow_circle.
func TorsionHollowCircle(d, t float64) (float64, error) { return val(23, nil, d, t) }

// TorsionHollowCircleF32 calls Rust torsion_hollow_circle with float32 inputs.
func TorsionHollowCircleF32(d, t float32) (float32, error) { return val(23, nil, d, t) }

// TorsionEllipse calls Rust torsion_ellipse.
func TorsionEllipse(w, h float64) (float64, error) { return val(24, nil, w, h) }

// TorsionEllipseF32 calls Rust torsion_ellipse with float32 inputs.
func TorsionEllipseF32(w, h float32) (float32, error) { return val(24, nil, w, h) }

// TorsionEquilateralTriangle calls Rust torsion_equilateral_triangle.
func TorsionEquilateralTriangle(a float64) (float64, error) { return val(25, nil, a) }

// TorsionEquilateralTriangleF32 calls Rust torsion_equilateral_triangle with float32 inputs.
func TorsionEquilateralTriangleF32(a float32) (float32, error) { return val(25, nil, a) }

// TorsionRectangle calls Rust torsion_rectangle.
func TorsionRectangle(w, h float64) (float64, error) { return val(26, nil, w, h) }

// TorsionRectangleF32 calls Rust torsion_rectangle with float32 inputs.
func TorsionRectangleF32(w, h float32) (float32, error) { return val(26, nil, w, h) }

// TorsionThinWallClosed calls Rust torsion_thin_wall_closed.
func TorsionThinWallClosed(a float64, v [][2]float64) (float64, error) { return val(27, v, a) }

// TorsionThinWallClosedF32 calls Rust torsion_thin_wall_closed with float32 inputs.
func TorsionThinWallClosedF32(a float32, v [][2]float32) (float32, error) { return val(27, v, a) }

// TorsionThinWallOpenApprox calls Rust torsion_thin_wall_open_approx.
func TorsionThinWallOpenApprox(v [][2]float64) (float64, error) { return val[float64](28, v) }

// TorsionThinWallOpenApproxF32 calls Rust torsion_thin_wall_open_approx with float32 inputs.
func TorsionThinWallOpenApproxF32(v [][2]float32) (float32, error) { return val[float32](28, v) }

// Shift calls Rust shift.
func Shift(m s.Moments[float64], area, dx, dy float64) (s.Moments[float64], error) {
	v, e := run[float64](29, []float64{m.Ixx, m.Iyy, m.Ixy, area, dx, dy}, nil, nil, 0)
	return s.Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// ShiftF32 calls Rust shift with float32 inputs.
func ShiftF32(m s.Moments[float32], area, dx, dy float32) (s.Moments[float32], error) {
	v, e := run[float32](29, []float32{m.Ixx, m.Iyy, m.Ixy, area, dx, dy}, nil, nil, 0)
	return s.Moments[float32]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// Rotate calls Rust rotate.
func Rotate(m s.Moments[float64], angle float64) (s.Moments[float64], error) {
	v, e := run[float64](30, []float64{m.Ixx, m.Iyy, m.Ixy, angle}, nil, nil, 0)
	return s.Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// RotateF32 calls Rust rotate with float32 inputs.
func RotateF32(m s.Moments[float32], angle float32) (s.Moments[float32], error) {
	v, e := run[float32](30, []float32{m.Ixx, m.Iyy, m.Ixy, angle}, nil, nil, 0)
	return s.Moments[float32]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// PrincipalOf calls Rust principal.
func PrincipalOf(m s.Moments[float64]) (s.Principal[float64], error) {
	v, e := run[float64](31, []float64{m.Ixx, m.Iyy, m.Ixy}, nil, nil, 0)
	return s.Principal[float64]{I1: v[0], I2: v[1], Theta: v[2]}, e
}

// PrincipalOfF32 calls Rust principal with float32 inputs.
func PrincipalOfF32(m s.Moments[float32]) (s.Principal[float32], error) {
	v, e := run[float32](31, []float32{m.Ixx, m.Iyy, m.Ixy}, nil, nil, 0)
	return s.Principal[float32]{I1: v[0], I2: v[1], Theta: v[2]}, e
}

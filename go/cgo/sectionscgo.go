//go:build cgo

package sectionscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sections_capi.a -ldl -lpthread -lm
#include "ricemath_sections.h"
static int32_t bridge(int op, const double *a, const void *xy, size_t n, const void *parts, double *out, rm_sections_error_detail *d) {
 rm_sections_section s = {0}; rm_sections_plastic p = {0}; rm_sections_moments m = {0}; struct rm_sections_principal q = {0}; double j = 0; int32_t code;
 switch(op) {
 case 0: code = rm_sections_rectangle((double)a[0], (double)a[1], &s, d); break;
 case 1: code = rm_sections_circle((double)a[0], &s, d); break;
 case 2: code = rm_sections_hollow_circle((double)a[0], (double)a[1], &s, d); break;
 case 3: code = rm_sections_hollow_rectangle((double)a[0], (double)a[1], (double)a[2], &s, d); break;
 case 4: code = rm_sections_ellipse((double)a[0], (double)a[1], &s, d); break;
 case 5: code = rm_sections_hollow_ellipse((double)a[0], (double)a[1], (double)a[2], (double)a[3], &s, d); break;
 case 6: code = rm_sections_triangle((double)a[0], (double)a[1], (double)a[2], &s, d); break;
 case 7: code = rm_sections_trapezoid((double)a[0], (double)a[1], (double)a[2], &s, d); break;
 case 8: code = rm_sections_regular_polygon((uint32_t)a[0], (double)a[1], &s, d); break;
 case 9: code = rm_sections_circular_sector((double)a[0], (double)a[1], &s, d); break;
 case 10: code = rm_sections_circular_segment((double)a[0], (double)a[1], &s, d); break;
 case 11: code = rm_sections_semicircle((double)a[0], &s, d); break;
 case 12: code = rm_sections_i_shape((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &s, d); break;
 case 13: code = rm_sections_i_shape_symmetric((double)a[0], (double)a[1], (double)a[2], (double)a[3], &s, d); break;
 case 14: code = rm_sections_channel((double)a[0], (double)a[1], (double)a[2], (double)a[3], &s, d); break;
 case 15: code = rm_sections_tee((double)a[0], (double)a[1], (double)a[2], (double)a[3], &s, d); break;
 case 16: code = rm_sections_angle((double)a[0], (double)a[1], (double)a[2], &s, d); break;
 case 17: code = rm_sections_angle_equal((double)a[0], (double)a[1], &s, d); break;
 case 18: code = rm_sections_z_shape((double)a[0], (double)a[1], (double)a[2], (double)a[3], &s, d); break;
 case 19: code = rm_sections_polygon((const double *)xy, n, &s, d); break;
 case 20: code = rm_sections_polygon_plastic((const double *)xy, n, &p, d); break;
 case 21: code = rm_sections_composite((const rm_sections_part *)parts, n, &s, d); break;
 case 22: code = rm_sections_torsion_circle((double)a[0], &j, d); break;
 case 23: code = rm_sections_torsion_hollow_circle((double)a[0], (double)a[1], &j, d); break;
 case 24: code = rm_sections_torsion_ellipse((double)a[0], (double)a[1], &j, d); break;
 case 25: code = rm_sections_torsion_equilateral_triangle((double)a[0], &j, d); break;
 case 26: code = rm_sections_torsion_rectangle((double)a[0], (double)a[1], &j, d); break;
 case 27: code = rm_sections_torsion_thin_wall_closed((double)a[0], (const double *)xy, n, &j, d); break;
 case 28: code = rm_sections_torsion_thin_wall_open_approx((const double *)xy, n, &j, d); break;
 case 29: code = rm_sections_shift((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &m, d); break;
 case 30: code = rm_sections_rotate((double)a[0], (double)a[1], (double)a[2], (double)a[3], &m, d); break;
 case 31: code = rm_sections_principal((double)a[0], (double)a[1], (double)a[2], &q, d); break;
 default: return RM_SECTIONS_UNKNOWN_ERROR;
 }
 if (code) return code;
 double values[24] = {s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy, s.polar, s.i1, s.i2, s.theta, s.rx, s.ry, s.r1, s.r2, s.c_left, s.c_right, s.c_bottom, s.c_top, s.zx_bottom, s.zx_top, s.zy_left, s.zy_right, s.zpx, s.zpy};
 for (int i=0; i<24; ++i) out[i]=values[i];
 switch(op) {
 case 20: out[0]=p.zpx; out[1]=p.zpy; out[2]=p.x_pna; out[3]=p.y_pna; break;
 case 22: out[0]=j; break;
 case 23: out[0]=j; break;
 case 24: out[0]=j; break;
 case 25: out[0]=j; break;
 case 26: out[0]=j; break;
 case 27: out[0]=j; break;
 case 28: out[0]=j; break;
 case 29: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break;
 case 30: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break;
 case 31: out[0]=q.i1; out[1]=q.i2; out[2]=q.theta; break;
 default: break;
 }
 return 0;
}
static int32_t bridge_f32(int op, const double *a, const void *xy, size_t n, const void *parts, double *out, rm_sections_error_detail *d) {
 rm_sections_section_f32 s = {0}; rm_sections_plastic_f32 p = {0}; rm_sections_moments_f32 m = {0}; struct rm_sections_principal_f32 q = {0}; float j = 0; int32_t code;
 switch(op) {
 case 0: code = rm_sections_rectangle_f32((float)a[0], (float)a[1], &s, d); break;
 case 1: code = rm_sections_circle_f32((float)a[0], &s, d); break;
 case 2: code = rm_sections_hollow_circle_f32((float)a[0], (float)a[1], &s, d); break;
 case 3: code = rm_sections_hollow_rectangle_f32((float)a[0], (float)a[1], (float)a[2], &s, d); break;
 case 4: code = rm_sections_ellipse_f32((float)a[0], (float)a[1], &s, d); break;
 case 5: code = rm_sections_hollow_ellipse_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &s, d); break;
 case 6: code = rm_sections_triangle_f32((float)a[0], (float)a[1], (float)a[2], &s, d); break;
 case 7: code = rm_sections_trapezoid_f32((float)a[0], (float)a[1], (float)a[2], &s, d); break;
 case 8: code = rm_sections_regular_polygon_f32((uint32_t)a[0], (float)a[1], &s, d); break;
 case 9: code = rm_sections_circular_sector_f32((float)a[0], (float)a[1], &s, d); break;
 case 10: code = rm_sections_circular_segment_f32((float)a[0], (float)a[1], &s, d); break;
 case 11: code = rm_sections_semicircle_f32((float)a[0], &s, d); break;
 case 12: code = rm_sections_i_shape_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &s, d); break;
 case 13: code = rm_sections_i_shape_symmetric_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &s, d); break;
 case 14: code = rm_sections_channel_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &s, d); break;
 case 15: code = rm_sections_tee_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &s, d); break;
 case 16: code = rm_sections_angle_f32((float)a[0], (float)a[1], (float)a[2], &s, d); break;
 case 17: code = rm_sections_angle_equal_f32((float)a[0], (float)a[1], &s, d); break;
 case 18: code = rm_sections_z_shape_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &s, d); break;
 case 19: code = rm_sections_polygon_f32((const float *)xy, n, &s, d); break;
 case 20: code = rm_sections_polygon_plastic_f32((const float *)xy, n, &p, d); break;
 case 21: code = rm_sections_composite_f32((const rm_sections_part_f32 *)parts, n, &s, d); break;
 case 22: code = rm_sections_torsion_circle_f32((float)a[0], &j, d); break;
 case 23: code = rm_sections_torsion_hollow_circle_f32((float)a[0], (float)a[1], &j, d); break;
 case 24: code = rm_sections_torsion_ellipse_f32((float)a[0], (float)a[1], &j, d); break;
 case 25: code = rm_sections_torsion_equilateral_triangle_f32((float)a[0], &j, d); break;
 case 26: code = rm_sections_torsion_rectangle_f32((float)a[0], (float)a[1], &j, d); break;
 case 27: code = rm_sections_torsion_thin_wall_closed_f32((float)a[0], (const float *)xy, n, &j, d); break;
 case 28: code = rm_sections_torsion_thin_wall_open_approx_f32((const float *)xy, n, &j, d); break;
 case 29: code = rm_sections_shift_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &m, d); break;
 case 30: code = rm_sections_rotate_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &m, d); break;
 case 31: code = rm_sections_principal_f32((float)a[0], (float)a[1], (float)a[2], &q, d); break;
 default: return RM_SECTIONS_UNKNOWN_ERROR;
 }
 if (code) return code;
 double values[24] = {s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy, s.polar, s.i1, s.i2, s.theta, s.rx, s.ry, s.r1, s.r2, s.c_left, s.c_right, s.c_bottom, s.c_top, s.zx_bottom, s.zx_top, s.zy_left, s.zy_right, s.zpx, s.zpy};
 for (int i=0; i<24; ++i) out[i]=values[i];
 switch(op) {
 case 20: out[0]=p.zpx; out[1]=p.zpy; out[2]=p.x_pna; out[3]=p.y_pna; break;
 case 22: out[0]=j; break;
 case 23: out[0]=j; break;
 case 24: out[0]=j; break;
 case 25: out[0]=j; break;
 case 26: out[0]=j; break;
 case 27: out[0]=j; break;
 case 28: out[0]=j; break;
 case 29: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break;
 case 30: out[0]=m.ixx; out[1]=m.iyy; out[2]=m.ixy; break;
 case 31: out[0]=q.i1; out[1]=q.i2; out[2]=q.theta; break;
 default: break;
 }
 return 0;
}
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

func sectionCall[T sections.Float](op int, p []T, xy [][2]T) (sections.Section[T], error) {
	v, e := run(op, p, xy, nil, 0)
	if e != nil {
		return sections.Section[T]{}, e
	}
	return section(v), nil
}

func scalarCall[T sections.Float](op int, p []T, xy [][2]T) (T, error) {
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
func Rectangle(width float64, height float64) (sections.Section[float64], error) {
	return sectionCall[float64](0, []float64{width, height}, nil)
}

// RectangleF32 calls the Rust rectangle calculation in single precision.
func RectangleF32(width float32, height float32) (sections.Section[float32], error) {
	return sectionCall[float32](0, []float32{width, height}, nil)
}

// Circle calls the Rust circle calculation.
func Circle(diameter float64) (sections.Section[float64], error) {
	return sectionCall[float64](1, []float64{diameter}, nil)
}

// CircleF32 calls the Rust circle calculation in single precision.
func CircleF32(diameter float32) (sections.Section[float32], error) {
	return sectionCall[float32](1, []float32{diameter}, nil)
}

// HollowCircle calls the Rust hollow_circle calculation.
func HollowCircle(diameter float64, thickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](2, []float64{diameter, thickness}, nil)
}

// HollowCircleF32 calls the Rust hollow_circle calculation in single precision.
func HollowCircleF32(diameter float32, thickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](2, []float32{diameter, thickness}, nil)
}

// HollowRectangle calls the Rust hollow_rectangle calculation.
func HollowRectangle(width float64, height float64, thickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](3, []float64{width, height, thickness}, nil)
}

// HollowRectangleF32 calls the Rust hollow_rectangle calculation in single precision.
func HollowRectangleF32(width float32, height float32, thickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](3, []float32{width, height, thickness}, nil)
}

// Ellipse calls the Rust ellipse calculation.
func Ellipse(width float64, height float64) (sections.Section[float64], error) {
	return sectionCall[float64](4, []float64{width, height}, nil)
}

// EllipseF32 calls the Rust ellipse calculation in single precision.
func EllipseF32(width float32, height float32) (sections.Section[float32], error) {
	return sectionCall[float32](4, []float32{width, height}, nil)
}

// HollowEllipse calls the Rust hollow_ellipse calculation.
func HollowEllipse(width float64, height float64, innerWidth float64, innerHeight float64) (sections.Section[float64], error) {
	return sectionCall[float64](5, []float64{width, height, innerWidth, innerHeight}, nil)
}

// HollowEllipseF32 calls the Rust hollow_ellipse calculation in single precision.
func HollowEllipseF32(width float32, height float32, innerWidth float32, innerHeight float32) (sections.Section[float32], error) {
	return sectionCall[float32](5, []float32{width, height, innerWidth, innerHeight}, nil)
}

// Triangle calls the Rust triangle calculation.
func Triangle(base float64, height float64, apexOffset float64) (sections.Section[float64], error) {
	return sectionCall[float64](6, []float64{base, height, apexOffset}, nil)
}

// TriangleF32 calls the Rust triangle calculation in single precision.
func TriangleF32(base float32, height float32, apexOffset float32) (sections.Section[float32], error) {
	return sectionCall[float32](6, []float32{base, height, apexOffset}, nil)
}

// Trapezoid calls the Rust trapezoid calculation.
func Trapezoid(bottomWidth float64, topWidth float64, height float64) (sections.Section[float64], error) {
	return sectionCall[float64](7, []float64{bottomWidth, topWidth, height}, nil)
}

// TrapezoidF32 calls the Rust trapezoid calculation in single precision.
func TrapezoidF32(bottomWidth float32, topWidth float32, height float32) (sections.Section[float32], error) {
	return sectionCall[float32](7, []float32{bottomWidth, topWidth, height}, nil)
}

// RegularPolygon calls the Rust regular_polygon calculation.
func RegularPolygon(sides uint32, circumradius float64) (sections.Section[float64], error) {
	return sectionCall[float64](8, []float64{float64(sides), circumradius}, nil)
}

// RegularPolygonF32 calls the Rust regular_polygon calculation in single precision.
func RegularPolygonF32(sides uint32, circumradius float32) (sections.Section[float32], error) {
	return sectionCall[float32](8, []float32{float32(sides), circumradius}, nil)
}

// CircularSector calls the Rust circular_sector calculation.
func CircularSector(radius float64, halfAngle float64) (sections.Section[float64], error) {
	return sectionCall[float64](9, []float64{radius, halfAngle}, nil)
}

// CircularSectorF32 calls the Rust circular_sector calculation in single precision.
func CircularSectorF32(radius float32, halfAngle float32) (sections.Section[float32], error) {
	return sectionCall[float32](9, []float32{radius, halfAngle}, nil)
}

// CircularSegment calls the Rust circular_segment calculation.
func CircularSegment(radius float64, halfAngle float64) (sections.Section[float64], error) {
	return sectionCall[float64](10, []float64{radius, halfAngle}, nil)
}

// CircularSegmentF32 calls the Rust circular_segment calculation in single precision.
func CircularSegmentF32(radius float32, halfAngle float32) (sections.Section[float32], error) {
	return sectionCall[float32](10, []float32{radius, halfAngle}, nil)
}

// Semicircle calls the Rust semicircle calculation.
func Semicircle(diameter float64) (sections.Section[float64], error) {
	return sectionCall[float64](11, []float64{diameter}, nil)
}

// SemicircleF32 calls the Rust semicircle calculation in single precision.
func SemicircleF32(diameter float32) (sections.Section[float32], error) {
	return sectionCall[float32](11, []float32{diameter}, nil)
}

// IShape calls the Rust i_shape calculation.
func IShape(depth float64, topWidth float64, topThickness float64, bottomWidth float64, bottomThickness float64, webThickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](12, []float64{depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness}, nil)
}

// IShapeF32 calls the Rust i_shape calculation in single precision.
func IShapeF32(depth float32, topWidth float32, topThickness float32, bottomWidth float32, bottomThickness float32, webThickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](12, []float32{depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness}, nil)
}

// IShapeSymmetric calls the Rust i_shape_symmetric calculation.
func IShapeSymmetric(depth float64, flangeWidth float64, flangeThickness float64, webThickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](13, []float64{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// IShapeSymmetricF32 calls the Rust i_shape_symmetric calculation in single precision.
func IShapeSymmetricF32(depth float32, flangeWidth float32, flangeThickness float32, webThickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](13, []float32{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// Channel calls the Rust channel calculation.
func Channel(depth float64, flangeWidth float64, flangeThickness float64, webThickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](14, []float64{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// ChannelF32 calls the Rust channel calculation in single precision.
func ChannelF32(depth float32, flangeWidth float32, flangeThickness float32, webThickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](14, []float32{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// Tee calls the Rust tee calculation.
func Tee(depth float64, flangeWidth float64, flangeThickness float64, webThickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](15, []float64{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// TeeF32 calls the Rust tee calculation in single precision.
func TeeF32(depth float32, flangeWidth float32, flangeThickness float32, webThickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](15, []float32{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// Angle calls the Rust angle calculation.
func Angle(legX float64, legY float64, thickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](16, []float64{legX, legY, thickness}, nil)
}

// AngleF32 calls the Rust angle calculation in single precision.
func AngleF32(legX float32, legY float32, thickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](16, []float32{legX, legY, thickness}, nil)
}

// AngleEqual calls the Rust angle_equal calculation.
func AngleEqual(leg float64, thickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](17, []float64{leg, thickness}, nil)
}

// AngleEqualF32 calls the Rust angle_equal calculation in single precision.
func AngleEqualF32(leg float32, thickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](17, []float32{leg, thickness}, nil)
}

// ZShape calls the Rust z_shape calculation.
func ZShape(depth float64, flangeWidth float64, flangeThickness float64, webThickness float64) (sections.Section[float64], error) {
	return sectionCall[float64](18, []float64{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// ZShapeF32 calls the Rust z_shape calculation in single precision.
func ZShapeF32(depth float32, flangeWidth float32, flangeThickness float32, webThickness float32) (sections.Section[float32], error) {
	return sectionCall[float32](18, []float32{depth, flangeWidth, flangeThickness, webThickness}, nil)
}

// Polygon calls the Rust polygon calculation.
func Polygon(vertices [][2]float64) (sections.Section[float64], error) {
	return sectionCall[float64](19, nil, vertices)
}

// PolygonF32 calls the Rust polygon calculation in single precision.
func PolygonF32(vertices [][2]float32) (sections.Section[float32], error) {
	return sectionCall[float32](19, nil, vertices)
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
func TorsionCircle(diameter float64) (float64, error) {
	return scalarCall[float64](22, []float64{diameter}, nil)
}

// TorsionCircleF32 calls the Rust torsion_circle calculation in single precision.
func TorsionCircleF32(diameter float32) (float32, error) {
	return scalarCall[float32](22, []float32{diameter}, nil)
}

// TorsionHollowCircle calls the Rust torsion_hollow_circle calculation.
func TorsionHollowCircle(diameter float64, thickness float64) (float64, error) {
	return scalarCall[float64](23, []float64{diameter, thickness}, nil)
}

// TorsionHollowCircleF32 calls the Rust torsion_hollow_circle calculation in single precision.
func TorsionHollowCircleF32(diameter float32, thickness float32) (float32, error) {
	return scalarCall[float32](23, []float32{diameter, thickness}, nil)
}

// TorsionEllipse calls the Rust torsion_ellipse calculation.
func TorsionEllipse(width float64, height float64) (float64, error) {
	return scalarCall[float64](24, []float64{width, height}, nil)
}

// TorsionEllipseF32 calls the Rust torsion_ellipse calculation in single precision.
func TorsionEllipseF32(width float32, height float32) (float32, error) {
	return scalarCall[float32](24, []float32{width, height}, nil)
}

// TorsionEquilateralTriangle calls the Rust torsion_equilateral_triangle calculation.
func TorsionEquilateralTriangle(side float64) (float64, error) {
	return scalarCall[float64](25, []float64{side}, nil)
}

// TorsionEquilateralTriangleF32 calls the Rust torsion_equilateral_triangle calculation in single precision.
func TorsionEquilateralTriangleF32(side float32) (float32, error) {
	return scalarCall[float32](25, []float32{side}, nil)
}

// TorsionRectangle calls the Rust torsion_rectangle calculation.
func TorsionRectangle(width float64, height float64) (float64, error) {
	return scalarCall[float64](26, []float64{width, height}, nil)
}

// TorsionRectangleF32 calls the Rust torsion_rectangle calculation in single precision.
func TorsionRectangleF32(width float32, height float32) (float32, error) {
	return scalarCall[float32](26, []float32{width, height}, nil)
}

// TorsionThinWallClosed calls the Rust torsion_thin_wall_closed calculation.
func TorsionThinWallClosed(enclosedArea float64, segments [][2]float64) (float64, error) {
	return scalarCall[float64](27, []float64{enclosedArea}, segments)
}

// TorsionThinWallClosedF32 calls the Rust torsion_thin_wall_closed calculation in single precision.
func TorsionThinWallClosedF32(enclosedArea float32, segments [][2]float32) (float32, error) {
	return scalarCall[float32](27, []float32{enclosedArea}, segments)
}

// TorsionThinWallOpenApprox calls the Rust torsion_thin_wall_open_approx calculation.
func TorsionThinWallOpenApprox(segments [][2]float64) (float64, error) {
	return scalarCall[float64](28, nil, segments)
}

// TorsionThinWallOpenApproxF32 calls the Rust torsion_thin_wall_open_approx calculation in single precision.
func TorsionThinWallOpenApproxF32(segments [][2]float32) (float32, error) {
	return scalarCall[float32](28, nil, segments)
}

// Shift calls the Rust shift calculation.
func Shift(m sections.Moments[float64], area float64, dx float64, dy float64) (sections.Moments[float64], error) {
	v, e := run[float64](29, []float64{m.Ixx, m.Iyy, m.Ixy, area, dx, dy}, nil, nil, 0)
	return sections.Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]}, e
}

// ShiftF32 calls the Rust shift calculation in single precision.
func ShiftF32(m sections.Moments[float32], area float32, dx float32, dy float32) (sections.Moments[float32], error) {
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

//go:build cgo

package sectionscgo

/*
#include "ricemath_sections.h"
*/
import "C"

import (
	"fmt"
	"math"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

func section[T sections.Float](v [24]T) sections.Section[T] {
	s := sections.Section[T]{Area: v[0], Cx: v[1], Cy: v[2], Ixx: v[3], Iyy: v[4], Ixy: v[5], Polar: v[6], I1: v[7], I2: v[8], Theta: v[9], Rx: v[10], Ry: v[11], R1: v[12], R2: v[13], CLeft: v[14], CRight: v[15], CBottom: v[16], CTop: v[17], ZxBottom: v[18], ZxTop: v[19], ZyLeft: v[20], ZyRight: v[21], Zpx: v[22], Zpy: v[23]}
	s.HasZpx = !math.IsNaN(float64(s.Zpx))
	s.HasZpy = !math.IsNaN(float64(s.Zpy))
	if !s.HasZpx {
		s.Zpx = 0
	}
	if !s.HasZpy {
		s.Zpy = 0
	}
	return s
}

// Each call owns its detail record; there is no stored error or thread affinity.
func statusError(code C.int32_t, d *C.rm_sections_error_detail) error {
	switch C.rm_sections_error_kind(code) {
	case C.RM_SECTIONS_OK:
		return nil
	case C.RM_SECTIONS_INVALID_INPUT:
		return &sections.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_SECTIONS_TOO_FEW_VERTICES:
		return &sections.TooFewVerticesError{Count: int(d.found)}
	case C.RM_SECTIONS_ZERO_AREA:
		return &sections.ZeroAreaError{}
	case C.RM_SECTIONS_OUT_OF_RANGE:
		return &sections.OutOfRangeError{Name: C.GoString(&d.field[0])}
	default:
		return fmt.Errorf("c sections status %d (%s)", int32(code), C.GoString(C.rm_sections_error_kind_name(code)))
	}
}

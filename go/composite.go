package sections

import "math"

// Composite is a weighted sum of turned and moved parts. It is a value type with fixed fields and allocates nothing. Frame: a part is
// turned by angle about the origin of its own frame, then moved by (dx, dy); the result is in the caller's frame. Weight 1 is solid,
// -1 is a hole, and any other finite weight is a modular ratio. Formulas: one pass about the centroid of the first part (the local
// origin): S0 = sum w A, S1 = sum w A p, S2 = sum (w I + w A p p^T) with I = Rotate(I part, -angle); the centroidal moments are
// S2 - S0 c c^T. The bounding box is the turned boxes of the parts with weight > 0. HasZpx and HasZpy are false. Source: textbook closed
// forms (read: none). Errors: Add gives ErrInvalidInput; Section gives ErrZeroArea or ErrOutOfRange.
type Composite[T Float] struct {
	count                                  uint32
	ox, oy, s0, s1x, s1y, sxx, syy, sxy    T
	xMin, xMax, yMin, yMax                 T
}

// NewComposite gives an empty accumulator in the caller's frame: every sum is 0 and Section gives ErrZeroArea.
func NewComposite[T Float]() Composite[T] {
	big := fromF64[T](math.MaxFloat64)
	if !isFinite(big) {
		big = fromF64[T](math.MaxFloat32)
	}
	// The box is inverted until the first part with weight > 0, so its first corner replaces it.
	return Composite[T]{xMin: big, xMax: -big, yMin: big, yMax: -big}
}

// placed turns the point (u, v) of a part frame about the origin and moves it by (dx, dy).
func placed[T Float](dx, dy, c, s, u, v T) (T, T) {
	return dx + T(c*u) - T(s*v), dy + T(s*u) + T(c*v)
}

// Add turns part by angle (finite radians, counterclockwise) about its own origin, moves it by (dx, dy) and adds it with weight (finite,
// not 0). It checks dx, dy and angle, then weight. A refused part changes nothing.
func (c *Composite[T]) Add(part Section[T], dx, dy, angle, weight T) error {
	if err := checkFinite("dx", dx); err != nil {
		return err
	}
	if err := checkFinite("dy", dy); err != nil {
		return err
	}
	if err := checkFinite("angle", angle); err != nil {
		return err
	}
	if err := checkInput("weight", "must be finite and not 0", isFinite(weight) && weight != 0); err != nil {
		return err
	}
	cs, sn := cos(angle), sin(angle)
	gx, gy := placed(dx, dy, cs, sn, part.Cx, part.Cy)
	if c.count == 0 {
		c.ox, c.oy = gx, gy
	}
	turned := Rotate(Moments[T]{part.Ixx, part.Iyy, part.Ixy}, -angle)
	area := weight * part.Area
	px, py := gx-c.ox, gy-c.oy
	c.s0 += area
	c.s1x += T(area * px)
	c.s1y += T(area * py)
	c.sxx = c.sxx + T(weight*turned.Ixx) + T(area*py*py)
	c.syy = c.syy + T(weight*turned.Iyy) + T(area*px*px)
	c.sxy = c.sxy + T(weight*turned.Ixy) + T(area*px*py)
	if weight > 0 {
		x0, x1, y0, y1 := part.Cx-part.CLeft, part.Cx+part.CRight, part.Cy-part.CBottom, part.Cy+part.CTop
		for _, p := range [4][2]T{{x0, y0}, {x1, y0}, {x1, y1}, {x0, y1}} {
			x, y := placed(dx, dy, cs, sn, p[0], p[1])
			x, y = x-c.ox, y-c.oy
			c.xMin, c.xMax, c.yMin, c.yMax = min(c.xMin, x), max(c.xMax, x), min(c.yMin, y), max(c.yMax, y)
		}
	}
	c.count++
	return nil
}

// Section gives the summed section in the caller's frame: centroid S1 / S0, moments S2 - S0 c c^T. It gives ErrZeroArea when there is
// no part or the weighted area is not greater than 0, and ErrOutOfRange when a result is not usable. It does not change c.
func (c Composite[T]) Section() (Section[T], error) {
	if c.count == 0 || !(c.s0 > 0) {
		return Section[T]{}, &ZeroAreaError{}
	}
	cx, cy := c.s1x/c.s0, c.s1y/c.s0
	return finish(local[T]{
		ox: c.ox, oy: c.oy, area: c.s0, cx: cx, cy: cy,
		ixx: c.sxx - T(c.s0*cy*cy), iyy: c.syy - T(c.s0*cx*cx), ixy: c.sxy - T(c.s0*cx*cy),
		xMin: c.xMin, xMax: c.xMax, yMin: c.yMin, yMax: c.yMax,
	})
}

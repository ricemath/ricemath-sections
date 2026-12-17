package sections

import "math"

// Finite-element torsion constant, shear centre, warping constant and shear areas of a triangulated section of any shape. This is the Go
// port of the Rust module ricemath_sections::fem (docs/expansion/x40-fem-torsion-constant-warping.md). Method: the Saint-Venant warping
// function solves a Neumann problem on linear 3-node triangles by conjugate gradients with a diagonal preconditioner, element by element;
// the caller gives a work slice. Sources: Pilkey (2002), Analysis and Design of Elastic Beams; Cowper (1966), The shear coefficient in
// Timoshenko's beam theory (locators: missing; read: none). Errors: ErrInvalidInput, ErrTooFewVertices, ErrZeroArea, ErrOutOfRange.

const femPerNode = 5

// FemWorkLen gives the number of values the work slice of TorsionConstantFem, ShearCentreTrefftz and WarpingConstantFem must hold.
func FemWorkLen(nodes int) int { return satMul(nodes, femPerNode) }

// ShearWorkLen gives the number of values the work slice of the shear-area functions must hold.
func ShearWorkLen(nodes int) int { return satMul(nodes, 7) }

func satMul(a, b int) int {
	if a > math.MaxInt/b {
		return math.MaxInt
	}
	return a * b
}

// ShearAreas holds the shear areas and shear coefficients of a section (Ky = Asy / area, Kz = Asz / area).
type ShearAreas[T Float] struct{ Asy, Asz, Ky, Kz T }

func femIsSingle[T Float]() bool { return fromF64[T](math.MaxFloat64) == T(math.Inf(1)) }

func femEps[T Float]() T {
	if femIsSingle[T]() {
		return T(math.Ldexp(1, -23))
	}
	return T(math.Ldexp(1, -52))
}

func femMinPositive[T Float]() T {
	if femIsSingle[T]() {
		return T(math.Ldexp(1, -126))
	}
	return T(math.Ldexp(1, -1022))
}

func abs[T Float](v T) T {
	if v < 0 {
		return -v
	}
	return v
}

func sum3[T Float](v [3]T) T { return v[0] + v[1] + v[2] }

func dot3[T Float](u, v [3]T) T { return u[0]*v[0] + u[1]*v[1] + u[2]*v[2] }

func combine[T Float](s T, u [3]T, t T, v [3]T) [3]T {
	return [3]T{s*u[0] + t*v[0], s*u[1] + t*v[1], s*u[2] + t*v[2]}
}

type femElement[T Float] struct {
	ids        [3]int
	x, y, b, c [3]T
	det, area  T
}

func (e *femElement[T]) gradient(w []T) (T, T) {
	v := [3]T{w[e.ids[0]], w[e.ids[1]], w[e.ids[2]]}
	return dot3(e.b, v) / e.det, dot3(e.c, v) / e.det
}

func (e *femElement[T]) meanX() T { return sum3(e.x) / 3 }
func (e *femElement[T]) meanY() T { return sum3(e.y) / 3 }

func (e *femElement[T]) product(u, v [3]T) T {
	return e.area / 12 * (dot3(u, v) + sum3(u)*sum3(v))
}

func (e *femElement[T]) half() T {
	if e.det > 0 {
		return 0.5
	}
	return -0.5
}

type femMesh[T Float] struct {
	nodes     [][2]T
	triangles [][3]int
	origin    [2]T
	scale     T
}

func (m *femMesh[T]) local(p [2]T) [2]T {
	return [2]T{(p[0] - m.origin[0]) / m.scale, (p[1] - m.origin[1]) / m.scale}
}

func (m *femMesh[T]) element(ids [3]int) femElement[T] {
	var x, y [3]T
	for k, i := range ids {
		p := m.local(m.nodes[i])
		x[k], y[k] = p[0], p[1]
	}
	b := [3]T{y[1] - y[2], y[2] - y[0], y[0] - y[1]}
	c := [3]T{x[2] - x[1], x[0] - x[2], x[1] - x[0]}
	det := c[2]*b[1] - c[1]*b[2]
	return femElement[T]{ids, x, y, b, c, det, abs(det) * 0.5}
}

func (m *femMesh[T]) each(f func(e *femElement[T])) {
	for _, t := range m.triangles {
		e := m.element(t)
		f(&e)
	}
}

func femInvalid(name, reason string) error { return &InvalidInputError{name, reason} }

func checkMesh[T Float](nodes [][2]T, triangles [][3]int) (*femMesh[T], error) {
	if len(nodes) < 3 {
		return nil, &TooFewVerticesError{len(nodes)}
	}
	if len(triangles) < 2 {
		return nil, femInvalid("triangles", "at least 2 triangles are needed")
	}
	for _, p := range nodes {
		if !isFinite(p[0]) || !isFinite(p[1]) {
			return nil, femInvalid("nodes", "a coordinate is not finite")
		}
	}
	for _, t := range triangles {
		for _, i := range t {
			if i < 0 || i >= len(nodes) {
				return nil, femInvalid("triangles", "a node index is out of range")
			}
		}
	}
	base := nodes[0]
	var scale T
	for _, p := range nodes {
		for k := 0; k < 2; k++ {
			if d := abs(p[k] - base[k]); d > scale {
				scale = d
			}
		}
	}
	if !isFinite(scale) {
		return nil, &OutOfRangeError{"nodes"}
	}
	if scale <= 0 {
		return nil, &ZeroAreaError{}
	}
	m := &femMesh[T]{nodes, triangles, base, scale}
	var area, sx, sy T
	var bad bool
	m.each(func(e *femElement[T]) {
		var longest T
		for k := 0; k < 3; k++ {
			if edge := e.b[k]*e.b[k] + e.c[k]*e.c[k]; edge > longest {
				longest = edge
			}
		}
		if abs(e.det) <= 8*femEps[T]()*longest {
			bad = true
		}
		area += e.area
		sx += e.area * e.meanX()
		sy += e.area * e.meanY()
	})
	if bad {
		return nil, &ZeroAreaError{}
	}
	m.origin = [2]T{base[0] + sx/area*scale, base[1] + sy/area*scale}
	return m, nil
}

func checkConnected[T Float](triangles [][3]int, mark []T) error {
	for i := range mark {
		mark[i] = 0
	}
	mark[triangles[0][0]]++
	forward := true
	for {
		changed := false
		spread := func(t [3]int) {
			if mark[t[0]] > 0.5 || mark[t[1]] > 0.5 || mark[t[2]] > 0.5 {
				for _, i := range t {
					if mark[i] < 0.5 {
						mark[i]++
						changed = true
					}
				}
			}
		}
		if forward {
			for _, t := range triangles {
				spread(t)
			}
		} else {
			for i := len(triangles) - 1; i >= 0; i-- {
				spread(triangles[i])
			}
		}
		if !changed {
			break
		}
		forward = !forward
	}
	for _, m := range mark {
		if m < 0.5 {
			return femInvalid("triangles", "the mesh has an unused node or separate pieces")
		}
	}
	return nil
}

func inner[T Float](u, v []T) T {
	var s T
	for i := range u {
		s += u[i] * v[i]
	}
	return s
}

func torsionLoad[T Float](e *femElement[T]) [3]T {
	sign := e.half()
	return combine(sign*e.meanY(), e.b, -sign*e.meanX(), e.c)
}

func femLoadVectors[T Float](m *femMesh[T], w, r, q, diag []T, load func(e *femElement[T]) [3]T) {
	for i := range w {
		w[i], r[i], q[i], diag[i] = 0, 0, 0, 0
	}
	m.each(func(e *femElement[T]) {
		l := load(e)
		for k, i := range e.ids {
			r[i] += l[k]
			q[i] += abs(l[k])
			diag[i] += (e.b[k]*e.b[k] + e.c[k]*e.c[k]) / (4 * e.area)
		}
	})
}

func femRemoveMean[T Float](r []T) {
	var total T
	for _, v := range r {
		total += v
	}
	mean := total / T(len(r))
	for i := range r {
		r[i] -= mean
	}
}

// solve solves the Neumann problem with the element load into w; rest holds 4 values for each node.
func solve[T Float](m *femMesh[T], w, rest []T, project bool, load func(e *femElement[T]) [3]T) error {
	n := len(w)
	r, p, q, diag := rest[:n], rest[n:2*n], rest[2*n:3*n], rest[3*n:4*n]
	femLoadVectors(m, w, r, q, diag, load)
	eps := femEps[T]()
	reference := inner(q, q)
	tight := 16 * eps
	target := tight * tight * reference
	loose := eps * reference
	for i := range p {
		p[i] = r[i] / diag[i]
	}
	rz := inner(r, p)
	limit := satMul(n, 10) + 200
	for it := 0; it < limit; it++ {
		if inner(r, r) <= target {
			return nil
		}
		for i := range q {
			q[i] = 0
		}
		m.each(func(e *femElement[T]) {
			gx, gy := e.gradient(p)
			h := e.half()
			for k, i := range e.ids {
				q[i] += (e.b[k]*gx + e.c[k]*gy) * h
			}
		})
		curvature := inner(p, q)
		if curvature <= 0 {
			break
		}
		alpha := rz / curvature
		for i := range w {
			w[i] += alpha * p[i]
			r[i] -= alpha * q[i]
		}
		if project {
			femRemoveMean(r)
		}
		var next T
		for i := range r {
			next += r[i] * r[i] / diag[i]
		}
		beta := next / rz
		rz = next
		for i := range p {
			p[i] = r[i]/diag[i] + beta*p[i]
		}
	}
	if inner(r, r) <= loose {
		return nil
	}
	return &OutOfRangeError{"warping_function"}
}

func femPrepare[T Float](nodes [][2]T, triangles [][3]int, work []T) (*femMesh[T], []T, error) {
	m, err := checkMesh(nodes, triangles)
	if err != nil {
		return nil, nil, err
	}
	needed := FemWorkLen(len(nodes))
	if len(work) < needed {
		return nil, nil, femInvalid("work", "shorter than FemWorkLen(nodes)")
	}
	work = work[:needed]
	w, rest := work[:len(nodes)], work[len(nodes):]
	if err := checkConnected(triangles, w); err != nil {
		return nil, nil, err
	}
	if err := solve(m, w, rest, false, torsionLoad[T]); err != nil {
		return nil, nil, err
	}
	return m, w, nil
}

func femRescale[T Float](value, scale T, power int, name string) (T, error) {
	out := value
	for i := 0; i < power; i++ {
		out *= scale
	}
	lost := abs(out) < femMinPositive[T]() && abs(value) > femEps[T]()
	if isFinite(out) && !lost {
		return out, nil
	}
	return 0, &OutOfRangeError{name}
}

func femPole[T Float](m *femMesh[T], w []T) ([2]T, error) {
	var ixx, iyy, ixy, wx, wy T
	m.each(func(e *femElement[T]) {
		v := [3]T{w[e.ids[0]], w[e.ids[1]], w[e.ids[2]]}
		ixx += e.product(e.y, e.y)
		iyy += e.product(e.x, e.x)
		ixy += e.product(e.x, e.y)
		wx += e.product(v, e.x)
		wy += e.product(v, e.y)
	})
	det := ixx*iyy - ixy*ixy
	if det <= femEps[T]()*ixx*iyy {
		return [2]T{}, &ZeroAreaError{}
	}
	return [2]T{(wx*ixy - iyy*wy) / det, (wx*ixx - ixy*wy) / det}, nil
}

// TorsionConstantFem gives the Saint-Venant torsion constant J of a triangulated section. The work slice holds at least
// FemWorkLen(len(nodes)) values and is overwritten. Errors: ErrTooFewVertices, ErrInvalidInput, ErrZeroArea, ErrOutOfRange.
func TorsionConstantFem[T Float](nodes [][2]T, triangles [][3]int, work []T) (T, error) {
	m, w, err := femPrepare(nodes, triangles, work)
	if err != nil {
		return 0, err
	}
	var j T
	m.each(func(e *femElement[T]) {
		gx, gy := e.gradient(w)
		xm, ym := e.meanX(), e.meanY()
		var dx, dy [3]T
		for k := 0; k < 3; k++ {
			dx[k], dy[k] = e.x[k]-xm, e.y[k]-ym
		}
		j += e.area*((gx-ym)*(gx-ym)+(gy+xm)*(gy+xm)) + e.product(dx, dx) + e.product(dy, dy)
	})
	return femRescale(j, m.scale, 4, "torsion_constant")
}

// ShearCentreTrefftz gives the shear centre [x, y] of a triangulated section by Trefftz's definition, in the frame of nodes.
// The errors are those of TorsionConstantFem.
func ShearCentreTrefftz[T Float](nodes [][2]T, triangles [][3]int, work []T) ([2]T, error) {
	m, w, err := femPrepare(nodes, triangles, work)
	if err != nil {
		return [2]T{}, err
	}
	l, err := femPole(m, w)
	if err != nil {
		return [2]T{}, err
	}
	out := [2]T{m.origin[0] + l[0]*m.scale, m.origin[1] + l[1]*m.scale}
	if isFinite(out[0]) && isFinite(out[1]) {
		return out, nil
	}
	return [2]T{}, &OutOfRangeError{"shear_centre"}
}

// WarpingConstantFem gives the warping constant Cw of a triangulated section about its Trefftz shear centre.
// The errors are those of TorsionConstantFem.
func WarpingConstantFem[T Float](nodes [][2]T, triangles [][3]int, work []T) (T, error) {
	m, w, err := femPrepare(nodes, triangles, work)
	if err != nil {
		return 0, err
	}
	pole, err := femPole(m, w)
	if err != nil {
		return 0, err
	}
	for i, p := range m.nodes {
		q := m.local(p)
		w[i] += pole[0]*q[1] - pole[1]*q[0]
	}
	var area, first T
	m.each(func(e *femElement[T]) {
		area += e.area
		first += e.area * sum3([3]T{w[e.ids[0]], w[e.ids[1]], w[e.ids[2]]}) / 3
	})
	mean := first / area
	var cw T
	m.each(func(e *femElement[T]) {
		v := [3]T{w[e.ids[0]] - mean, w[e.ids[1]] - mean, w[e.ids[2]] - mean}
		cw += e.product(v, v)
	})
	return femRescale(cw, m.scale, 6, "warping_constant")
}

func femQuadrature[T Float](e *femElement[T], f func(x, y, weight T)) {
	d := T(math.Sqrt(0.15))
	side := fromF64[T](5.0) / 18
	middle := fromF64[T](4.0) / 9
	rule := [3][2]T{{0.5 - d, side}, {0.5, middle}, {0.5 + d, side}}
	double := e.area + e.area
	for _, ru := range rule {
		u, wu := ru[0], ru[1]
		for _, rv := range rule {
			v, wv := rv[0], rv[1]
			n := [3]T{1 - u, u * (1 - v), u * v}
			f(dot3(n, e.x), dot3(n, e.y), double*u*wu*wv)
		}
	}
}

func femParticular[T Float](a, b, x, y T) [2]T { return [2]T{a * y * y * 0.5, b * x * x * 0.5} }

func femShearArea[T Float](m *femMesh[T], torsion, work []T, abm [3]T, unit [2]T, cowper bool) (T, error) {
	a, b, mu := abm[0], abm[1], abm[2]
	n := len(torsion)
	f0, rest := work[:n], work[n:]
	f1, rest := rest[:n], rest[n:]
	err := solve(m, f0, rest, true, func(e *femElement[T]) [3]T {
		f := combine(a, e.x, b, e.y)
		s := sum3(f)
		var out [3]T
		for k := range out {
			out[k] = e.area / 12 * (f[k] + s)
		}
		return out
	})
	if err != nil {
		return 0, err
	}
	err = solve(m, f1, rest, true, func(e *femElement[T]) [3]T {
		var hx, hy T
		femQuadrature(e, func(x, y, weight T) {
			p := femParticular(a, b, x, y)
			hx += weight * p[0]
			hy += weight * p[1]
		})
		v := combine(hx, e.b, hy, e.c)
		return [3]T{-v[0] / e.det, -v[1] / e.det, -v[2] / e.det}
	})
	if err != nil {
		return 0, err
	}
	var area T
	m.each(func(e *femElement[T]) { area += e.area })
	visit := func(f func(weight, x, y, g0x, g0y, sx, sy, wx, wy T)) {
		m.each(func(e *femElement[T]) {
			g0x, g0y := e.gradient(f0)
			g1x, g1y := e.gradient(f1)
			wx, wy := e.gradient(torsion)
			femQuadrature(e, func(x, y, weight T) {
				h := femParticular(a, b, x, y)
				f(weight, x, y, g0x, g0y, g0x+mu*(g1x+h[0]), g0y+mu*(g1y+h[1]), wx, wy)
			})
		})
	}
	var cross, polar T
	visit(func(weight, x, y, _, _, sx, sy, wx, wy T) {
		tx, ty := wx-y, wy+x
		cross += weight * (sx*tx + sy*ty)
		polar += weight * (tx*tx + ty*ty)
	})
	c := cross / polar
	var total T
	if cowper {
		total = 1 / area
	}
	visit(func(weight, x, y, g0x, g0y, sx, sy, wx, wy T) {
		if cowper {
			half, squares := mu*0.5, (x*x-y*y)*0.5
			gx := sx + half*(a*squares+b*x*y) - c*wx
			gy := sy + half*(a*x*y-b*squares) - c*wy
			total += weight * ((g0x-unit[0]/area)*gx + (g0y-unit[1]/area)*gy)
		} else {
			rx, ry := sx-c*(wx-y), sy-c*(wy+x)
			total += weight * (rx*rx + ry*ry)
		}
	})
	if total > 0 && isFinite(total) {
		return 1 / total, nil
	}
	return 0, &OutOfRangeError{"shear_area"}
}

func femShearAreas[T Float](nodes [][2]T, triangles [][3]int, nu T, work []T, cowper bool) (ShearAreas[T], error) {
	var zero ShearAreas[T]
	if math.IsNaN(float64(nu)) || nu <= -1 || nu > 0.5 {
		return zero, femInvalid("poisson_ratio", "must be above -1 and at most 0.5")
	}
	m, err := checkMesh(nodes, triangles)
	if err != nil {
		return zero, err
	}
	needed := ShearWorkLen(len(nodes))
	if len(work) < needed {
		return zero, femInvalid("work", "shorter than ShearWorkLen(nodes)")
	}
	work = work[:needed]
	torsion, work := work[:len(nodes)], work[len(nodes):]
	if err := checkConnected(triangles, torsion); err != nil {
		return zero, err
	}
	if err := solve(m, torsion, work, false, torsionLoad[T]); err != nil {
		return zero, err
	}
	var area, ixx, iyy, ixy T
	m.each(func(e *femElement[T]) {
		area += e.area
		ixx += e.product(e.y, e.y)
		iyy += e.product(e.x, e.x)
		ixy += e.product(e.x, e.y)
	})
	det := ixx*iyy - ixy*ixy
	if det <= femEps[T]()*ixx*iyy {
		return zero, &ZeroAreaError{}
	}
	mu := nu / (1 + nu)
	alongY, err := femShearArea(m, torsion, work, [3]T{ixx / det, -ixy / det, mu}, [2]T{1, 0}, cowper)
	if err != nil {
		return zero, err
	}
	alongZ, err := femShearArea(m, torsion, work, [3]T{-ixy / det, iyy / det, mu}, [2]T{0, 1}, cowper)
	if err != nil {
		return zero, err
	}
	asy, err := femRescale(alongY, m.scale, 2, "shear_area")
	if err != nil {
		return zero, err
	}
	asz, err := femRescale(alongZ, m.scale, 2, "shear_area")
	if err != nil {
		return zero, err
	}
	return ShearAreas[T]{asy, asz, alongY / area, alongZ / area}, nil
}

// ShearAreasPilkey gives the shear areas of a triangulated section by the strain-energy method. Valid for -1 < nu <= 0.5; the work
// slice holds at least ShearWorkLen(len(nodes)) values. The first coordinate of nodes is the axis of Asy, the second that of Asz.
func ShearAreasPilkey[T Float](nodes [][2]T, triangles [][3]int, poissonRatio T, work []T) (ShearAreas[T], error) {
	return femShearAreas(nodes, triangles, poissonRatio, work, false)
}

// ShearAreasCowper gives the shear areas of a triangulated section by Cowper's definition; the arguments are those of ShearAreasPilkey.
func ShearAreasCowper[T Float](nodes [][2]T, triangles [][3]int, poissonRatio T, work []T) (ShearAreas[T], error) {
	return femShearAreas(nodes, triangles, poissonRatio, work, true)
}

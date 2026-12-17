package sections

import "math"

// Finite-element torsion constant, shear centre, warping constant and shear areas of a triangulated section of any shape. Go port of
// the Rust module ricemath_sections::fem (docs/expansion/x40-fem-torsion-constant-warping.md). The Saint-Venant warping function solves a
// Neumann problem on linear triangles by preconditioned conjugate gradients; the caller gives a work slice. Sources: Pilkey (2002),
// Analysis and Design of Elastic Beams; Cowper (1966), The shear coefficient in Timoshenko's beam theory (locators: missing; read: none).

// FemWorkLen gives the number of values the work slice of TorsionConstantFem, ShearCentreTrefftz and WarpingConstantFem must hold.
func FemWorkLen(nodes int) int { return satMul(nodes, 5) }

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

func femEps[T Float]() T {
	e := T(1)
	for T(1+e/2) != 1 {
		e /= 2
	}
	return e
}

func femMinPositive[T Float]() T {
	if femEps[T]() > 1e-10 {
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

// shift gives v - s in each entry.
func shift[T Float](v [3]T, s T) [3]T { return [3]T{v[0] - s, v[1] - s, v[2] - s} }

func combine[T Float](s T, u [3]T, t T, v [3]T) [3]T {
	return [3]T{s*u[0] + t*v[0], s*u[1] + t*v[1], s*u[2] + t*v[2]}
}

func inner[T Float](u, v []T) T {
	var s T
	for i := range u {
		s += u[i] * v[i]
	}
	return s
}

type femElement[T Float] struct {
	ids        [3]int
	x, y, b, c [3]T
	det, area  T
}

func (e *femElement[T]) values(w []T) [3]T { return [3]T{w[e.ids[0]], w[e.ids[1]], w[e.ids[2]]} }

func (e *femElement[T]) gradient(w []T) (T, T) {
	v := e.values(w)
	return dot3(e.b, v) / e.det, dot3(e.c, v) / e.det
}

func (e *femElement[T]) meanX() T { return sum3(e.x) / 3 }
func (e *femElement[T]) meanY() T { return sum3(e.y) / 3 }

func (e *femElement[T]) product(u, v [3]T) T { return e.area / 12 * (dot3(u, v) + sum3(u)*sum3(v)) }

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

func (m *femMesh[T]) each(f func(e *femElement[T])) {
	for _, ids := range m.triangles {
		var x, y [3]T
		for k, i := range ids {
			p := m.local(m.nodes[i])
			x[k], y[k] = p[0], p[1]
		}
		b := [3]T{y[1] - y[2], y[2] - y[0], y[0] - y[1]}
		c := [3]T{x[2] - x[1], x[0] - x[2], x[1] - x[0]}
		det := c[2]*b[1] - c[1]*b[2]
		f(&femElement[T]{ids, x, y, b, c, det, abs(det) * 0.5})
	}
}

// inertia gives the area and the second moments Ixx, Iyy, Ixy about the centroid, in local units.
func (m *femMesh[T]) inertia() (area, ixx, iyy, ixy T) {
	m.each(func(e *femElement[T]) {
		area += e.area
		ixx += e.product(e.y, e.y)
		iyy += e.product(e.x, e.x)
		ixy += e.product(e.x, e.y)
	})
	return
}

func femInvalid(name, reason string) error { return &InvalidInputError{name, reason} }

func checkMesh[T Float](nodes [][2]T, triangles [][3]int) (*femMesh[T], error) {
	if len(nodes) < 3 {
		return nil, &TooFewVerticesError{len(nodes)}
	}
	if len(triangles) < 2 {
		return nil, femInvalid("triangles", "at least 2 triangles are needed")
	}
	var scale T
	for _, p := range nodes {
		if !isFinite(p[0]) || !isFinite(p[1]) {
			return nil, femInvalid("nodes", "a coordinate is not finite")
		}
		scale = max(scale, abs(p[0]-nodes[0][0]), abs(p[1]-nodes[0][1]))
	}
	for _, t := range triangles {
		for _, i := range t {
			if i < 0 || i >= len(nodes) {
				return nil, femInvalid("triangles", "a node index is out of range")
			}
		}
	}
	if !isFinite(scale) {
		return nil, &OutOfRangeError{"nodes"}
	}
	if scale <= 0 {
		return nil, &ZeroAreaError{}
	}
	m := &femMesh[T]{nodes, triangles, nodes[0], scale}
	var area, sx, sy T
	bad := false
	m.each(func(e *femElement[T]) {
		var longest T
		for k := 0; k < 3; k++ {
			longest = max(longest, e.b[k]*e.b[k]+e.c[k]*e.c[k])
		}
		bad = bad || abs(e.det) <= 8*femEps[T]()*longest
		area += e.area
		sx += e.area * e.meanX()
		sy += e.area * e.meanY()
	})
	if bad {
		return nil, &ZeroAreaError{}
	}
	m.origin = [2]T{nodes[0][0] + sx/area*scale, nodes[0][1] + sy/area*scale}
	return m, nil
}

// checkConnected marks the nodes reached from the first triangle, using mark as scratch space.
func checkConnected[T Float](triangles [][3]int, mark []T) error {
	clear(mark)
	mark[triangles[0][0]] = 1
	for changed := true; changed; {
		changed = false
		for _, t := range triangles {
			if mark[t[0]]+mark[t[1]]+mark[t[2]] > 0 {
				for _, i := range t {
					changed = changed || mark[i] == 0
					mark[i] = 1
				}
			}
		}
	}
	for _, v := range mark {
		if v == 0 {
			return femInvalid("triangles", "the mesh has an unused node or separate pieces")
		}
	}
	return nil
}

func torsionLoad[T Float](e *femElement[T]) [3]T {
	return combine(e.half()*e.meanY(), e.b, -e.half()*e.meanX(), e.c)
}

// solve solves the Neumann problem with the element load into w; rest holds 4 values for each node.
func solve[T Float](m *femMesh[T], w, rest []T, project bool, load func(e *femElement[T]) [3]T) error {
	n := len(w)
	r, p, q, diag := rest[:n], rest[n:2*n], rest[2*n:3*n], rest[3*n:4*n]
	clear(w)
	clear(r)
	clear(q)
	clear(diag)
	m.each(func(e *femElement[T]) {
		l := load(e)
		for k, i := range e.ids {
			r[i] += l[k]
			q[i] += abs(l[k])
			diag[i] += (e.b[k]*e.b[k] + e.c[k]*e.c[k]) / (4 * e.area)
		}
	})
	eps := femEps[T]()
	reference := inner(q, q)
	target := 256 * eps * eps * reference
	for i := range p {
		p[i] = r[i] / diag[i]
	}
	rz := inner(r, p)
	for it := 0; it < satMul(n, 10)+200 && inner(r, r) > target; it++ {
		clear(q)
		m.each(func(e *femElement[T]) {
			gx, gy := e.gradient(p)
			for k, i := range e.ids {
				q[i] += (e.b[k]*gx + e.c[k]*gy) * e.half()
			}
		})
		curvature := inner(p, q)
		if curvature <= 0 {
			break
		}
		alpha := rz / curvature
		var total, next T
		for i := range w {
			w[i] += alpha * p[i]
			r[i] -= alpha * q[i]
			total += r[i]
		}
		for i := range r {
			if project {
				r[i] -= total / T(n)
			}
			next += r[i] * r[i] / diag[i]
		}
		for i := range p {
			p[i] = r[i]/diag[i] + next/rz*p[i]
		}
		rz = next
	}
	if inner(r, r) <= eps*reference {
		return nil
	}
	return &OutOfRangeError{"warping_function"}
}

// femPrepare checks the input and solves the torsion problem into w; rest is the unused part of work (per values per node in all).
func femPrepare[T Float](nodes [][2]T, triangles [][3]int, work []T, per int) (m *femMesh[T], w, rest []T, err error) {
	if m, err = checkMesh(nodes, triangles); err != nil {
		return
	}
	if len(work) < satMul(len(nodes), per) {
		return nil, nil, nil, femInvalid("work", "shorter than the work length")
	}
	w, rest = work[:len(nodes)], work[len(nodes):satMul(len(nodes), per)]
	if err = checkConnected(triangles, w); err == nil {
		err = solve(m, w, rest, false, torsionLoad[T])
	}
	return
}

func femRescale[T Float](value, scale T, power int, name string) (T, error) {
	out := value
	for i := 0; i < power; i++ {
		out *= scale
	}
	if isFinite(out) && (abs(out) >= femMinPositive[T]() || abs(value) <= femEps[T]()) {
		return out, nil
	}
	return 0, &OutOfRangeError{name}
}

func femPole[T Float](m *femMesh[T], w []T) ([2]T, error) {
	_, ixx, iyy, ixy := m.inertia()
	var wx, wy T
	m.each(func(e *femElement[T]) {
		wx += e.product(e.values(w), e.x)
		wy += e.product(e.values(w), e.y)
	})
	det := ixx*iyy - ixy*ixy
	if det <= femEps[T]()*ixx*iyy {
		return [2]T{}, &ZeroAreaError{}
	}
	return [2]T{(wx*ixy - iyy*wy) / det, (wx*ixx - ixy*wy) / det}, nil
}

// TorsionConstantFem gives the Saint-Venant torsion constant J of a triangulated section (nodes, 3-node triangles of either
// orientation). The work slice holds at least FemWorkLen(len(nodes)) values and is overwritten.
// Errors: ErrTooFewVertices, ErrInvalidInput, ErrZeroArea, ErrOutOfRange.
func TorsionConstantFem[T Float](nodes [][2]T, triangles [][3]int, work []T) (T, error) {
	m, w, _, err := femPrepare(nodes, triangles, work, 5)
	if err != nil {
		return 0, err
	}
	var j T
	m.each(func(e *femElement[T]) {
		gx, gy := e.gradient(w)
		xm, ym := e.meanX(), e.meanY()
		dx, dy := shift(e.x, xm), shift(e.y, ym)
		j += e.area*((gx-ym)*(gx-ym)+(gy+xm)*(gy+xm)) + e.product(dx, dx) + e.product(dy, dy)
	})
	return femRescale(j, m.scale, 4, "torsion_constant")
}

// ShearCentreTrefftz gives the shear centre [x, y] of a triangulated section by Trefftz's definition, in the frame of nodes.
// The errors are those of TorsionConstantFem.
func ShearCentreTrefftz[T Float](nodes [][2]T, triangles [][3]int, work []T) ([2]T, error) {
	m, w, _, err := femPrepare(nodes, triangles, work, 5)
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
	m, w, _, err := femPrepare(nodes, triangles, work, 5)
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
	var first T
	m.each(func(e *femElement[T]) { first += e.area * sum3(e.values(w)) / 3 })
	area, _, _, _ := m.inertia()
	var cw T
	m.each(func(e *femElement[T]) {
		v := shift(e.values(w), first/area)
		cw += e.product(v, v)
	})
	return femRescale(cw, m.scale, 6, "warping_constant")
}

// femQuadrature applies the 3 by 3 Gauss-Legendre rule on the collapsed square of the triangle.
func femQuadrature[T Float](e *femElement[T], f func(x, y, weight T)) {
	d := T(math.Sqrt(0.15))
	rule := [3][2]T{{0.5 - d, fromF64[T](5.0) / 18}, {0.5, fromF64[T](4.0) / 9}, {0.5 + d, fromF64[T](5.0) / 18}}
	for _, ru := range rule {
		for _, rv := range rule {
			u, v := ru[0], rv[0]
			n := [3]T{1 - u, u * (1 - v), u * v}
			f(dot3(n, e.x), dot3(n, e.y), 2*e.area*u*ru[1]*rv[1])
		}
	}
}

func femParticular[T Float](a, b, x, y T) [2]T { return [2]T{a * y * y * 0.5, b * x * x * 0.5} }

// femShearArea gives 1/As for the stress rate a x + b y, the unit force and mu = nu/(1+nu), in local units.
func femShearArea[T Float](m *femMesh[T], torsion, work []T, abm [3]T, unit [2]T, cowper bool) (T, error) {
	a, b, mu := abm[0], abm[1], abm[2]
	n := len(torsion)
	f0, f1, rest := work[:n], work[n:2*n], work[2*n:]
	err := solve(m, f0, rest, true, func(e *femElement[T]) [3]T {
		f := combine(a, e.x, b, e.y)
		return combine(e.area/12, f, e.area/12*sum3(f), [3]T{1, 1, 1})
	})
	if err == nil {
		err = solve(m, f1, rest, true, func(e *femElement[T]) [3]T {
			var hx, hy T
			femQuadrature(e, func(x, y, weight T) {
				p := femParticular(a, b, x, y)
				hx, hy = hx+weight*p[0], hy+weight*p[1]
			})
			return combine(-hx/e.det, e.b, -hy/e.det, e.c)
		})
	}
	if err != nil {
		return 0, err
	}
	area, _, _, _ := m.inertia()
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
		cross += weight * (sx*(wx-y) + sy*(wy+x))
		polar += weight * ((wx-y)*(wx-y) + (wy+x)*(wy+x))
	})
	c := cross / polar
	total := T(0)
	if cowper {
		total = 1 / area
	}
	visit(func(weight, x, y, g0x, g0y, sx, sy, wx, wy T) {
		if cowper {
			squares := (x*x - y*y) * 0.5
			gx := sx + mu*0.5*(a*squares+b*x*y) - c*wx
			gy := sy + mu*0.5*(a*x*y-b*squares) - c*wy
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
	m, torsion, rest, err := femPrepare(nodes, triangles, work, 7)
	if err != nil {
		return zero, err
	}
	area, ixx, iyy, ixy := m.inertia()
	det := ixx*iyy - ixy*ixy
	if det <= femEps[T]()*ixx*iyy {
		return zero, &ZeroAreaError{}
	}
	mu := nu / (1 + nu)
	var k, as [2]T
	for i, abm := range [2][3]T{{ixx / det, -ixy / det, mu}, {-ixy / det, iyy / det, mu}} {
		inv, err := femShearArea(m, torsion, rest, abm, [2]T{T(1 - i), T(i)}, cowper)
		if err != nil {
			return zero, err
		}
		k[i] = inv / area
		if as[i], err = femRescale(inv, m.scale, 2, "shear_area"); err != nil {
			return zero, err
		}
	}
	return ShearAreas[T]{as[0], as[1], k[0], k[1]}, nil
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

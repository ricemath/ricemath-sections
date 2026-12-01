package sections

// Polygon computes centroidal section properties of a simple boundary in either order.
// The closing edge is implicit. Self-intersections are not checked; plastic moduli are absent.
func Polygon[T Float](vertices [][2]T) (Section[T], error) {
	if err := checkVertices(vertices); err != nil {
		return Section[T]{}, err
	}
	ox, oy := vertices[0][0], vertices[0][1]
	var a, sx, sy, sxx, syy, sxy, xmin, xmax, ymin, ymax T
	for i, v := range vertices {
		w := vertices[(i+1)%len(vertices)]
		x, y, u, vv := v[0]-ox, v[1]-oy, w[0]-ox, w[1]-oy
		cr := T(x*vv) - T(u*y)
		a += cr
		sx += T(cr * (x + u))
		sy += T(cr * (y + vv))
		sxx += T(cr * (T(y*y) + T(y*vv) + T(vv*vv)))
		syy += T(cr * (T(x*x) + T(x*u) + T(u*u)))
		sxy += T(cr * (T(x*vv) + T(2*x*y) + T(2*u*vv) + T(u*y)))
		xmin = min(xmin, x)
		xmax = max(xmax, x)
		ymin = min(ymin, y)
		ymax = max(ymax, y)
	}
	a /= 2
	sx /= 6
	sy /= 6
	sxx /= 12
	syy /= 12
	sxy /= 24
	if a == 0 {
		return Section[T]{}, &ZeroAreaError{}
	}
	if a < 0 {
		a, sx, sy, sxx, syy, sxy = -a, -sx, -sy, -sxx, -syy, -sxy
	}
	cx, cy := sx/a, sy/a
	return finish(local[T]{ox: ox, oy: oy, area: a, cx: cx, cy: cy, ixx: sxx - T(a*cy*cy), iyy: syy - T(a*cx*cx), ixy: sxy - T(a*cx*cy), xMin: xmin, xMax: xmax, yMin: ymin, yMax: ymax})
}

func checkVertices[T Float](v [][2]T) error {
	if len(v) < 3 {
		return &TooFewVerticesError{Count: len(v)}
	}
	for _, p := range v {
		for _, x := range p {
			if err := checkFinite("vertices", x); err != nil {
				return err
			}
		}
	}
	return nil
}

// PolygonPlastic computes plastic moduli and equal-area axes without allocating.
// Vertices describe a simple boundary in either order, with an implicit closing edge.
func PolygonPlastic[T Float](vertices [][2]T) (Plastic[T], error) {
	if err := checkVertices(vertices); err != nil {
		return Plastic[T]{}, err
	}
	n := len(vertices)
	ox, oy := vertices[0][0], vertices[0][1]
	localPoint := func(i int) (T, T) { return vertices[i][0] - ox, vertices[i][1] - oy }
	var a2 T
	for i := range vertices {
		x, y := localPoint(i)
		u, v := localPoint((i + 1) % n)
		a2 += T(x*v) - T(u*y)
	}
	if a2/2 == 0 {
		return Plastic[T]{}, &ZeroAreaError{}
	}
	if _, err := finite("zpx", a2); err != nil {
		return Plastic[T]{}, err
	}
	clockwise := a2 < 0
	if clockwise {
		a2 = -a2
	}
	ccw := func(i int) (T, T) {
		if clockwise {
			i = n - 1 - i
		}
		return localPoint(i)
	}
	exchanged := func(i int) (T, T) { x, y := ccw(n - 1 - i); return y, x }
	yc, zpx := polygonEqualAreaLine(n, ccw, a2/4)
	xc, zpy := polygonEqualAreaLine(n, exchanged, a2/4)
	var p Plastic[T]
	var err error
	if p.Zpx, err = positive("zpx", zpx); err != nil {
		return p, err
	}
	if p.Zpy, err = positive("zpy", zpy); err != nil {
		return p, err
	}
	if p.XPna, err = finite("x_pna", ox+xc); err != nil {
		return p, err
	}
	p.YPna, err = finite("y_pna", oy+yc)
	return p, err
}

// polygonBelow integrates the edges below y=c; the cut itself contributes zero.
func polygonBelow[T Float](n int, q func(int) (T, T), c T) (area, moment T) {
	for i := 0; i < n; i++ {
		xa, ya := q(i)
		xb, yb := q((i + 1) % n)
		if (ya > c && yb > c) || ya == yb {
			continue
		}
		if ya > c {
			xa = xb + T((xa-xb)*((c-yb)/(ya-yb)))
			ya = c
		} else if yb > c {
			xb = xa + T((xb-xa)*((c-ya)/(yb-ya)))
			yb = c
		}
		dy, ua, ub := yb-ya, c-ya, c-yb
		area += T((xa + xb) * dy / 2)
		moment += T(dy * (T(2*xa*ua) + T(xa*ub) + T(xb*ua) + T(2*xb*ub)) / 6)
	}
	return area, moment
}

func polygonEqualAreaLine[T Float](n int, q func(int) (T, T), half T) (T, T) {
	_, lo := q(0)
	hi := lo
	for i := 1; i < n; i++ {
		_, y := q(i)
		lo = min(lo, y)
		hi = max(hi, y)
	}
	for {
		mid := (lo + hi) / 2
		if !(lo < mid && mid < hi) {
			break
		}
		a, _ := polygonBelow(n, q, mid)
		if a < half {
			lo = mid
		} else {
			hi = mid
		}
	}
	mirror := func(i int) (T, T) { x, y := q(n - 1 - i); return x, -y }
	_, below := polygonBelow(n, q, hi)
	_, above := polygonBelow(n, mirror, -hi)
	return hi, below + above
}

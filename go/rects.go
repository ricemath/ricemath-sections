package sections

const maxRects = 4

type rect[T Float] struct{ x, y, w, h T }

func (r rect[T]) span(horizontal bool) (offset, length, other T) {
	if horizontal {
		return r.y, r.h, r.w
	}
	return r.x, r.w, r.h
}

// sectionOfRects sums positive parts of at most four nonoverlapping rectangles.
func sectionOfRects[T Float](rects []rect[T]) (Section[T], error) {
	var l local[T]
	for _, r := range rects {
		a := r.w * r.h
		l.area += a
		l.cx += T(a * (r.x + T(r.w*0.5)))
		l.cy += T(a * (r.y + T(r.h*0.5)))
		l.xMax, l.yMax = max(l.xMax, r.x+r.w), max(l.yMax, r.y+r.h)
	}
	l.cx, l.cy = l.cx/l.area, l.cy/l.area
	for _, r := range rects {
		a := r.w * r.h
		dx, dy := r.x+T(r.w*0.5)-l.cx, r.y+T(r.h*0.5)-l.cy
		l.ixx += T(r.w*r.h*r.h*r.h/fromF64[T](12)) + T(a*dy*dy)
		l.iyy += T(r.h*r.w*r.w*r.w/fromF64[T](12)) + T(a*dx*dx)
		l.ixy += T(a * dx * dy)
	}
	l.zpx, l.zpy = plasticModulus(rects, l.area, true), plasticModulus(rects, l.area, false)
	l.hasZpx, l.hasZpy = true, true
	return finish(l)
}

func plasticModulus[T Float](rects []rect[T], area T, horizontal bool) T {
	c := equalAreaLine(rects, area, horizontal)
	var z T
	for _, r := range rects {
		lo, size, width := r.span(horizontal)
		z += T(width * absMoment(lo, size, c))
	}
	return z
}

func absMoment[T Float](lo, size, c T) T {
	hi := lo + size
	if c <= lo {
		return size * ((lo - c) + T(size*0.5))
	}
	if c >= hi {
		return size * ((c - lo) - T(size*0.5))
	}
	return (T((c-lo)*(c-lo)) + T((hi-c)*(hi-c))) * 0.5
}

func equalAreaLine[T Float](rects []rect[T], area T, horizontal bool) T {
	half := area * 0.5
	var cuts [2 * maxRects]T
	n := 0
	var last T
	for _, r := range rects {
		lo, size, _ := r.span(horizontal)
		for _, v := range [2]T{lo, lo + size} {
			last = max(last, v)
			i := n
			for i > 0 && cuts[i-1] > v {
				cuts[i] = cuts[i-1]
				i--
			}
			cuts[i] = v
			n++
		}
	}
	var below T
	for k := 1; k < n; k++ {
		a, b := cuts[k-1], cuts[k]
		if b <= a {
			continue
		}
		var width T
		for _, r := range rects {
			lo, size, w := r.span(horizontal)
			if lo <= a && lo+size >= b {
				width += w
			}
		}
		piece := width * (b - a)
		if below+piece >= half {
			return a + (half-below)/width
		}
		below += piece
	}
	return last
}

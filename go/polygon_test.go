package sections

import (
	"errors"
	"math"
	"testing"
)

func pairs[T Float](p []T) [][2]T {
	q := make([][2]T, len(p)/2)
	for i := range q {
		q[i] = [2]T{p[2*i], p[2*i+1]}
	}
	return q
}
func polygonOf[T Float](p []T) (Section[T], error) { return Polygon(pairs(p)) }
func plasticOf[T Float](p []T) (Plastic[T], error) { return PolygonPlastic(pairs(p)) }
func TestPolygonReplay(t *testing.T) {
	replayShape(t, "polygon", polygonOf[float64], 27, 8)
	replayShape(t, "polygon", polygonOf[float32], 27, 10)
	plasticReplay[float64](t)
	plasticReplay[float32](t)
}

func plasticReplay[T Float](t *testing.T) {
	r := replayPlastic(t, "polygon_plastic", plasticOf[T])
	rejectBasic(t, r.rows != 15, r.errorRows != 4)
}

func TestPolygonProperties(t *testing.T) {
	polygonProperties[float64](t)
	polygonProperties[float32](t)
}

func polygonProperties[T Float](t *testing.T) {
	v := [][2]T{{0, 0}, {3, 0}, {3, 0.5}, {0.5, 0.5}, {0.5, 2}, {0, 2}}
	s, err := Polygon(v)
	rejectBasic(t, err != nil)
	moved := make([][2]T, len(v))
	reversed := make([][2]T, len(v))
	for i, p := range v {
		moved[i] = [2]T{p[0] + 16, p[1] - 8}
		reversed[len(v)-1-i] = p
	}
	m, err := Polygon(moved)
	rejectBasic(t, err != nil, m.Cx != s.Cx+16, m.Cy != s.Cy-8)
	m.Cx, m.Cy = s.Cx, s.Cy
	rejectBasic(t, m != s)
	r, err := Polygon(reversed)
	rejectBasic(t, err != nil)
	a, b := fields(r), fields(s)
	for i := range a {
		within(t, 16, [3]T{T(a[i].v), T(b[i].v), T(max(math.Abs(b[i].v), float64(s.Polar)))})
	}
	p, err := PolygonPlastic(v)
	rejectBasic(t, err != nil)
	pr, err := PolygonPlastic(reversed)
	rejectBasic(t, err != nil)
	within(t, 64, [3]T{p.Zpx, pr.Zpx, p.Zpx}, [3]T{p.Zpy, pr.Zpy, p.Zpy}, [3]T{p.XPna, pr.XPna, 3}, [3]T{p.YPna, pr.YPna, 2}, [3]T{3 * p.YPna, s.Area / 2, s.Area}, [3]T{1 + T(0.5*(p.XPna-0.5)), s.Area / 2, s.Area})
}

func TestPolygonRectangleOutline(t *testing.T) {
	polygonRectangle[float64](t)
	polygonRectangle[float32](t)
}

func polygonRectangle[T Float](t *testing.T) {
	for _, dim := range [][2]T{{3, 1.5}, {4, 6}} {
		b, h := dim[0], dim[1]
		v := [][2]T{{0, 0}, {b, 0}, {b, h}, {0, h}}
		s := must(t, rectangleOf[T], b, h)
		for range 2 {
			r, err := Polygon(v)
			rejectBasic(t, err != nil, r.HasZpx, r.HasZpy)
			a, w := fields(r), fields(s)
			for i := 0; i < 22; i++ {
				within(t, 16, [3]T{T(a[i].v), T(w[i].v), T(math.Abs(w[i].v))})
			}
			p, err := PolygonPlastic(v)
			rejectBasic(t, err != nil)
			within(t, 64, [3]T{p.Zpx, s.Zpx, s.Zpx}, [3]T{p.Zpy, s.Zpy, s.Zpy}, [3]T{p.XPna, b / 2, b}, [3]T{p.YPna, h / 2, h})
			v[0], v[3] = v[3], v[0]
			v[1], v[2] = v[2], v[1]
		}
	}
	_, err := Polygon([][2]T{{0, 0}, {1, 1}})
	var few *TooFewVerticesError
	rejectBasic(t, !errors.As(err, &few), few.Count != 2)
}

func TestPolygonNoAllocation(t *testing.T) {
	v := [][2]float64{{0, 0}, {4, 0}, {4, 6}, {0, 6}}
	n := testing.AllocsPerRun(10, func() {
		_, e := Polygon(v)
		_, p := PolygonPlastic(v)
		if e != nil || p != nil {
			panic("valid polygon rejected")
		}
	})
	rejectBasic(t, n != 0)
}

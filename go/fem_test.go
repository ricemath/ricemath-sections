package sections

import (
	"errors"
	"math"
	"testing"
)

// The checks mirror tests/fem.rs: closed forms, with their own discretisation tolerances. No value is typed from a fixture.

type femGrid struct {
	nodes     [][2]float64
	triangles [][3]int
}

func femLines(a, b float64, n int) []float64 {
	out := make([]float64, n+1)
	for i := range out {
		out[i] = a + (b-a)*float64(i)/float64(n)
	}
	return out
}

func femRect(w, h float64, nx, ny int) femGrid {
	xs, ys := femLines(0, w, nx), femLines(0, h, ny)
	g := femGrid{}
	for _, x := range xs {
		for _, y := range ys {
			g.nodes = append(g.nodes, [2]float64{x, y})
		}
	}
	id := func(i, j int) int { return i*(ny+1) + j }
	for i := 0; i < nx; i++ {
		for j := 0; j < ny; j++ {
			g.triangles = append(g.triangles, [3]int{id(i, j), id(i+1, j), id(i+1, j+1)}, [3]int{id(i, j), id(i+1, j+1), id(i, j+1)})
		}
	}
	return g
}

// femRing makes an ellipse (inner = 0) or an elliptic tube in rings of around segments.
func femRing(a, b, inner float64, rings, around int) femGrid {
	g := femGrid{}
	first := 0
	if inner <= 0 {
		first = 1
		g.nodes = append(g.nodes, [2]float64{})
	}
	for r := first; r <= rings; r++ {
		f := inner + (1-inner)*float64(r)/float64(rings)
		for k := 0; k < around; k++ {
			t := 2 * math.Pi * float64(k) / float64(around)
			g.nodes = append(g.nodes, [2]float64{f * a * math.Cos(t), f * b * math.Sin(t)})
		}
	}
	at := func(r, k int) int { return first + (r-first)*around + k%around }
	for k := 0; k < around; k++ {
		if first == 1 {
			g.triangles = append(g.triangles, [3]int{0, at(1, k), at(1, k+1)})
		}
		for r := first; r < rings; r++ {
			g.triangles = append(g.triangles, [3]int{at(r, k), at(r+1, k), at(r+1, k+1)}, [3]int{at(r, k), at(r+1, k+1), at(r, k+1)})
		}
	}
	return g
}

func femNear(t *testing.T, what string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Abs(want) {
		t.Errorf("%s: %v versus %v", what, got, want)
	}
}

func (g femGrid) work(n int) []float64 { return make([]float64, n*len(g.nodes)) }

func TestFemTorsionMatchesClosedForms(t *testing.T) {
	for _, s := range [][2]float64{{1, 1}, {2, 1}, {3, 1}} {
		g := femRect(s[0], s[1], int(16*s[0]), 16)
		j, err := TorsionConstantFem(g.nodes, g.triangles, g.work(5))
		rejectBasic(t, err != nil)
		want, err := TorsionRectangle(s[0], s[1])
		rejectBasic(t, err != nil)
		femNear(t, "rectangle J", j, want, 0.01)
		if j < want*(1-1e-9) {
			t.Errorf("J %v is below the exact value %v", j, want)
		}
	}
	c := femRing(0.5, 0.5, 0, 12, 64)
	j, err := TorsionConstantFem(c.nodes, c.triangles, c.work(5))
	rejectBasic(t, err != nil)
	want, _ := TorsionCircle(1.0)
	femNear(t, "circle J", j, want, 0.01)
	e := femRing(1, 0.5, 0, 10, 56)
	j, err = TorsionConstantFem(e.nodes, e.triangles, e.work(5))
	rejectBasic(t, err != nil)
	want, _ = TorsionEllipse(2.0, 1.0)
	femNear(t, "ellipse J", j, want, 0.02)
}

func TestFemTubeCentreAndWarping(t *testing.T) {
	tube := femRing(1, 1, 0.6, 6, 96)
	j, err := TorsionConstantFem(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil)
	femNear(t, "tube J", j, math.Pi/2*(1-math.Pow(0.6, 4)), 0.005)
	c, err := ShearCentreTrefftz(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil, math.Abs(c[0]) > 1e-9, math.Abs(c[1]) > 1e-9)
	cw, err := WarpingConstantFem(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil, cw >= 1e-12)
	// A rectangle's shear centre is its centre, and moving and scaling the mesh scales the results.
	g := femRect(2, 1, 32, 16)
	c, err = ShearCentreTrefftz(g.nodes, g.triangles, g.work(5))
	rejectBasic(t, err != nil, math.Abs(c[0]-1) > 1e-9, math.Abs(c[1]-0.5) > 1e-9)
	moved := femGrid{triangles: g.triangles}
	for _, p := range g.nodes {
		moved.nodes = append(moved.nodes, [2]float64{3*p[0] + 50, 3*p[1] - 7})
	}
	a, err := TorsionConstantFem(g.nodes, g.triangles, g.work(5))
	rejectBasic(t, err != nil)
	b, err := TorsionConstantFem(moved.nodes, moved.triangles, moved.work(5))
	rejectBasic(t, err != nil)
	femNear(t, "J scale", b, 81*a, 1e-8)
	a, _ = WarpingConstantFem(g.nodes, g.triangles, g.work(5))
	b, _ = WarpingConstantFem(moved.nodes, moved.triangles, moved.work(5))
	femNear(t, "Cw scale", b, 729*a, 1e-6)
}

func TestFemShearAreasMatchClosedForms(t *testing.T) {
	ratios := []float64{0, 0.3, 0.5}
	for _, nu := range ratios {
		for _, g := range []femGrid{femRect(14, 14, 14, 14), femRect(14, 28, 14, 28)} {
			s, err := ShearAreasCowper(g.nodes, g.triangles, nu, g.work(7))
			rejectBasic(t, err != nil)
			want := 10 * (1 + nu) / (12 + 11*nu)
			femNear(t, "cowper ky", s.Ky, want, 0.01)
			femNear(t, "cowper kz", s.Kz, want, 0.01)
		}
		c := femRing(1, 1, 0, 8, 44)
		s, err := ShearAreasCowper(c.nodes, c.triangles, nu, c.work(7))
		rejectBasic(t, err != nil)
		femNear(t, "cowper circle", s.Ky, 6*(1+nu)/(7+6*nu), 0.01)
		p, err := ShearAreasPilkey(c.nodes, c.triangles, nu, c.work(7))
		rejectBasic(t, err != nil)
		femNear(t, "pilkey circle", p.Ky, 6*(1+nu)*(1+nu)/(7+14*nu+8*nu*nu), 0.01)
		femNear(t, "pilkey circle kz", p.Kz, p.Ky, 0.01)
	}
	tall := femRect(14, 28, 14, 28)
	s, err := ShearAreasPilkey(tall.nodes, tall.triangles, 0, tall.work(7))
	rejectBasic(t, err != nil)
	femNear(t, "pilkey rectangle", s.Ky, 5.0/6, 0.01)
	femNear(t, "area", s.Asy, 14*28*s.Ky, 1e-9)
	tube := femRing(1, 1, 0.98, 2, 80)
	s, err = ShearAreasCowper(tube.nodes, tube.triangles, 0.3, tube.work(7))
	rejectBasic(t, err != nil)
	femNear(t, "thin tube", s.Ky, 2*1.3/(4+0.9), 0.01)
}

func TestFemSinglePrecisionAgrees(t *testing.T) {
	g := femRect(2, 1, 32, 16)
	nodes := make([][2]float32, len(g.nodes))
	for i, p := range g.nodes {
		nodes[i] = [2]float32{float32(p[0]), float32(p[1])}
	}
	j32, err := TorsionConstantFem(nodes, g.triangles, make([]float32, FemWorkLen(len(nodes))))
	rejectBasic(t, err != nil)
	j64, err := TorsionConstantFem(g.nodes, g.triangles, g.work(5))
	rejectBasic(t, err != nil)
	femNear(t, "float32 J", float64(j32), j64, 1e-3)
	s32, err := ShearAreasCowper(nodes, g.triangles, 0.3, make([]float32, ShearWorkLen(len(nodes))))
	rejectBasic(t, err != nil)
	s64, err := ShearAreasCowper(g.nodes, g.triangles, 0.3, g.work(7))
	rejectBasic(t, err != nil)
	femNear(t, "float32 ky", float64(s32.Ky), s64.Ky, 1e-3)
}

func TestFemErrorsAndWorkLengths(t *testing.T) {
	rejectBasic(t, FemWorkLen(4) != 20, ShearWorkLen(4) != 28, FemWorkLen(math.MaxInt) != math.MaxInt)
	n := [][2]float64{{0, 0}, {1, 0}, {1, 1}, {0, 1}}
	tri := [][3]int{{0, 1, 2}, {0, 2, 3}}
	work := make([]float64, 20)
	if _, err := TorsionConstantFem(n[:2], tri, work); !errors.Is(err, ErrTooFewVertices) {
		t.Error(err)
	}
	if _, err := TorsionConstantFem(n, tri[:1], work); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
	if _, err := TorsionConstantFem(n, [][3]int{{0, 1, 2}, {0, 2, 4}}, work); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
	if _, err := TorsionConstantFem(n, tri, work[:19]); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
	if _, err := TorsionConstantFem(n, [][3]int{{0, 1, 2}, {0, 1, 2}}, work); !errors.Is(err, ErrInvalidInput) {
		t.Error("unused node", err)
	}
	if _, err := TorsionConstantFem(n, [][3]int{{0, 1, 2}, {0, 1, 1}}, work); !errors.Is(err, ErrZeroArea) {
		t.Error(err)
	}
	bad := [][2]float64{{0, 0}, {1, 0}, {math.NaN(), 1}, {0, 1}}
	if _, err := TorsionConstantFem(bad, tri, work); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
	for _, nu := range []float64{-1, 0.6, math.NaN()} {
		if _, err := ShearAreasPilkey(n, tri, nu, make([]float64, 28)); !errors.Is(err, ErrInvalidInput) {
			t.Error(nu, err)
		}
	}
	if _, err := ShearAreasCowper(n, tri, 0.3, make([]float64, 27)); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
}

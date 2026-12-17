package sections

import (
	"errors"
	"math"
	"testing"
)

type femGrid struct {
	nodes     [][2]float64
	triangles [][3]int
}

func femRect(w, h float64, nx, ny int) (g femGrid) {
	for i := 0; i <= nx; i++ {
		for j := 0; j <= ny; j++ {
			g.nodes = append(g.nodes, [2]float64{w * float64(i) / float64(nx), h * float64(j) / float64(ny)})
			if i < nx && j < ny {
				a, b, c, d := i*(ny+1)+j, (i+1)*(ny+1)+j, (i+1)*(ny+1)+j+1, i*(ny+1)+j+1
				g.triangles = append(g.triangles, [3]int{a, b, c}, [3]int{a, c, d})
			}
		}
	}
	return
}

// femRing makes a unit disc (inner = 0) or a round tube in rings of around segments.
func femRing(inner float64, rings, around int) (g femGrid) {
	first := 0
	if inner <= 0 {
		first = 1
		g.nodes = append(g.nodes, [2]float64{})
	}
	for r := first; r <= rings; r++ {
		f := inner + (1-inner)*float64(r)/float64(rings)
		for k := 0; k < around; k++ {
			t := 2 * math.Pi * float64(k) / float64(around)
			g.nodes = append(g.nodes, [2]float64{f * math.Cos(t), f * math.Sin(t)})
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
	return
}

func femNear(t *testing.T, what string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Abs(want) {
		t.Errorf("%s: %v versus %v", what, got, want)
	}
}

func (g femGrid) work(n int) []float64 { return make([]float64, n*len(g.nodes)) }

func TestFemTorsionCentreWarping(t *testing.T) {
	g := femRect(3, 1, 48, 16)
	j, err := TorsionConstantFem(g.nodes, g.triangles, g.work(5))
	want, wantErr := TorsionRectangle(3.0, 1.0)
	rejectBasic(t, err != nil, wantErr != nil, j < want*(1-1e-9))
	femNear(t, "rectangle J", j, want, 0.01)
	tube := femRing(0.6, 6, 96)
	j, err = TorsionConstantFem(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil)
	femNear(t, "tube J", j, math.Pi/2*(1-math.Pow(0.6, 4)), 0.005)
	c, err := ShearCentreTrefftz(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil, math.Abs(c[0]) > 1e-9, math.Abs(c[1]) > 1e-9)
	cw, err := WarpingConstantFem(tube.nodes, tube.triangles, tube.work(5))
	rejectBasic(t, err != nil, cw >= 1e-12)
	for i := range g.nodes {
		g.nodes[i] = [2]float64{3*g.nodes[i][0] + 50, 3*g.nodes[i][1] - 7}
	}
	c, err = ShearCentreTrefftz(g.nodes, g.triangles, g.work(5))
	rejectBasic(t, err != nil, math.Abs(c[0]-54.5) > 1e-8, math.Abs(c[1]-(-5.5)) > 1e-8)
}

func TestFemShearAreasMatchClosedForms(t *testing.T) {
	c, r := femRing(0, 8, 44), femRect(14, 28, 14, 28)
	for _, nu := range []float64{0, 0.5} {
		s, err := ShearAreasCowper(r.nodes, r.triangles, nu, r.work(7))
		rejectBasic(t, err != nil)
		femNear(t, "cowper rectangle", s.Ky, 10*(1+nu)/(12+11*nu), 0.01)
		s, err = ShearAreasCowper(c.nodes, c.triangles, nu, c.work(7))
		rejectBasic(t, err != nil)
		femNear(t, "cowper circle", s.Kz, 6*(1+nu)/(7+6*nu), 0.01)
		s, err = ShearAreasPilkey(c.nodes, c.triangles, nu, c.work(7))
		rejectBasic(t, err != nil)
		femNear(t, "pilkey circle", s.Ky, 6*(1+nu)*(1+nu)/(7+14*nu+8*nu*nu), 0.01)
		femNear(t, "area", s.Asy, math.Pi*s.Ky, 0.01)
	}
	s, err := ShearAreasPilkey(r.nodes, r.triangles, 0, r.work(7))
	rejectBasic(t, err != nil)
	femNear(t, "pilkey rectangle", s.Ky, 5.0/6, 0.01)
}

func TestFemSinglePrecisionAndErrors(t *testing.T) {
	n := [][2]float64{{0, 0}, {1, 0}, {1, 1}, {0, 1}}
	tri := [][3]int{{0, 1, 2}, {0, 2, 3}}
	nodes := [][2]float32{{0, 0}, {1, 0}, {1, 1}, {0, 1}}
	j32, err := TorsionConstantFem(nodes, tri, make([]float32, FemWorkLen(4)))
	j64, err64 := TorsionConstantFem(n, tri, make([]float64, 20))
	rejectBasic(t, err != nil, err64 != nil, FemWorkLen(4) != 20, ShearWorkLen(4) != 28, FemWorkLen(math.MaxInt) != math.MaxInt)
	femNear(t, "float32 J", float64(j32), j64, 1e-3)
	for i, c := range []struct{ err, want error }{
		{first(TorsionConstantFem(n[:2], tri, make([]float64, 20))), ErrTooFewVertices},
		{first(TorsionConstantFem(n, tri[:1], make([]float64, 20))), ErrInvalidInput},
		{first(TorsionConstantFem(n, tri, make([]float64, 19))), ErrInvalidInput},
		{first(TorsionConstantFem(n, [][3]int{{0, 1, 2}, {0, 1, 1}}, make([]float64, 20))), ErrZeroArea},
		{first(ShearAreasPilkey(n, tri, -1, make([]float64, 28))), ErrInvalidInput},
	} {
		if !errors.Is(c.err, c.want) {
			t.Errorf("case %d: %v, want %v", i, c.err, c.want)
		}
	}
}

func first[V any](_ V, err error) error { return err }

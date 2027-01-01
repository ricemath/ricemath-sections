package sections

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

func TestTorsionReplay(t *testing.T) { torsionReplay[float64](t, 0); torsionReplay[float32](t, 2) }
func torsionReplay[T Float](t *testing.T, extra int) {
	for _, c := range []struct {
		name       string
		call       func([]T) (T, error)
		rows, errs int
	}{
		{"circle", func(p []T) (T, error) { return TorsionCircle(p[0]) }, 15, 6 + extra},
		{"hollow_circle", func(p []T) (T, error) { return TorsionHollowCircle(p[0], p[1]) }, 20, 11 + extra},
		{"ellipse", func(p []T) (T, error) { return TorsionEllipse(p[0], p[1]) }, 19, 10 + extra},
		{"equilateral_triangle", func(p []T) (T, error) { return TorsionEquilateralTriangle(p[0]) }, 15, 6 + extra},
		{"rectangle", func(p []T) (T, error) { return TorsionRectangle(p[0], p[1]) }, 23, 10 + extra},
		{"thin_wall_closed", func(p []T) (T, error) { return TorsionThinWallClosed(p[0], pairs(p[1:])) }, 11, 7},
		{"thin_wall_open_approx", func(p []T) (T, error) { return TorsionThinWallOpenApprox(pairs(p)) }, 7, 4},
	} {
		t.Run(fileOf[T](c.name), func(t *testing.T) {
			r := replayTorsion(t, "torsion_"+c.name, c.call)
			rejectBasic(t, r.rows != c.rows, r.errorRows != c.errs)
		})
	}
}

func torsionResult(t *testing.T) func(float64, error) float64 {
	return func(v float64, err error) float64 { rejectBasic(t, err != nil); return v }
}

func TestTorsionSolidProperties(t *testing.T) {
	get := torsionResult(t)
	for _, d := range []float64{0.37, 1, 12.5} {
		circle, tube, ellipse := get(TorsionCircle(d)), get(TorsionHollowCircle(d, d/10)), get(TorsionEllipse(d, d))
		cs, hs := must(t, circleOf[float64], d), must(t, hollowCircleOf[float64], d, d/10)
		within(t, 8, [3]float64{circle, cs.Polar, circle}, [3]float64{tube, hs.Polar, tube}, [3]float64{ellipse, circle, circle})
		triangle := get(TorsionEquilateralTriangle(d))
		rejectBasic(t, triangle >= sqrt(3.0)*d*d*d*d/48)
		for _, ratio := range []float64{1, 2.5, 1000} {
			l := d * ratio
			a, b := get(TorsionEllipse(l, d)), get(TorsionEllipse(d, l))
			rejectBasic(t, a != b)
			a, b = get(TorsionRectangle(l, d)), get(TorsionRectangle(d, l))
			rejectBasic(t, a != b)
			bigger, limit := get(TorsionRectangle(2*l, d)), l*d*d*d/3
			rejectBasic(t, a >= limit, bigger <= a, ratio == 1000 && math.Abs(a-limit) > 0.001*limit)
		}
	}
}

func TestTorsionThinWallProperties(t *testing.T) {
	get := torsionResult(t)
	for _, r := range []float64{0.37, 1, 12.5} {
		thick, length, area := r/100, 2*piOf[float64]()*r, piOf[float64]()*r*r
		closed, split := get(TorsionThinWallClosed(area, [][2]float64{{length, thick}})), get(TorsionThinWallClosed(area, [][2]float64{{length / 2, thick}, {length / 2, thick}}))
		open, other := get(TorsionThinWallOpenApprox([][2]float64{{length, thick}})), get(TorsionThinWallOpenApprox([][2]float64{{r, 2 * thick}}))
		sum := get(TorsionThinWallOpenApprox([][2]float64{{length, thick}, {r, 2 * thick}}))
		within(t, 8, [3]float64{closed, 2 * piOf[float64]() * r * r * r * thick, closed}, [3]float64{split, closed, closed}, [3]float64{open, length * thick * thick * thick / 3, open}, [3]float64{sum, open + other, sum})
	}
}

func TestEveryRustItemHasAGoForm(t *testing.T) {
	forms := map[string]any{
		"Rectangle": NewRectangle[float64], "Circle": NewCircle[float64], "HollowCircle": NewHollowCircle[float64], "HollowRectangle": NewHollowRectangle[float64], "Ellipse": NewEllipse[float64], "HollowEllipse": NewHollowEllipse[float64],
		"Triangle": NewTriangle[float64], "Trapezoid": NewTrapezoid[float64], "RegularPolygon": NewRegularPolygon[float64], "CircularSector": NewCircularSector[float64], "CircularSegment": NewCircularSegment[float64], "Semicircle": NewSemicircle[float64],
		"IShape": NewIShape[float64], "Channel": NewChannel[float64], "Tee": NewTee[float64], "Angle": NewAngle[float64], "ZShape": NewZShape[float64], "Composite": NewComposite[float64], "polygon": Polygon[float64], "polygon_plastic": PolygonPlastic[float64], "shift": Shift[float64], "rotate": Rotate[float64], "principal": PrincipalOf[float64],
		"torsion_circle": TorsionCircle[float64], "torsion_hollow_circle": TorsionHollowCircle[float64], "torsion_ellipse": TorsionEllipse[float64], "torsion_equilateral_triangle": TorsionEquilateralTriangle[float64], "torsion_rectangle": TorsionRectangle[float64], "torsion_thin_wall_closed": TorsionThinWallClosed[float64], "torsion_thin_wall_open_approx": TorsionThinWallOpenApprox[float64],
	}
	source := repoFile(t, "src/lib.rs")
	skip := map[string]bool{"Float": true, "Error": true, "Section": true, "Plastic": true, "Shape": true, "Moments": true, "Principal": true, "ExactNumber": true, "Fraction": true}
	// Generated number forms follow their plain function in separate binding tasks.
	dir := repoDir(t, "src/generated")
	entries, err := fs.ReadDir(dir, ".")
	if err != nil {
		t.Fatal(err)
	}
	declaration := regexp.MustCompile(`(?m)^pub fn ([A-Za-z_][A-Za-z0-9_]*)`)
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".rs") {
			continue
		}
		generated, err := fs.ReadFile(dir, entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range declaration.FindAllSubmatch(generated, -1) {
			skip[string(match[1])] = true
		}
	}
	for _, m := range regexp.MustCompile(`(?s)pub use [^;]+;`).FindAllString(string(source), -1) {
		body := strings.TrimSuffix(strings.SplitN(m, "::", 2)[1], ";")
		for _, name := range strings.FieldsFunc(body, func(r rune) bool { return r == '{' || r == '}' || r == ',' || r == ' ' || r == 10 }) {
			if skip[name] {
				continue
			}
			if forms[name] == nil {
				t.Errorf("no Go form for %s", name)
			}
			delete(forms, name)
		}
	}
	rejectBasic(t, len(forms) != 0)
}

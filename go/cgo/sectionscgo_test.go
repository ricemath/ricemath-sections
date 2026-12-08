//go:build cgo

package sectionscgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"testing"

	sections "github.com/ricemath/ricemath-sections-rust/go"
	"github.com/ricemath/ricemath-sections-rust/go/internal/fixture"
)

func shape[T sections.Float, S sections.Shape[T]](s S, err error) (sections.Section[T], error) {
	if err != nil {
		return sections.Section[T]{}, err
	}
	return s.Section()
}

func functions[T sections.Float]() map[string][3]any {
	return map[string][3]any{
		"shift": {sections.Shift[T], Shift, ShiftF32}, "rotate": {sections.Rotate[T], Rotate, RotateF32}, "principal": {sections.PrincipalOf[T], PrincipalOf, PrincipalOfF32},
		"rectangle":                     {sections.NewRectangle[T], Rectangle, RectangleF32},
		"circle":                        {sections.NewCircle[T], Circle, CircleF32},
		"hollow_circle":                 {sections.NewHollowCircle[T], HollowCircle, HollowCircleF32},
		"hollow_rectangle":              {sections.NewHollowRectangle[T], HollowRectangle, HollowRectangleF32},
		"ellipse":                       {sections.NewEllipse[T], Ellipse, EllipseF32},
		"hollow_ellipse":                {sections.NewHollowEllipse[T], HollowEllipse, HollowEllipseF32},
		"triangle":                      {sections.NewTriangle[T], Triangle, TriangleF32},
		"trapezoid":                     {sections.NewTrapezoid[T], Trapezoid, TrapezoidF32},
		"regular_polygon":               {sections.NewRegularPolygon[T], RegularPolygon, RegularPolygonF32},
		"circular_sector":               {sections.NewCircularSector[T], CircularSector, CircularSectorF32},
		"circular_segment":              {sections.NewCircularSegment[T], CircularSegment, CircularSegmentF32},
		"semicircle":                    {sections.NewSemicircle[T], Semicircle, SemicircleF32},
		"i_shape":                       {sections.NewIShape[T], IShape, IShapeF32},
		"i_shape_symmetric":             {sections.NewIShapeSymmetric[T], IShapeSymmetric, IShapeSymmetricF32},
		"channel":                       {sections.NewChannel[T], Channel, ChannelF32},
		"tee":                           {sections.NewTee[T], Tee, TeeF32},
		"angle":                         {sections.NewAngle[T], Angle, AngleF32},
		"angle_equal":                   {sections.NewAngleEqual[T], AngleEqual, AngleEqualF32},
		"z_shape":                       {sections.NewZShape[T], ZShape, ZShapeF32},
		"polygon":                       {sections.Polygon[T], Polygon, PolygonF32},
		"polygon_plastic":               {sections.PolygonPlastic[T], PolygonPlastic, PolygonPlasticF32},
		"composite":                     {pureComposite[T], Composite, CompositeF32},
		"torsion_circle":                {sections.TorsionCircle[T], TorsionCircle, TorsionCircleF32},
		"torsion_hollow_circle":         {sections.TorsionHollowCircle[T], TorsionHollowCircle, TorsionHollowCircleF32},
		"torsion_ellipse":               {sections.TorsionEllipse[T], TorsionEllipse, TorsionEllipseF32},
		"torsion_equilateral_triangle":  {sections.TorsionEquilateralTriangle[T], TorsionEquilateralTriangle, TorsionEquilateralTriangleF32},
		"torsion_rectangle":             {sections.TorsionRectangle[T], TorsionRectangle, TorsionRectangleF32},
		"torsion_thin_wall_closed":      {sections.TorsionThinWallClosed[T], TorsionThinWallClosed, TorsionThinWallClosedF32},
		"torsion_thin_wall_open_approx": {sections.TorsionThinWallOpenApprox[T], TorsionThinWallOpenApprox, TorsionThinWallOpenApproxF32},
	}
}

func pureComposite[T sections.Float](parts []part[T]) (sections.Section[T], error) {
	c := sections.NewComposite[T]()
	for _, p := range parts {
		s, e := shape(sections.NewRectangle(p.Params[0], p.Params[1]))
		if e != nil {
			return s, e
		}
		if e = c.Add(s, p.Dx, p.Dy, p.Angle, p.Weight); e != nil {
			return s, e
		}
	}
	return c.Section()
}

func invoke(item string, function any, p []float64) (any, error) {
	f := reflect.ValueOf(function)
	args := make([]reflect.Value, f.Type().NumIn())
	offset := 0
	for i := range args {
		typ := f.Type().In(i)
		switch {
		case typ.Kind() == reflect.Slice:
			start := 0
			if item == "torsion_thin_wall_closed" {
				start = 1
			}
			stride := 2
			if item == "composite" {
				stride = 6
			}
			v := reflect.MakeSlice(typ, (len(p)-start)/stride, (len(p)-start)/stride)
			for j := 0; j < v.Len(); j++ {
				if item == "composite" {
					v.Index(j).FieldByName("Shape").SetUint(0)
					for k := 0; k < 2; k++ {
						v.Index(j).FieldByName("Params").Index(k).SetFloat(p[j*6+k])
					}
					for k, n := range []string{"Dx", "Dy", "Angle", "Weight"} {
						v.Index(j).FieldByName(n).SetFloat(p[j*6+2+k])
					}
				} else {
					for k := 0; k < 2; k++ {
						v.Index(j).Index(k).SetFloat(p[start+2*j+k])
					}
				}
			}
			args[i] = v
		case typ.Kind() == reflect.Struct:
			v := reflect.New(typ).Elem()
			for j := 0; j < 3; j++ {
				v.Field(j).SetFloat(p[j])
			}
			args[i] = v
			offset = 2
		case typ.Kind() == reflect.Uint32:
			args[i] = reflect.ValueOf(uint32(p[i]))
		default:
			args[i] = reflect.ValueOf(p[i+offset]).Convert(typ)
		}
	}
	result := f.Call(args)
	if len(result) > 1 && !result[1].IsNil() {
		return result[0].Interface(), result[1].Interface().(error)
	}
	return result[0].Interface(), nil
}

func errorKind(err error) string {
	var invalid *sections.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	return strings.TrimSuffix(strings.TrimPrefix(fmt.Sprintf("%T", err), "*sections."), "Error")
}

func numbers(v any) (out []float64) {
	r := reflect.ValueOf(v)
	if r.Kind() != reflect.Struct {
		return []float64{r.Float()}
	}
	for i := 0; i < r.NumField(); i++ {
		f := r.Field(i)
		if f.Kind() != reflect.Bool {
			out = append(out, f.Float())
		}
	}
	return out
}

func TestAgreement(t *testing.T) {
	agreement[float64](t, "", 0x1p-52, 1)
	agreement[float32](t, "_f32", 0x1p-23, 2)
}

func agreement[T sections.Float](t *testing.T, suffix string, eps float64, precision int) {
	calls := functions[T]()
	for _, base := range []string{"sections", "torsion", "plastic"} {
		tab, e := fixture.Read("../../tests/fixtures/" + base + suffix + ".tsv")
		if e != nil {
			t.Fatal(e)
		}
		counts := map[string][2]int{}
		for _, row := range tab.Rows {
			p := []float64{}
			if row[2] != "-" {
				p, e = fixture.Floats(row[2])
				if e != nil {
					t.Fatal(e)
				}
			}
			a, ea := invoke(row[0], calls[row[0]][0], p)
			if sh, ok := a.(sections.Shape[T]); ok && ea == nil {
				a, ea = sh.Section()
			}
			b, eb := invoke(row[0], calls[row[0]][precision], p)
			if row[4] != "-" {
				if ea == nil || eb == nil || errorKind(ea) != row[4] || errorKind(eb) != row[4] || !reflect.DeepEqual(ea, eb) {
					t.Errorf("%s: errors %v / %v, want %s", row[1], ea, eb, row[4])
				}
				continue
			}
			if ea != nil || eb != nil {
				t.Errorf("%s: %v / %v", row[1], ea, eb)
				continue
			}
			equal := compare(t, row, a, b, eps, base)
			c := counts[row[0]]
			c[1]++
			if equal {
				c[0]++
			}
			counts[row[0]] = c
		}
		for item, c := range counts {
			t.Logf("%s%s: equal bits %d/%d value rows", item, suffix, c[0], c[1])
		}
	}
}

func compare(t *testing.T, row []string, a, b any, eps float64, base string) bool {
	t.Helper()
	checkPresence(t, row[1], base, a, b)
	x, y := numbers(a), numbers(b)
	same := true
	k, _, e := fixture.Float(row[len(row)-1])
	if e != nil {
		t.Fatal(e)
	}
	oracle := make([]float64, len(row)-6)
	for i := range oracle {
		oracle[i], _, e = fixture.Float(row[5+i])
		if e != nil {
			t.Fatal(e)
		}
	}
	for i := range x {
		if math.Float64bits(x[i]) != math.Float64bits(y[i]) {
			same = false
		}
		if row[5+i] == "-" || row[5+i] == "*" {
			continue
		}
		scale, diff := math.Abs(oracle[i]), math.Abs(x[i]-y[i])
		if base == "sections" {
			switch i {
			case 1:
				scale += oracle[14] + oracle[15]
			case 2:
				scale += oracle[16] + oracle[17]
			case 5:
				scale = oracle[6]
			case 8:
				scale = oracle[7]
			case 9:
				scale = 1 + (oracle[7]+oracle[8])/(oracle[7]-oracle[8])
				diff = math.Abs((x[i] - y[i]) - math.Pi*math.Round((x[i]-y[i])/math.Pi))
			case 13:
				scale = oracle[12] * oracle[12]
				diff = math.Abs(x[i]*x[i] - y[i]*y[i])
			}
		} else if base == "plastic" && i >= 2 {
			scale = oracle[i+2]
		}
		if math.IsNaN(diff) || diff > 2*k*eps*scale {
			t.Errorf("%s field %d: %g / %g, tolerance %g", row[1], i, x[i], y[i], 2*k*eps*scale)
		}
	}
	return same
}

func TestErrorsAndAbsentPlastic(t *testing.T) {
	for _, f := range []func() (sections.Section[float64], error){func() (sections.Section[float64], error) { return shape(sections.NewRectangle(0.0, 6.0)) }, func() (sections.Section[float64], error) { return Rectangle(0, 6) }} {
		_, err := f()
		var invalid *sections.InvalidInputError
		if !errors.Is(err, sections.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "width" {
			t.Fatalf("rectangle: %v", err)
		}
	}
	for _, f := range []func([][2]float64) (sections.Section[float64], error){sections.Polygon[float64], Polygon} {
		_, err := f([][2]float64{{0, 0}, {1, 1}})
		var few *sections.TooFewVerticesError
		if !errors.As(err, &few) || few.Count != 2 {
			t.Fatalf("polygon: %v", err)
		}
	}
	s, err := RegularPolygon(7, 2)
	if err != nil || s.HasZpx || s.HasZpy {
		t.Fatalf("absent plastic: %+v, %v", s, err)
	}
}

func TestZeroAreaAndOutOfRange(t *testing.T) {
	line := [][2]float64{{0, 0}, {1, 1}, {2, 2}}
	if _, err := Polygon(line); !errors.Is(err, sections.ErrZeroArea) || errors.Is(err, sections.ErrOutOfRange) {
		t.Errorf("polygon on a line: %v, want ErrZeroArea", err)
	}
	if _, err := PolygonF32([][2]float32{{0, 0}, {1, 1}, {2, 2}}); !errors.Is(err, sections.ErrZeroArea) {
		t.Errorf("polygon_f32 on a line: %v, want ErrZeroArea", err)
	}
	if _, err := sections.Polygon(line); !errors.Is(err, sections.ErrZeroArea) {
		t.Errorf("Go polygon on a line: %v, want ErrZeroArea", err)
	}
	if _, err := Rectangle(1e200, 1e200); !errors.Is(err, sections.ErrOutOfRange) || errors.Is(err, sections.ErrZeroArea) {
		t.Errorf("rectangle 1e200: %v, want ErrOutOfRange", err)
	}
	if _, err := Rectangle(1e-200, 1e-200); !errors.Is(err, sections.ErrOutOfRange) {
		t.Errorf("rectangle 1e-200: %v, want ErrOutOfRange", err)
	}
	if _, err := RectangleF32(1e30, 1e30); !errors.Is(err, sections.ErrOutOfRange) {
		t.Errorf("rectangle_f32 1e30: %v, want ErrOutOfRange", err)
	}
}

var benchmarkSection sections.Section[float64]

func benchmarkPolygon() [][2]float64 {
	v := make([][2]float64, 64)
	for i := range v {
		a := 2 * math.Pi * float64(i) / 64
		v[i] = [2]float64{math.Cos(a), math.Sin(a)}
	}
	return v
}

func benchmark(b *testing.B, call func() (sections.Section[float64], error)) {
	for b.Loop() {
		s, e := call()
		if e != nil {
			b.Fatal(e)
		}
		benchmarkSection = s
	}
}

func BenchmarkIShapeGo(b *testing.B) {
	benchmark(b, func() (sections.Section[float64], error) {
		return shape(sections.NewIShapeSymmetric(10.0, 5.0, 0.5, 0.25))
	})
}

func BenchmarkIShapeCgo(b *testing.B) {
	benchmark(b, func() (sections.Section[float64], error) { return IShapeSymmetric(10, 5, 0.5, 0.25) })
}

func BenchmarkPolygonGo(b *testing.B) {
	v := benchmarkPolygon()
	benchmark(b, func() (sections.Section[float64], error) { return sections.Polygon(v) })
}

func BenchmarkPolygonCgo(b *testing.B) {
	v := benchmarkPolygon()
	benchmark(b, func() (sections.Section[float64], error) { return Polygon(v) })
}

func checkPresence(t *testing.T, name, base string, a, b any) {
	if base == "sections" {
		for _, field := range []string{"HasZpx", "HasZpy"} {
			if reflect.ValueOf(a).FieldByName(field).Bool() != reflect.ValueOf(b).FieldByName(field).Bool() {
				t.Errorf("%s: %s differs", name, field)
			}
		}
	}
}

func TestTransforms(t *testing.T) {
	transforms[float64](t, 1, 0x1p-52)
	transforms[float32](t, 2, 0x1p-23)
}

func transforms[T sections.Float](t *testing.T, precision int, eps float64) {
	for _, item := range []string{"shift", "rotate", "principal"} {
		f := functions[T]()[item]
		p := []float64{4, 2, 0.25, 0.5, 2, -3}
		a, ea := invoke(item, f[0], p)
		b, eb := invoke(item, f[precision], p)
		if ea != nil || eb != nil {
			t.Fatalf("%s: %v / %v", item, ea, eb)
		}
		x, y := numbers(a), numbers(b)
		for i := range x {
			if math.Abs(x[i]-y[i]) > 16*eps*math.Max(1, math.Abs(x[i])) {
				t.Errorf("%s: %v / %v", item, a, b)
			}
		}
	}
}

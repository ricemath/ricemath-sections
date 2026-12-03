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

func pure[T sections.Float](item string, p []T) (any, error) {
	if item == "composite" {
		c := sections.NewComposite[T]()
		for i := 0; i+6 <= len(p); i += 6 {
			s, e := shape(sections.NewRectangle(p[i], p[i+1]))
			if e != nil {
				return s, e
			}
			if e = c.Add(s, p[i+2], p[i+3], p[i+4], p[i+5]); e != nil {
				return s, e
			}
		}
		return c.Section()
	}
	functions := map[string]any{
		"rectangle":                     sections.NewRectangle[T],
		"circle":                        sections.NewCircle[T],
		"hollow_circle":                 sections.NewHollowCircle[T],
		"hollow_rectangle":              sections.NewHollowRectangle[T],
		"ellipse":                       sections.NewEllipse[T],
		"hollow_ellipse":                sections.NewHollowEllipse[T],
		"triangle":                      sections.NewTriangle[T],
		"trapezoid":                     sections.NewTrapezoid[T],
		"regular_polygon":               sections.NewRegularPolygon[T],
		"circular_sector":               sections.NewCircularSector[T],
		"circular_segment":              sections.NewCircularSegment[T],
		"semicircle":                    sections.NewSemicircle[T],
		"i_shape":                       sections.NewIShape[T],
		"i_shape_symmetric":             sections.NewIShapeSymmetric[T],
		"channel":                       sections.NewChannel[T],
		"tee":                           sections.NewTee[T],
		"angle":                         sections.NewAngle[T],
		"angle_equal":                   sections.NewAngleEqual[T],
		"z_shape":                       sections.NewZShape[T],
		"polygon":                       sections.Polygon[T],
		"polygon_plastic":               sections.PolygonPlastic[T],
		"torsion_circle":                sections.TorsionCircle[T],
		"torsion_hollow_circle":         sections.TorsionHollowCircle[T],
		"torsion_ellipse":               sections.TorsionEllipse[T],
		"torsion_equilateral_triangle":  sections.TorsionEquilateralTriangle[T],
		"torsion_rectangle":             sections.TorsionRectangle[T],
		"torsion_thin_wall_closed":      sections.TorsionThinWallClosed[T],
		"torsion_thin_wall_open_approx": sections.TorsionThinWallOpenApprox[T],
	}
	q := make([]float64, len(p))
	for i, x := range p {
		q[i] = float64(x)
	}
	v, e := invoke(item, functions[item], q)
	if e != nil {
		return v, e
	}
	if s, ok := v.(sections.Shape[T]); ok {
		return s.Section()
	}
	return v, nil
}

// native uses the public wrappers so agreement also checks argument forwarding.
func native(item string, p []float64, single bool) (any, error) {
	suffix := ""
	if single {
		suffix = "F32"
	}
	functions := map[string]any{
		"rectangle": Rectangle, "rectangleF32": RectangleF32,
		"circle": Circle, "circleF32": CircleF32,
		"hollow_circle": HollowCircle, "hollow_circleF32": HollowCircleF32,
		"hollow_rectangle": HollowRectangle, "hollow_rectangleF32": HollowRectangleF32,
		"ellipse": Ellipse, "ellipseF32": EllipseF32,
		"hollow_ellipse": HollowEllipse, "hollow_ellipseF32": HollowEllipseF32,
		"triangle": Triangle, "triangleF32": TriangleF32,
		"trapezoid": Trapezoid, "trapezoidF32": TrapezoidF32,
		"regular_polygon": RegularPolygon, "regular_polygonF32": RegularPolygonF32,
		"circular_sector": CircularSector, "circular_sectorF32": CircularSectorF32,
		"circular_segment": CircularSegment, "circular_segmentF32": CircularSegmentF32,
		"semicircle": Semicircle, "semicircleF32": SemicircleF32,
		"i_shape": IShape, "i_shapeF32": IShapeF32,
		"i_shape_symmetric": IShapeSymmetric, "i_shape_symmetricF32": IShapeSymmetricF32,
		"channel": Channel, "channelF32": ChannelF32,
		"tee": Tee, "teeF32": TeeF32,
		"angle": Angle, "angleF32": AngleF32,
		"angle_equal": AngleEqual, "angle_equalF32": AngleEqualF32,
		"z_shape": ZShape, "z_shapeF32": ZShapeF32,
		"polygon": Polygon, "polygonF32": PolygonF32,
		"polygon_plastic": PolygonPlastic, "polygon_plasticF32": PolygonPlasticF32,
		"composite": Composite, "compositeF32": CompositeF32,
		"torsion_circle": TorsionCircle, "torsion_circleF32": TorsionCircleF32,
		"torsion_hollow_circle": TorsionHollowCircle, "torsion_hollow_circleF32": TorsionHollowCircleF32,
		"torsion_ellipse": TorsionEllipse, "torsion_ellipseF32": TorsionEllipseF32,
		"torsion_equilateral_triangle": TorsionEquilateralTriangle, "torsion_equilateral_triangleF32": TorsionEquilateralTriangleF32,
		"torsion_rectangle": TorsionRectangle, "torsion_rectangleF32": TorsionRectangleF32,
		"torsion_thin_wall_closed": TorsionThinWallClosed, "torsion_thin_wall_closedF32": TorsionThinWallClosedF32,
		"torsion_thin_wall_open_approx": TorsionThinWallOpenApprox, "torsion_thin_wall_open_approxF32": TorsionThinWallOpenApproxF32,
	}
	return invoke(item, functions[item+suffix], p)
}

func invoke(item string, function any, p []float64) (any, error) {
	f := reflect.ValueOf(function)
	args := make([]reflect.Value, f.Type().NumIn())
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
		case typ.Kind() == reflect.Uint32:
			args[i] = reflect.ValueOf(uint32(p[i]))
		default:
			args[i] = reflect.ValueOf(p[i]).Convert(typ)
		}
	}
	result := f.Call(args)
	if !result[1].IsNil() {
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
	for _, single := range []bool{false, true} {
		suffix := ""
		eps := 0x1p-52
		if single {
			suffix = "_f32"
			eps = 0x1p-23
		}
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
				var a any
				var ea error
				if single {
					q := make([]float32, len(p))
					for i, x := range p {
						q[i] = float32(x)
					}
					a, ea = pure(row[0], q)
				} else {
					a, ea = pure(row[0], p)
				}
				b, eb := native(row[0], p, single)
				if row[4] != "-" {
					if ea == nil || eb == nil || errorKind(ea) != row[4] || errorKind(eb) != row[4] {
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

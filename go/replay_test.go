package sections

// The fixture replay helpers: the port of tests/common/mod.rs, with the same routes O and P
// and the same tolerances (the rules are in the fixture headers and in that file).

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sections-rust/go/internal/fixture"
)

// fieldNames are the fields of Section, in the column order of the fixture.
var fieldNames = []string{
	"area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta", "rx", "ry", "r1", "r2",
	"c_left", "c_right", "c_bottom", "c_top", "zx_bottom", "zx_top", "zy_left", "zy_right", "zpx", "zpy",
}

// power is the exponent p of each field: inputs times 2 give the field times 2^p.
var power = [24]int{2, 1, 1, 4, 4, 4, 4, 4, 4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3}

var (
	torsionColumns = []string{"j"}
	plasticColumns = []string{"zpx", "zpy", "x_pna", "y_pna", "x_scale", "y_scale"}
)

// value is a number that can be absent (a fixture '-' or '*', or no plastic modulus).
type value struct {
	v  float64
	ok bool
}

// row is one data row of a fixture file; err is "" when the call gives a value.
type row struct {
	name, mask, err string
	params          []float64
	values          []value
	star            []bool // theta is not compared
	k               float64
}

// report counts the rows replayed; maxRatio is the largest route O error in units of k eps scale.
type report struct {
	rows, errorRows int
	maxRatio        float64
}

func isF32[T Float]() bool { return math.IsInf(float64(fromF64[T](math.MaxFloat64)), 1) }

func epsOf[T Float]() float64 {
	if isF32[T]() {
		return math.Ldexp(1, -23)
	}
	return math.Ldexp(1, -52)
}

// fileOf is the fixture file base (sections, torsion or plastic) of the type T.
func fileOf[T Float](base string) string {
	if isF32[T]() {
		return base + "_f32.tsv"
	}
	return base + ".tsv"
}

func number(t testing.TB, field string) float64 {
	v, err := strconv.ParseFloat(field, 64)
	if err != nil {
		t.Fatalf("bad number %q: %v", field, err)
	}
	return v
}

func parseRow(t testing.TB, f []string, columns int) row {
	r := row{name: f[1], mask: f[3]}
	if f[2] != "-" {
		p, err := fixture.Floats(f[2])
		if err != nil {
			t.Fatalf("%s: bad params %q: %v", f[1], f[2], err)
		}
		r.params = p
	}
	if f[4] != "-" {
		r.err = f[4]
	}
	for _, field := range f[5 : 5+columns] {
		v, ok, err := fixture.Float(field)
		if err != nil {
			t.Fatalf("%s: bad value %q: %v", f[1], field, err)
		}
		r.values = append(r.values, value{v, ok})
		r.star = append(r.star, field == "*")
	}
	if k := f[len(f)-1]; k != "-" {
		r.k = number(t, k)
	}
	return r
}

// rowsOf gives the rows of item in the fixture file.
func rowsOf(t testing.TB, file string, columns []string, item string) []row {
	tab, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	head := slices.Concat([]string{"item", "case", "params", "mask", "error"}, columns, []string{"k"})
	if !slices.Equal(tab.Columns, head) {
		t.Fatalf("%s: columns %v, want %v", file, tab.Columns, head)
	}
	rows := make([]row, 0, len(tab.Rows))
	for _, f := range tab.Rows {
		if f[0] == item {
			rows = append(rows, parseRow(t, f, len(columns)))
		}
	}
	return rows
}

// params gives the inputs of a row as T, each length times s (an area times s^2).
func params[T Float](r row, s float64) []T {
	out := make([]T, len(r.params))
	for i, v := range r.params {
		if i < len(r.mask) {
			switch r.mask[i] {
			case 'L':
				v *= s
			case 'Q':
				v = v * s * s
			}
		}
		out[i] = fromF64[T](v)
	}
	return out
}

// fields gives the fields of a section in the order of fieldNames.
func fields[T Float](s Section[T]) [24]value {
	var out [24]value
	for i, x := range [24]T{
		s.Area, s.Cx, s.Cy, s.Ixx, s.Iyy, s.Ixy, s.Polar, s.I1, s.I2, s.Theta, s.Rx, s.Ry, s.R1, s.R2,
		s.CLeft, s.CRight, s.CBottom, s.CTop, s.ZxBottom, s.ZxTop, s.ZyLeft, s.ZyRight, s.Zpx, s.Zpy,
	} {
		out[i] = value{float64(x), true}
	}
	if !s.HasZpx {
		out[22] = value{}
	}
	if !s.HasZpy {
		out[23] = value{}
	}
	return out
}

// errorText is the text of an error, as the fixture writes it.
func errorText(err error) string {
	var invalid *InvalidInputError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.Is(err, ErrTooFewVertices):
		return "TooFewVertices"
	case errors.Is(err, ErrZeroArea):
		return "ZeroArea"
	case errors.Is(err, ErrOutOfRange):
		return "OutOfRange"
	}
	return fmt.Sprint(err)
}

// over reports an error ratio that is over its tolerance, or is not a number.
func over(ratio float64) bool { return math.IsNaN(ratio) || ratio > 1 }

func wrap(d float64) float64 { return d - float64(math.Pi*math.Round(d/math.Pi)) }

// scales gives the check scale of each field (route O) from the fixture values o.
func scales(o []value) [24]float64 {
	var s [24]float64
	for i, v := range o {
		s[i] = math.Abs(v.v)
	}
	s[1] = math.Abs(o[1].v) + o[14].v + o[15].v
	s[2] = math.Abs(o[2].v) + o[16].v + o[17].v
	s[5] = o[6].v
	s[8] = o[7].v
	return s
}

func thetaScale(o []value) float64 { return 1 + (o[7].v+o[8].v)/(o[7].v-o[8].v) }

// failures collects the failed checks of one replay; at names the row.
type failures struct {
	at   string
	list []string
}

func (f *failures) add(format string, args ...any) {
	f.list = append(f.list, f.at+": "+fmt.Sprintf(format, args...))
}

// fieldRatio is the route O error of field i in units of its tolerance (sc: scales).
func fieldRatio(r row, i int, y value, sc [24]float64, e float64) float64 {
	o := r.values
	switch i {
	case 9:
		return math.Abs(wrap(y.v-o[i].v)) / (r.k * e * thetaScale(o))
	case 13:
		return math.Abs(float64(y.v*y.v)-float64(o[i].v*o[i].v)) / (r.k * e * o[12].v * o[12].v)
	}
	if tol := r.k * e * sc[i]; tol > 0 {
		return math.Abs(y.v-o[i].v) / tol
	}
	if y.v == o[i].v {
		return 0
	}
	return math.Inf(1)
}

func checkSection(r row, y [24]value, e float64, f *failures) float64 {
	sc, worst := scales(r.values), 0.0
	for i, name := range fieldNames {
		yv, ov := y[i], r.values[i]
		if i == 9 && r.star[i] || !yv.ok && !ov.ok {
			continue
		}
		if yv.ok != ov.ok {
			f.add("O: %s is %v, fixture %v", name, yv, ov)
			continue
		}
		ratio := fieldRatio(r, i, yv, sc, e)
		if !math.IsNaN(ratio) {
			worst = max(worst, ratio)
		}
		if over(ratio) {
			f.add("O: %s = %g, fixture %g (%.1f times the tolerance, k = %g)", name, yv.v, ov.v, ratio, r.k)
		}
	}
	return worst
}

// checkRelations is route P: the properties of one result.
func checkRelations(r row, y [24]value, e float64, f *failures) {
	var v [24]float64
	for i := range y {
		v[i] = y[i].v
		if !y[i].ok {
			v[i] = math.NaN()
		}
	}
	area, ixx, iyy, polar := v[0], v[3], v[4], v[6]
	i1, i2, theta := v[7], v[8], v[9]
	rel := func(what string, a, b, scale float64) {
		if over(math.Abs(a-b) / (r.k * e * scale)) {
			f.add("P: %s: %g vs %g", what, a, b)
		}
	}
	rel("polar = ixx + iyy", polar, ixx+iyy, polar)
	rel("i1 + i2 = ixx + iyy", i1+i2, ixx+iyy, polar)
	rel("rx^2 area = ixx", float64(v[10]*v[10]*area), ixx, ixx)
	rel("ry^2 area = iyy", float64(v[11]*v[11]*area), iyy, iyy)
	rel("zx_top c_top = ixx", float64(v[19]*v[17]), ixx, ixx)
	rel("zx_bottom c_bottom = ixx", float64(v[18]*v[16]), ixx, ixx)
	rel("zy_left c_left = iyy", float64(v[20]*v[14]), iyy, iyy)
	rel("zy_right c_right = iyy", float64(v[21]*v[15]), iyy, iyy)
	if math.IsNaN(i1) || math.IsNaN(i2) || i1 < i2 {
		f.add("P: i1 %g < i2 %g", i1, i2)
	}
	halfPi := math.Pi / 2
	if math.IsNaN(theta) || theta <= -halfPi-4*e || theta > halfPi+4*e {
		f.add("P: theta %g outside (-pi/2, pi/2]", theta)
	}
}

// checkScaled is the scale check of route P: y2 is the result with the inputs times 2.
func checkScaled(r row, y, y2 [24]value, e float64, f *failures) {
	sc := scales(r.values)
	for i, name := range fieldNames {
		a, b := y[i], y2[i]
		if i == 9 && r.star[i] || !a.ok && !b.ok {
			continue
		}
		if a.ok != b.ok {
			f.add("P: scale check of %s: %v vs %v", name, a, b)
			continue
		}
		scale := sc[i]
		switch i {
		case 9:
			scale = thetaScale(r.values)
		case 13:
			scale = r.values[12].v
		}
		factor := math.Ldexp(1, power[i])
		if over(math.Abs(b.v-float64(factor*a.v)) / (4 * e * factor * scale)) {
			f.add("P: scale check of %s: %g vs 2^%d * %g", name, b.v, power[i], a.v)
		}
	}
}

// replay runs the error rows and gives each value row to check.
func replay[T Float, V any](t testing.TB, base string, columns []string, item string,
	call func([]T) (V, error), check func(r row, y V, f *failures) float64,
) report {
	t.Helper()
	file := fileOf[T](base)
	var rep report
	var f failures
	for _, r := range rowsOf(t, file, columns, item) {
		rep.rows++
		f.at = fmt.Sprintf("%s %v", r.name, r.params)
		y, err := call(params[T](r, 1))
		switch {
		case r.err != "":
			rep.errorRows++
			if err == nil {
				f.add("expected %s, got the value %v", r.err, y)
			} else if errorText(err) != r.err {
				f.add("expected %s, got %v", r.err, err)
			}
		case err != nil:
			f.add("error %v", err)
		default:
			rep.maxRatio = max(rep.maxRatio, check(r, y, &f))
		}
	}
	if rep.rows == 0 {
		t.Errorf("%s: no rows for %s", file, item)
	}
	if len(f.list) > 0 {
		t.Errorf("%s %s: %d failed checks:\n%s", file, item, len(f.list), strings.Join(f.list, "\n"))
	}
	return rep
}

// replaySections replays every row of item in the sections fixture file of T through f.
func replaySections[T Float](t testing.TB, item string, f func(p []T) (Section[T], error)) report {
	t.Helper()
	e := epsOf[T]()
	return replay(t, "sections", fieldNames, item, f, func(r row, s Section[T], out *failures) float64 {
		y := fields(s)
		worst := checkSection(r, y, e, out)
		checkRelations(r, y, e, out)
		if s2, err := f(params[T](r, 2)); err != nil {
			out.add("P: scaled inputs give %v", err)
		} else {
			checkScaled(r, y, fields(s2), e, out)
		}
		return worst
	})
}

// replayTorsion is the same for the torsion files: |y - j| <= k eps j, and j times 16.
func replayTorsion[T Float](t testing.TB, item string, f func(p []T) (T, error)) report {
	t.Helper()
	e := epsOf[T]()
	return replay(t, "torsion", torsionColumns, item, f, func(r row, v T, out *failures) float64 {
		y, o := float64(v), r.values[0].v
		ratio := math.Abs(y-o) / (r.k * e * o)
		if over(ratio) {
			out.add("O: j = %g, fixture %g (k = %g)", y, o, r.k)
		}
		y2, err := f(params[T](r, 2))
		if err != nil || !(math.Abs(float64(y2)-float64(16*y)) <= 4*e*16*o) {
			out.add("P: scale check gives %v, %v", y2, err)
		}
		return ratio
	})
}

func plasticValues[T Float](p Plastic[T]) [4]float64 {
	return [4]float64{float64(p.Zpx), float64(p.Zpy), float64(p.XPna), float64(p.YPna)}
}

// replayPlastic is the same for the plastic files: the moduli within k eps |o|, the axes
// within k eps scale; the scale check: moduli times 8, axes times 2.
func replayPlastic[T Float](t testing.TB, item string, f func(p []T) (Plastic[T], error)) report {
	t.Helper()
	e := epsOf[T]()
	return replay(t, "plastic", plasticColumns, item, f, func(r row, p Plastic[T], out *failures) float64 {
		o, y, worst := r.values, plasticValues(p), 0.0
		scale := [4]float64{math.Abs(o[0].v), math.Abs(o[1].v), o[4].v, o[5].v}
		for i, name := range plasticColumns[:4] {
			ratio := math.Abs(y[i]-o[i].v) / (r.k * e * scale[i])
			if !math.IsNaN(ratio) {
				worst = max(worst, ratio)
			}
			if over(ratio) {
				out.add("O: %s = %g, fixture %g (%.1f times the tolerance, k = %g)", name, y[i], o[i].v, ratio, r.k)
			}
		}
		p2, err := f(params[T](r, 2))
		if err != nil {
			out.add("P: scaled inputs give %v", err)
			return worst
		}
		y2 := plasticValues(p2)
		for i, name := range plasticColumns[:4] {
			factor := 2.0
			if i < 2 {
				factor = 8
			}
			if over(math.Abs(y2[i]-float64(factor*y[i])) / (4 * r.k * e * factor * scale[i])) {
				out.add("P: scale check of %s", name)
			}
		}
		return worst
	})
}

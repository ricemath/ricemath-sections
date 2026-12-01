package sections

// The fixture replay helpers: the port of tests/common/mod.rs, with the same routes O and P
// and the same tolerances (the rules are in the fixture headers and in that file).

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sections-rust/go/internal/fixture"
)

// The value columns; fieldNames are the fields of Section in the order of fields.
var (
	fieldNames = strings.Fields("area cx cy ixx iyy ixy polar i1 i2 theta rx ry r1 r2 " +
		"c_left c_right c_bottom c_top zx_bottom zx_top zy_left zy_right zpx zpy")
	torsionColumns = []string{"j"}
	plasticColumns = strings.Fields("zpx zpy x_pna y_pna x_scale y_scale")
	// power is the exponent p of each field: inputs times 2 give the field times 2^p.
	power = [24]int{2, 1, 1, 4, 4, 4, 4, 4, 4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3}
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
	noTheta         bool // theta is '*': it is not compared
	k               float64
}

// report counts the rows replayed; maxRatio is the largest route O error in units of its tolerance.
type report struct {
	rows, errorRows int
	maxRatio        float64
}

func isF32[T Float]() bool { return math.IsInf(float64(fromF64[T](math.MaxFloat64)), 1) }

// fileOf is the fixture file base (sections, torsion or plastic) of the type T.
func fileOf[T Float](base string) string {
	if isF32[T]() {
		return base + "_f32.tsv"
	}
	return base + ".tsv"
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
	number := func(field string) value {
		v, ok, err := fixture.Float(field)
		if err != nil {
			t.Fatalf("%s: bad number %q: %v", file, field, err)
		}
		return value{v, ok}
	}
	var rows []row
	for _, f := range tab.Rows {
		if f[0] != item {
			continue
		}
		r := row{name: f[1], mask: f[3], k: number(f[len(f)-1]).v}
		if f[2] != "-" {
			if r.params, err = fixture.Floats(f[2]); err != nil {
				t.Fatalf("%s: bad params %q: %v", f[1], f[2], err)
			}
		}
		if f[4] != "-" {
			r.err = f[4]
		}
		for _, field := range f[5 : 5+len(columns)] {
			r.values = append(r.values, number(field))
		}
		r.noTheta = len(columns) > 9 && f[5+9] == "*"
		rows = append(rows, r)
	}
	return rows
}

// params gives the inputs of a row as T, each length times s (an area times s^2).
func params[T Float](r row, s float64) []T {
	out := make([]T, len(r.params))
	for i, v := range r.params {
		if i < len(r.mask) && r.mask[i] == 'L' {
			v *= s
		} else if i < len(r.mask) && r.mask[i] == 'Q' {
			v = v * s * s
		}
		out[i] = fromF64[T](v)
	}
	return out
}

// fields gives the fields of a section in the order of fieldNames.
func fields[T Float](s Section[T]) (out [24]value) {
	for i, x := range [24]T{
		s.Area, s.Cx, s.Cy, s.Ixx, s.Iyy, s.Ixy, s.Polar, s.I1, s.I2, s.Theta, s.Rx, s.Ry, s.R1, s.R2,
		s.CLeft, s.CRight, s.CBottom, s.CTop, s.ZxBottom, s.ZxTop, s.ZyLeft, s.ZyRight, s.Zpx, s.Zpy,
	} {
		out[i] = value{float64(x), i < 22 || i == 22 && s.HasZpx || i == 23 && s.HasZpy}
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
func scales(o []value) (s [24]float64) {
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
	at    string
	list  []string
	worst float64 // the largest route O ratio
}

func (f *failures) add(format string, args ...any) {
	f.list = append(f.list, f.at+": "+fmt.Sprintf(format, args...))
}

// routeO records the ratio of one route O error to its tolerance.
func (f *failures) routeO(name string, y, o, ratio, k float64) {
	if !math.IsNaN(ratio) {
		f.worst = max(f.worst, ratio)
	}
	if over(ratio) {
		f.add("O: %s = %g, fixture %g (%.1f times the tolerance, k = %g)", name, y, o, ratio, k)
	}
}

// scaled is the scale check of one number: y2 (inputs times 2) is factor * y within tol.
func (f *failures) scaled(name string, y, y2, factor, tol float64) {
	if over(math.Abs(y2-float64(factor*y)) / tol) {
		f.add("P: scale check of %s: %g vs %g * %g", name, y2, factor, y)
	}
}

// checkSection is route O for every field.
func checkSection(r row, y [24]value, e float64, f *failures) {
	o, sc := r.values, scales(r.values)
	for i, name := range fieldNames {
		a, b := y[i], o[i]
		if i == 9 && r.noTheta || !a.ok && !b.ok {
			continue
		}
		if a.ok != b.ok {
			f.add("O: %s is %v, fixture %v", name, a, b)
			continue
		}
		var diff, tol float64
		switch i {
		case 9:
			diff, tol = math.Abs(wrap(a.v-b.v)), r.k*e*thetaScale(o)
		case 13:
			diff, tol = math.Abs(float64(a.v*a.v)-float64(b.v*b.v)), r.k*e*o[12].v*o[12].v
		default:
			diff, tol = math.Abs(a.v-b.v), r.k*e*sc[i]
		}
		ratio := diff / tol
		if tol <= 0 && a.v == b.v {
			ratio = 0
		}
		f.routeO(name, a.v, b.v, ratio, r.k)
	}
}

// checkRelations is route P: the properties of one result.
func checkRelations(r row, y [24]value, e float64, f *failures) {
	area, ixx, iyy, polar := y[0].v, y[3].v, y[4].v, y[6].v
	i1, i2, theta := y[7].v, y[8].v, y[9].v
	rel := func(what string, a, b, scale float64) {
		if over(math.Abs(a-b) / (r.k * e * scale)) {
			f.add("P: %s: %g vs %g", what, a, b)
		}
	}
	rel("polar = ixx + iyy", polar, ixx+iyy, polar)
	rel("i1 + i2 = ixx + iyy", i1+i2, ixx+iyy, polar)
	rel("rx^2 area = ixx", float64(y[10].v*y[10].v*area), ixx, ixx)
	rel("ry^2 area = iyy", float64(y[11].v*y[11].v*area), iyy, iyy)
	rel("zx_top c_top = ixx", float64(y[19].v*y[17].v), ixx, ixx)
	rel("zx_bottom c_bottom = ixx", float64(y[18].v*y[16].v), ixx, ixx)
	rel("zy_left c_left = iyy", float64(y[20].v*y[14].v), iyy, iyy)
	rel("zy_right c_right = iyy", float64(y[21].v*y[15].v), iyy, iyy)
	if math.IsNaN(i1) || math.IsNaN(i2) || i1 < i2 {
		f.add("P: i1 %g < i2 %g", i1, i2)
	}
	if math.IsNaN(theta) || theta <= -math.Pi/2-4*e || theta > math.Pi/2+4*e {
		f.add("P: theta %g outside (-pi/2, pi/2]", theta)
	}
}

// checkScaled is the scale check of route P: y2 is the result with the inputs times 2.
func checkScaled(r row, y, y2 [24]value, e float64, f *failures) {
	sc := scales(r.values)
	sc[9], sc[13] = thetaScale(r.values), r.values[12].v
	for i, name := range fieldNames {
		a, b := y[i], y2[i]
		if i == 9 && r.noTheta || !a.ok && !b.ok {
			continue
		}
		if a.ok != b.ok {
			f.add("P: scale check of %s: %v vs %v", name, a, b)
			continue
		}
		factor := math.Ldexp(1, power[i])
		f.scaled(name, a.v, b.v, factor, 4*e*factor*sc[i])
	}
}

// replay runs the error rows and gives each value row, with the epsilon of T, to check.
func replay[T Float, V any](t testing.TB, base string, columns []string, item string,
	call func([]T) (V, error), check func(r row, y V, e float64, f *failures),
) report {
	t.Helper()
	file, e := fileOf[T](base), math.Ldexp(1, -52)
	if isF32[T]() {
		e = math.Ldexp(1, -23)
	}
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
			check(r, y, e, &f)
		}
	}
	if rep.rows == 0 {
		t.Errorf("%s: no rows for %s", file, item)
	}
	if len(f.list) > 0 {
		t.Errorf("%s %s: %d failed checks:\n%s", file, item, len(f.list), strings.Join(f.list, "\n"))
	}
	rep.maxRatio = f.worst
	return rep
}

// replaySections replays every row of item in the sections fixture file of T through f.
func replaySections[T Float](t testing.TB, item string, f func(p []T) (Section[T], error)) report {
	t.Helper()
	return replay(t, "sections", fieldNames, item, f, func(r row, s Section[T], e float64, out *failures) {
		y := fields(s)
		checkSection(r, y, e, out)
		checkRelations(r, y, e, out)
		if s2, err := f(params[T](r, 2)); err != nil {
			out.add("P: scaled inputs give %v", err)
		} else {
			checkScaled(r, y, fields(s2), e, out)
		}
	})
}

// replayTorsion is the same for the torsion files: |y - j| <= k eps j, and j times 16.
func replayTorsion[T Float](t testing.TB, item string, f func(p []T) (T, error)) report {
	t.Helper()
	return replay(t, "torsion", torsionColumns, item, f, func(r row, v T, e float64, out *failures) {
		y, o := float64(v), r.values[0].v
		out.routeO("j", y, o, math.Abs(y-o)/(r.k*e*o), r.k)
		if y2, err := f(params[T](r, 2)); err != nil {
			out.add("P: scaled inputs give %v", err)
		} else {
			out.scaled("j", y, float64(y2), 16, 4*e*16*o)
		}
	})
}

// replayPlastic is the same for the plastic files: the moduli within k eps |o|, the axes
// within k eps scale; the scale check: moduli times 8, axes times 2.
func replayPlastic[T Float](t testing.TB, item string, f func(p []T) (Plastic[T], error)) report {
	t.Helper()
	values := func(p Plastic[T]) [4]float64 {
		return [4]float64{float64(p.Zpx), float64(p.Zpy), float64(p.XPna), float64(p.YPna)}
	}
	return replay(t, "plastic", plasticColumns, item, f, func(r row, p Plastic[T], e float64, out *failures) {
		o, y := r.values, values(p)
		scale := [4]float64{math.Abs(o[0].v), math.Abs(o[1].v), o[4].v, o[5].v}
		for i, name := range plasticColumns[:4] {
			out.routeO(name, y[i], o[i].v, math.Abs(y[i]-o[i].v)/(r.k*e*scale[i]), r.k)
		}
		p2, err := f(params[T](r, 2))
		if err != nil {
			out.add("P: scaled inputs give %v", err)
			return
		}
		y2 := values(p2)
		for i, factor := range []float64{8, 8, 2, 2} {
			out.scaled(plasticColumns[i], y[i], y2[i], factor, 4*r.k*e*factor*scale[i])
		}
	})
}

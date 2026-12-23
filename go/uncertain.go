package sections

import (
	"math"
	"strconv"
)

// Measured is a measured number: a value and its standard deviation (0 is exact).
// Give one for each real input of a function with the ending U, in the order of the plain
// function. A literal Measured[T]{Value: v, StdDev: s} is checked by the function that
// receives it; NewMeasured checks it at once.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured makes a Measured number. It gives a *BadStdDevError when stdDev is negative,
// infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !validStdDev(float64(stdDev)) {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

// Exact makes a Measured number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Warning tells that a result is complete but near a limit of an input or a seam.
type Warning struct {
	// Kind is "near_limit".
	Kind string
	// Input is the name of the input.
	Input string
}

// String gives the warning as "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a result with its standard deviation. When the output is unavailable, Value
// and StdDev are NaN and Err gives the reason (an *UnavailableError). Value has the same bits
// as the plain result.
type Uncertain[T Float] struct {
	Value, StdDev T
	// Warning is nil, or names the input that is near its limit.
	Warning *Warning
	// Err is nil, or an *UnavailableError.
	Err error
}

// String shows the value, the standard deviation and a warning.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := strconv.FormatFloat(float64(u.Value), 'g', -1, 64) + " +/- " + strconv.FormatFloat(float64(u.StdDev), 'g', -1, 64)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate form with one output: the output and the full
// gradient (the partial derivative for every input, also for an exact input).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN. Input is
// empty when unknown.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not square, not symmetric, has a
// diagonal other than 1, or is not positive semidefinite.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no correct standard deviation (or every output).
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

var errNotFinite = &UnavailableError{"the derivative or std_dev is not finite"}

func validStdDev(s float64) bool { return s >= 0 && !math.IsInf(s, 0) }

// prepared holds the inputs of a propagation in float64.
type prepared struct {
	v, sd []float64
	r     [][]float64 // nil: identity
}

const corrTol = 1e-12

// prep checks the lengths, the standard deviations and the correlation matrix.
func prep[T Float](values, stdDev []T, corr [][]T, names []string) (prepared, error) {
	n := len(names)
	if len(values) != n {
		return prepared{}, &InvalidInputError{"values", "must have " + strconv.Itoa(n) + " entries"}
	}
	if len(stdDev) != n {
		return prepared{}, &InvalidInputError{"stdDev", "must have " + strconv.Itoa(n) + " entries"}
	}
	p := prepared{v: make([]float64, n), sd: make([]float64, n)}
	for i, name := range names {
		s := float64(stdDev[i])
		if !validStdDev(s) { // NaN fails s >= 0
			return prepared{}, &BadStdDevError{name}
		}
		p.v[i], p.sd[i] = float64(values[i]), s
	}
	if corr == nil {
		return p, nil
	}
	if len(corr) != n {
		return prepared{}, &BadCorrelationError{"is not square"}
	}
	p.r = make([][]float64, n)
	for i, row := range corr {
		if len(row) != n {
			return prepared{}, &BadCorrelationError{"is not square"}
		}
		p.r[i] = make([]float64, n)
		for j, x := range row {
			p.r[i][j] = float64(x)
		}
	}
	if err := checkCorr(p.r); err != nil {
		return prepared{}, err
	}
	return p, nil
}

// checkCorr refuses a matrix that is not symmetric, has a diagonal other than 1 or is not
// positive semidefinite (Cholesky with a tolerance).
func checkCorr(r [][]float64) error {
	n := len(r)
	for i := range n {
		for j := range n {
			d := r[i][j] - r[j][i]
			if math.IsNaN(d) || math.Abs(d) > corrTol {
				return &BadCorrelationError{"is not symmetric"}
			}
		}
		d := r[i][i] - 1
		if math.IsNaN(d) || math.Abs(d) > corrTol {
			return &BadCorrelationError{"has a diagonal other than 1"}
		}
	}
	notPSD := &BadCorrelationError{"is not positive semidefinite"}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := r[j][j]
		for _, x := range l[j][:j] {
			d -= float64(x * x)
		}
		if d < -1e-9 {
			return notPSD
		}
		piv := 0.0
		if d > corrTol {
			piv = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := range j {
				s -= float64(l[i][k] * l[j][k])
			}
			if piv > 0 {
				l[i][j] = s / piv
			} else if math.Abs(s) > 1e-9 {
				return notPSD
			}
		}
		l[j][j] = piv
	}
	return nil
}

// stdOf gives the standard deviation sqrt(sum g[i] g[j] u[i] u[j] r[i][j]) (never below 0).
func (p prepared) stdOf(g []float64) float64 {
	s := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case p.r != nil:
				rij = p.r[i][j]
			case i == j:
				rij = 1
			}
			//nolint:gosec // g and p.sd have the length checked by prep.
			s += float64(float64(g[i]*g[j]) * float64(p.sd[i]*p.sd[j]) * rij)
		}
	}
	if s > 0 {
		return math.Sqrt(s)
	}
	return 0
}

func nearLimit(input string) *Warning { return &Warning{"near_limit", input} }

// nearZero is true when value - 2 sd reaches 0 (the lower end of a positive range).
func nearZero(value, sd float64) bool { return value-2*sd <= 0 }

// finishOut builds an output from a value and a standard deviation.
func finishOut[T Float](value T, sd float64, w *Warning) Uncertain[T] {
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		nan := T(math.NaN())
		return Uncertain[T]{Value: nan, StdDev: nan, Err: errNotFinite}
	}
	return Uncertain[T]{Value: value, StdDev: T(sd), Warning: w}
}

func gradientOf[T Float](g []float64) []T {
	out := make([]T, len(g))
	for i, x := range g {
		out[i] = T(x)
	}
	return out
}

// single builds the result of a function with one output.
func single[T Float](value T, g []float64, sd float64, w *Warning) (Propagated[T], error) {
	for _, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return Propagated[T]{}, errNotFinite
		}
	}
	out := finishOut(value, sd, w)
	if out.Err != nil {
		return Propagated[T]{}, out.Err
	}
	return Propagated[T]{Output: out, Gradient: gradientOf[T](g)}, nil
}

// split gives the values and standard deviations of Measured arguments.
func split[T Float](ms ...Measured[T]) (v, s []T) {
	v, s = make([]T, len(ms)), make([]T, len(ms))
	for i, m := range ms {
		v[i], s[i] = m.Value, m.StdDev
	}
	return v, s
}

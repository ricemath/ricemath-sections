package sections

import "math"

func checkLength[T Float](name string, v T) error {
	if !isFinite(v) || v <= 0 {
		return &InvalidInputError{name, "must be finite and greater than 0"}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}

func checkLess[T Float](name string, v, bound T) error {
	if !(v < bound) {
		return &InvalidInputError{name, "must be less than the dimension that holds it"}
	}
	return nil
}

func checkWall[T Float](name string, t, dim T) error {
	if !(t+t < dim) {
		return &InvalidInputError{name, "must be less than half of the dimension it sits in"}
	}
	return nil
}

func positive[T Float](name string, v T) (T, error) {
	minimum := math.Ldexp(1, -1022)
	// This conversion also detects named types with underlying type float32.
	if fromF64[T](math.MaxFloat64) == T(math.Inf(1)) {
		minimum = math.Ldexp(1, -126)
	}
	if !isFinite(v) || float64(v) < minimum {
		return 0, &OutOfRangeError{name}
	}
	return v, nil
}

func finite[T Float](name string, v T) (T, error) {
	if !isFinite(v) {
		return 0, &OutOfRangeError{name}
	}
	return v, nil
}
func isFinite[T Float](v T) bool { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }

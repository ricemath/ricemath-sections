package sections

import "math"

// TorsionCircle gives the St. Venant constant of a circle of full diameter.
func TorsionCircle[T Float](diameter T) (T, error) {
	if err := checkLength("diameter", diameter); err != nil {
		return 0, err
	}
	return positive("j", piOf[T]()/32*(diameter*diameter)*(diameter*diameter))
}

// TorsionHollowCircle gives the constant of a circular tube using a factored form.
func TorsionHollowCircle[T Float](diameter, thickness T) (T, error) {
	if err := checkLength("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkLength("thickness", thickness); err != nil {
		return 0, err
	}
	if err := checkWall("thickness", thickness, diameter); err != nil {
		return 0, err
	}
	di := diameter - 2*thickness
	return positive("j", piOf[T]()/8*thickness*(diameter-thickness)*(T(diameter*diameter)+T(di*di)))
}

// TorsionEllipse gives the constant of an ellipse with full width and height.
func TorsionEllipse[T Float](width, height T) (T, error) {
	if err := checkLength("width", width); err != nil {
		return 0, err
	}
	if err := checkLength("height", height); err != nil {
		return 0, err
	}
	a, b := width/2, height/2
	t := a * b
	return positive("j", piOf[T]()*t*(t*t/(T(a*a)+T(b*b))))
}

// TorsionEquilateralTriangle gives the constant of an equilateral triangle.
func TorsionEquilateralTriangle[T Float](side T) (T, error) {
	if err := checkLength("side", side); err != nil {
		return 0, err
	}
	return positive("j", sqrt(T(3))*(side*side)*(side*side)/80)
}

// TorsionRectangle evaluates the exact series using its exponentially decaying tail.
func TorsionRectangle[T Float](width, height T) (T, error) {
	if err := checkLength("width", width); err != nil {
		return 0, err
	}
	if err := checkLength("height", height); err != nil {
		return 0, err
	}
	big, small := max(width, height), min(width, height)
	lambda5 := fromF64[T](1.0045237627951396)
	limit := fromF64[T](8.673617379884035e-19) * lambda5
	var tail T
	for n := 1; n <= 4001; n += 2 {
		nf, n64 := T(n), float64(n)
		x := nf * piOf[T]() * big / (2 * small)
		n5 := T((n64 * n64) * (n64 * n64) * n64)
		term := 2 / (T(math.Exp(float64(2*x))) + 1) / n5
		tail += term
		if term <= limit {
			break
		}
	}
	pi := piOf[T]()
	pi2 := pi * pi
	bracket := T(1)/3 - T(64/(pi2*pi2*pi)*(small/big)*(lambda5-tail))
	return positive("j", big*small*small*small*bracket)
}

// TorsionThinWallClosed applies the closed-wall formula to [length, thickness] segments.
func TorsionThinWallClosed[T Float](enclosedArea T, segments [][2]T) (T, error) {
	if err := checkLength("enclosed_area", enclosedArea); err != nil {
		return 0, err
	}
	if err := checkSegments(segments); err != nil {
		return 0, err
	}
	var sum T
	for _, s := range segments {
		sum += s[0] / s[1]
	}
	return positive("j", 4*enclosedArea*enclosedArea/sum)
}

// TorsionThinWallOpenApprox sums length*thickness^3/3 for thin open walls.
func TorsionThinWallOpenApprox[T Float](segments [][2]T) (T, error) {
	if err := checkSegments(segments); err != nil {
		return 0, err
	}
	var sum T
	for _, s := range segments {
		sum += T(s[0] * s[1] * s[1] * s[1])
	}
	return positive("j", sum/3)
}

func checkSegments[T Float](segments [][2]T) error {
	if len(segments) == 0 {
		return &InvalidInputError{Name: "segments", Reason: "must not be empty"}
	}
	for _, s := range segments {
		for _, v := range s {
			if err := checkLength("segments", v); err != nil {
				return err
			}
		}
	}
	return nil
}

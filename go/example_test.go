package sections_test

import (
	"errors"
	"fmt"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

func ExampleNewHollowCircle() {
	pipe, err := sections.NewHollowCircle(100.0, 5.0)
	if err != nil {
		panic(err)
	}
	s, err := pipe.Section()
	if err != nil {
		panic(err)
	}
	fmt.Printf("pipe: area=%.10g ixx=%.10g zx_top=%.10g zpx=%.10g\n", s.Area, s.Ixx, s.ZxTop, s.Zpx)
	// Output:
	// pipe: area=1492.25651 ixx=1688115.177 zx_top=33762.30355 zpx=45166.66667
}

func ExampleNewIShapeSymmetric() {
	beam, err := sections.NewIShapeSymmetric[float32](10, 6, 1, 0.5)
	if err != nil {
		panic(err)
	}
	s, err := beam.Section()
	if err != nil {
		panic(err)
	}
	fmt.Printf("i_shape f32: area=%.10g ixx=%.10g zpx=%.10g\n", s.Area, s.Ixx, s.Zpx)
	// Output:
	// i_shape f32: area=16 ixx=265.333313 zpx=62
}

func ExamplePolygon() {
	// An L outline, with the closing edge implied.
	s, err := sections.Polygon([][2]float64{{0, 0}, {4, 0}, {4, 1}, {1, 1}, {1, 6}, {0, 6}})
	if err != nil {
		panic(err)
	}
	fmt.Printf("L polygon: area=%.10g cx=%.10g cy=%.10g has_zpx=%t\n", s.Area, s.Cx, s.Cy, s.HasZpx)
	// Output:
	// L polygon: area=9 cx=1.166666667 cy=2.166666667 has_zpx=false
}

func ExampleComposite() {
	// docs:start
	outer, err := sections.NewRectangle(4.0, 6.0)
	if err != nil {
		panic(err)
	}
	hole, err := sections.NewRectangle(2.0, 2.0)
	if err != nil {
		panic(err)
	}
	solid, err := outer.Section()
	if err != nil {
		panic(err)
	}
	void, err := hole.Section()
	if err != nil {
		panic(err)
	}
	c := sections.NewComposite[float64]()
	if err := c.Add(solid, 0, 0, 0, 1); err != nil {
		panic(err)
	}
	// Move the hole to (1, 2), without turning it; negative weight removes it.
	if err := c.Add(void, 1, 2, 0, -1); err != nil {
		panic(err)
	}
	s, err := c.Section()
	if err != nil {
		panic(err)
	}
	fmt.Printf("composite: area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
	// docs:end

	// Output:
	// composite: area=20 cy=3 ixx=70.66666667
}

func ExampleTorsionRectangle() {
	j, err := sections.TorsionRectangle(4.0, 6.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("torsion rectangle: j=%.10g\n", j)
	// Output:
	// torsion rectangle: j=75.17211221
}

func Example_errors() {
	// docs:start
	_, err := sections.NewRectangle(-1.0, 2.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sections.ErrInvalidInput))
	var invalid *sections.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("name=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// name=width reason=must be finite and greater than 0
	// invalid input width: must be finite and greater than 0
}

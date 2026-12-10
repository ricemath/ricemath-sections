# sections

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sections.svg)](https://pkg.go.dev/ricemath.com/sections)

This package calculates the properties of plane cross sections: area, centroid, second moments of area, principal axes, section moduli and the St. Venant torsion constant. It is a port of the Rust crate in the same repository.

## Install

```sh
go get ricemath.com/sections@latest
```

The module needs the Go version of the `go` line of [go.mod](go.mod) (Go 1.24) or later.
It needs no cgo and no other module. It uses the standard library only.
See [INSTALL.md](INSTALL.md) for more.

## Example

```go
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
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
}
```

```text
composite: area=20 cy=3 ixx=70.66666667
```

## Functions

| Item | Use |
|---|---|
| `Float`, `Shape`, `Section`, `Plastic`, `Moments`, `Principal` | Number type, shape interface and result types. |
| `NewRectangle`, `NewCircle` | Solid rectangle and circle. |
| `NewHollowCircle`, `NewHollowRectangle` | Pipe and box. |
| `NewEllipse`, `NewHollowEllipse` | Ellipse and hollow ellipse. |
| `NewTriangle`, `NewTrapezoid` | Triangle and isosceles trapezoid. |
| `NewRegularPolygon` | Regular polygon. |
| `NewCircularSector`, `NewSemicircle`, `NewCircularSegment` | Circular sector, semicircle and circular segment. |
| `NewIShape`, `NewIShapeSymmetric` | I section with unequal or equal flanges. |
| `NewChannel`, `NewTee` | Channel and tee. |
| `NewAngle`, `NewAngleEqual` | Angle section with unequal or equal legs. |
| `NewZShape` | Z section. |
| `NewComposite`, `Composite.Add` | Composite section of weighted parts. |
| `Polygon`, `PolygonPlastic` | Properties of a simple polygon. |
| `Shift`, `Rotate`, `PrincipalOf` | Parallel-axis shift, rotation and principal axes. |
| `TorsionCircle`, `TorsionHollowCircle`, `TorsionEllipse`, `TorsionEquilateralTriangle`, `TorsionRectangle` | Torsion constant of a solid shape. |
| `TorsionThinWallClosed`, `TorsionThinWallOpenApprox` | Torsion constant of a thin-walled section. |
| `Version` | Version of the package. |

Each constructor returns the shape and an error. Call `Section()` on the shape to get the `Section` and a second error.
The warping constants of the Rust crate have no Go function.

## Errors

Use `errors.Is` with `ErrInvalidInput`, `ErrTooFewVertices`, `ErrZeroArea` and `ErrOutOfRange`.
Use `errors.As` with `*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError` or `*OutOfRangeError` to read the details.
The text of each error is the same as the `Display` text of the Rust `Error`.

## Accuracy

Go results agree with the Rust results within the tolerances of the fixtures in `testdata/fixtures`. They are not equal in every bit.
Go math functions such as `math.Sin` and `math.Atan2` can give other last bits than the Rust libm.
For `float32`, the math calls run in `float64` and round once.
The tests replay the fixture files in `float64` and `float32`.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`.
The version is the version of the Rust crate.
Version 0 makes no promise of stability.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/sections
- https://github.com/ricemath/ricemath-sections/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

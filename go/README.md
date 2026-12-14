# sections, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sections.svg)](https://pkg.go.dev/ricemath.com/sections)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The Go package `ricemath.com/sections` is a port of the Rust crate in the same repository. It uses the Go standard library only. It needs no cgo.

## Install

The Go module is not released yet. `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections/go
go test ./...
```

To use it in your own module, point your module at the checkout:

```sh
go mod edit -require=ricemath.com/sections@v0.0.0 -replace=ricemath.com/sections=/path/to/ricemath-sections/go
```

- **Go version:** Go 1.24 or later (the `go` line of [go.mod](https://github.com/ricemath/ricemath-sections/blob/main/go/go.mod)).
- **Platforms:** the package is pure Go. It builds for linux/amd64, linux/arm64, linux/s390x, darwin/arm64, windows/amd64 and js/wasm.
- **Import line:** `import sections "ricemath.com/sections"`

## Quick start

This program gets a result. It builds a 4 by 6 rectangle with a 2 by 2 hole, and prints the area, the centroid height and the second moment:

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

This program shows an error. The width 0 is not valid. The program tests the error with `errors.Is` and reads its fields with `errors.As`:

```go
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewRectangle(0.0, 6.0)
	fmt.Println(err)
	fmt.Println(errors.Is(err, sections.ErrInvalidInput))
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, "|", bad.Reason)
	}
}
```

```text
invalid input width: must be finite and greater than 0
true
width | must be finite and greater than 0
```

## Functions

Each constructor returns the shape and an `error`. Call `Section()` on the shape to get the numbers. Every function has a type parameter `T`, which is `float32` or `float64`. The examples below use `float64`, and need these imports:

```go
import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)
```

| Function | Use |
|---|---|
| [`Shape.Section`](#shapesection) | Gives all the section numbers of a shape that you made. |
| [`NewRectangle`](#newrectangle) | Makes a solid rectangle. |
| [`NewCircle`](#newcircle) | Makes a solid round bar. |
| [`NewHollowCircle`](#newhollowcircle) | Makes a round pipe. |
| [`NewHollowRectangle`](#newhollowrectangle) | Makes a rectangular tube with sharp corners. |
| [`NewEllipse`](#newellipse) | Makes a solid oval. |
| [`NewHollowEllipse`](#newhollowellipse) | Makes an oval tube. |
| [`NewTriangle`](#newtriangle) | Makes a triangle. |
| [`NewTrapezoid`](#newtrapezoid) | Makes a trapezoid with two parallel edges. |
| [`NewRegularPolygon`](#newregularpolygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`NewCircularSector`](#newcircularsector) | Makes a pie slice of a disc. |
| [`NewSemicircle`](#newsemicircle) | Makes a half disc. |
| [`NewCircularSegment`](#newcircularsegment) | Makes the cap of a disc that a straight cut leaves. |
| [`NewIShape`](#newishape) | Makes an I beam whose top and bottom flanges can differ. |
| [`NewIShapeSymmetric`](#newishapesymmetric) | Makes an I beam with two equal flanges. |
| [`NewChannel`](#newchannel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`NewTee`](#newtee) | Makes a T shape: one flange on top of a stem. |
| [`NewAngle`](#newangle) | Makes an L-shaped angle with two legs that can differ. |
| [`NewAngleEqual`](#newangleequal) | Makes an L-shaped angle with two equal legs. |
| [`NewZShape`](#newzshape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`Rectangle.Width`](#rectanglewidth) | Tells you the width that the shape stores. |
| [`Rectangle.Height`](#rectangleheight) | Tells you the height that the shape stores. |
| [`Circle.Diameter`](#circlediameter) | Tells you the diameter that the shape stores. |
| [`HollowCircle.Diameter`](#hollowcirclediameter) | Tells you the outer diameter that the shape stores. |
| [`HollowCircle.Thickness`](#hollowcirclethickness) | Tells you the wall thickness that the shape stores. |
| [`CircularSector.Radius`](#circularsectorradius) | Tells you the radius that the shape stores. |
| [`CircularSector.HalfAngle`](#circularsectorhalfangle) | Tells you the half angle that the shape stores. |
| [`Semicircle.Diameter`](#semicirclediameter) | Tells you the diameter that the shape stores. |
| [`CircularSegment.Radius`](#circularsegmentradius) | Tells you the radius that the shape stores. |
| [`CircularSegment.HalfAngle`](#circularsegmenthalfangle) | Tells you the half angle that the shape stores. |
| [`IShape.Depth`](#ishapedepth) | Tells you the total depth that the shape stores. |
| [`IShape.TopWidth`](#ishapetopwidth) | Tells you the top flange width that the shape stores. |
| [`IShape.TopThickness`](#ishapetopthickness) | Tells you the top flange thickness that the shape stores. |
| [`IShape.BottomWidth`](#ishapebottomwidth) | Tells you the bottom flange width that the shape stores. |
| [`IShape.BottomThickness`](#ishapebottomthickness) | Tells you the bottom flange thickness that the shape stores. |
| [`IShape.WebThickness`](#ishapewebthickness) | Tells you the web thickness that the shape stores. |
| [`Angle.LegX`](#anglelegx) | Tells you the leg length along x that the shape stores. |
| [`Angle.LegY`](#anglelegy) | Tells you the leg length along y that the shape stores. |
| [`Angle.Thickness`](#anglethickness) | Tells you the thickness that the shape stores. |
| [`ZShape.Depth`](#zshapedepth) | Tells you the total depth that the shape stores. |
| [`ZShape.FlangeWidth`](#zshapeflangewidth) | Tells you the flange width that the shape stores. |
| [`ZShape.FlangeThickness`](#zshapeflangethickness) | Tells you the flange thickness that the shape stores. |
| [`ZShape.WebThickness`](#zshapewebthickness) | Tells you the web thickness that the shape stores. |
| [`Polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`PolygonPlastic`](#polygonplastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`TorsionCircle`](#torsioncircle) | Tells you how well a solid round bar resists twisting. |
| [`TorsionEllipse`](#torsionellipse) | Tells you how well a solid oval bar resists twisting. |
| [`TorsionEquilateralTriangle`](#torsionequilateraltriangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`TorsionHollowCircle`](#torsionhollowcircle) | Tells you how well a round pipe resists twisting. |
| [`TorsionRectangle`](#torsionrectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`TorsionThinWallClosed`](#torsionthinwallclosed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`TorsionThinWallOpenApprox`](#torsionthinwallopenapprox) | Gives a close value for how well a thin open section resists twisting. |
| [`Shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`Rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [Principal axes: `PrincipalOf`](#principal-axes-principalof) | Finds the largest and smallest second moments and the angle of the largest. |
| [`NewComposite`](#newcomposite) | Starts an empty composite section. |
| [`Composite.Add`](#compositeadd) | Adds one part to a composite section, in a place that you choose. |
| [`Composite.Section`](#compositesection) | Gives the section numbers of all parts together. |

Not in this language: `Angle::shear_centre`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `HollowRectangle::rounded`, `IShape::shear_centre_y`, `IShape::warping_constant`, `IShape::symmetric_filleted`, `IShape::root_radius`, `polygon_batch`, `rectangle_batch`, `batch_kernel`.

## Errors

Each error has a sentinel value for `errors.Is` and a pointer type for `errors.As`. Both work through wrapped errors.

| Sentinel | Type and fields | Text | Cause | What to correct |
|---|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {Name}: {Reason}` | An input is not valid, for example not finite or not greater than 0. | The input that `Name` gives. |
| `ErrTooFewVertices` | `*TooFewVerticesError`: `Count` | `a polygon needs at least 3 vertices, got {Count}` | A polygon has fewer than 3 vertices. | Give at least 3 vertices. |
| `ErrZeroArea` | `*ZeroAreaError` | `the area is 0` | The area is 0, or a composite has no area. | Give a shape or parts with an area. |
| `ErrOutOfRange` | `*OutOfRangeError`: `Name` | `result {Name} is out of the range of the float type` | A result is too large, too small or not a number for the type. | Use other sizes, or `float64`. |

```go
if errors.Is(err, sections.ErrInvalidInput) {
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, bad.Reason)
	}
}
```

## Number types

`Float` is the constraint `float32 | float64`. Every function takes `T Float`. Go infers `T` from the arguments. The library has no units: use one length unit for all inputs. Then areas are in unit^2, section moduli in unit^3, and second moments and torsion constants in unit^4. Angles are in radian.

`Section[T]` has these fields:

| Field | Meaning |
|---|---|
| `Area` | Area, in unit^2. |
| `Cx`, `Cy` | Centroid, in the frame of the input, in length. |
| `Ixx`, `Iyy`, `Ixy` | Second moments and product of inertia about the centroid, in unit^4. |
| `Polar` | `ixx + iyy`, in unit^4. It is not the torsion constant. |
| `I1`, `I2`, `Theta` | Principal second moments (`i1` is the larger) in unit^4, and the angle in radian from the x axis to the axis of `i1`. |
| `Rx`, `Ry`, `R1`, `R2` | Radii of gyration about the x axis, the y axis and the principal axes, in length. |
| `CLeft`, `CRight`, `CBottom`, `CTop` | Distance from the centroid to each side of the bounding box, in length. |
| `ZxBottom`, `ZxTop`, `ZyLeft`, `ZyRight` | Elastic section moduli, in unit^3. |
| `Zpx`, `Zpy` | Plastic section moduli, in unit^3. They are valid only when `HasZpx` and `HasZpy` are true (a closed form exists). |

Other result types: `Plastic[T]` has `Zpx`, `Zpy`, `XPna` and `YPna`. `Moments[T]` has `Ixx`, `Iyy` and `Ixy`. `Principal[T]` has `I1`, `I2` and `Theta`.

For `float32`, Go runs math calls such as `math.Sin` in `float64` and rounds once. Other arithmetic uses `T`.

Words used on this page:

- **Cross section:** the flat face that you see when you cut an object straight across.
- **Centroid:** the balance point of a cross section. It is the middle of the area.
- **Second moment of area:** a number that tells how well a shape resists bending. A tall shape has a larger number than a flat shape of the same area. People also call it the moment of inertia.
- **Product of inertia:** a number that tells how lopsided a shape is. It is 0 for a shape that is symmetric about the axes.
- **Principal axes:** the two perpendicular directions in which the second moment is largest and smallest.
- **Radius of gyration:** a length that tells how far the area is spread from an axis.
- **Section modulus (elastic):** the second moment divided by the distance to the outer edge. It tells how much bending the shape can take before the outer edge reaches a given stress.
- **Plastic section modulus:** a section modulus for a beam that has yielded all the way through.
- **Plastic neutral axis:** the line that splits the area into two equal halves.
- **Torsion constant:** a number that tells how well a shape resists twisting. It is not the polar moment.
- **Shear centre:** the point where a sideways load causes no twist.
- **Warping constant:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **Thin-wall:** a shape whose wall is much thinner than the other sizes. Thin-wall formulas are only close for such shapes.
- **Flange and web:** in an I, channel or T shape, the flanges are the wide plates. The web is the plate that joins them.
- **Fillet:** a rounded inside corner.
- **Radian:** a unit of angle. 180 degrees is about 3.14159 radians.
- **Composite section:** a shape made of several parts, for example a steel beam with a concrete slab.
- **f32 and f64:** two number types of the computer. `f64` is more exact. `f32` is smaller.
- **Unit:** the library has no units. Use one length unit for all inputs. Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4. Angles are in radians.

## Accuracy

The tests replay the reference files of the library for every function, in `float64` and in `float32`. They compare each result field of the Go function with the value of the reference. A reference value comes from a 60-digit calculation. The error limit of each field is a fixed number of times the rounding step of the type, scaled to the size of the field.

The Rust library, on the same reference rows, has a largest error of 0.1788 of the limit for `f64` and 0.2115 of the limit for `f32`. The Go results agree with the Rust results within the limit. They are not equal in every bit, because Go math functions such as `math.Sin` and `math.Atan2` can give another last bit than the Rust math library.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md) and [go/CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/go/CHANGELOG.md).

### 0.1.1 (not released yet)

- The Go module `ricemath.com/sections` has the version of the Rust crate. It is not on a registry today, and `go get` does not work yet. Build it from a checkout (see [Install](#install)).
- It gives every shape constructor, `Polygon` and `PolygonPlastic`, the composite section, `Shift`, `Rotate` and `PrincipalOf`, and the torsion functions.
- The Rust crate `ricemath-sections` (crates.io), the Python package `pyrmathsections` (PyPI) and the JavaScript package `@ricemath/sections` (npm) are separate releases of the same library.
- The warping constants and the shear centres of the Rust crate have no Go function.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

This part is for people who work on the package. It holds the checks that the repository runs.

- The Go tests replay the reference files `sections.tsv`, `sections_f32.tsv`, `torsion.tsv`, `torsion_f32.tsv`, `plastic.tsv` and `plastic_f32.tsv`.
- `go test` checks that every example of this page runs and prints the text that follows it (`go/docs_page_test.go`).
- Products that feed a sum are written `T(x*y) + z`, so that a fused multiply-add cannot change the last bit.
- The gate runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck`, `golangci-lint` and `go test -race`, and builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- The optional package `ricemath.com/sections/cgo` calls the Rust C library. It needs cgo and the tag `ricemath_capi`. See [cgo/doc.go](https://github.com/ricemath/ricemath-sections/blob/main/go/cgo/doc.go).
- More notes for maintainers are in [docs/go.md](https://github.com/ricemath/ricemath-sections/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

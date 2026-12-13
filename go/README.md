# sections, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sections.svg)](https://pkg.go.dev/ricemath.com/sections)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

This page is for the Go package `ricemath.com/sections` (package name `sections`). It is a port of the Rust library in the same repository. It uses the Go standard library only.

## Install

The package is not released yet. `go get` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-sections
cd ricemath-sections/go
go build ./...
go test ./...
```

To use it in your own module, point your module at the checkout:

```sh
go mod edit -require=ricemath.com/sections@v0.0.0
go mod edit -replace=ricemath.com/sections=/path/to/ricemath-sections/go
```

- **Go version:** 1.24 or newer (the `go` line of [go.mod](https://github.com/ricemath/ricemath-sections/blob/main/go/go.mod)).
- **Dependencies:** none. The package needs no cgo and no other module.
- **Platforms:** the build is checked for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x (big-endian).
- **Import line:** `import sections "ricemath.com/sections"`.
- More steps are in [INSTALL.md](https://github.com/ricemath/ricemath-sections/blob/main/go/INSTALL.md).

## Quick start

A complete program that gets a result: a 4 by 6 rectangle with a 2 by 2 hole.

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

A complete program that shows an error: a rectangle with a negative width.

```go
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewRectangle(-1.0, 2.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sections.ErrInvalidInput))
	var invalid *sections.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("name=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

```text
invalid input: true
name=width reason=must be finite and greater than 0
invalid input width: must be finite and greater than 0
```

## Words to know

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

## Functions

Each constructor returns the shape and an error. Call `Section()` on the shape to get the `Section` and a second error. Check both errors. Each function section below has the same parts: plain words, call, inputs, result, errors, example and method. The examples print 10 significant digits.

| Function | What it does |
|---|---|
| [`Shape.Section`](#shapesection) | Gives all the section numbers of a shape that you made. |
| [`NewRectangle`](#newrectangle) | Makes a solid rectangle. |
| [`Rectangle.Width`](#rectanglewidth) | Tells you the width that the shape stores. |
| [`Rectangle.Height`](#rectangleheight) | Tells you the height that the shape stores. |
| [`NewCircle`](#newcircle) | Makes a solid round bar. |
| [`Circle.Diameter`](#circlediameter) | Tells you the diameter that the shape stores. |
| [`NewHollowCircle`](#newhollowcircle) | Makes a round pipe. |
| [`HollowCircle.Diameter`](#hollowcirclediameter) | Tells you the outer diameter that the shape stores. |
| [`HollowCircle.Thickness`](#hollowcirclethickness) | Tells you the wall thickness that the shape stores. |
| [`NewHollowRectangle`](#newhollowrectangle) | Makes a rectangular tube with sharp corners. |
| [`NewEllipse`](#newellipse) | Makes a solid oval. |
| [`NewHollowEllipse`](#newhollowellipse) | Makes an oval tube. |
| [`NewTriangle`](#newtriangle) | Makes a triangle. |
| [`NewTrapezoid`](#newtrapezoid) | Makes a trapezoid with two parallel edges. |
| [`NewRegularPolygon`](#newregularpolygon) | Makes a shape with equal sides and equal angles, such as a hexagon. |
| [`NewCircularSector`](#newcircularsector) | Makes a pie slice of a disc. |
| [`CircularSector.Radius`](#circularsectorradius) | Tells you the radius that the shape stores. |
| [`CircularSector.HalfAngle`](#circularsectorhalfangle) | Tells you the half angle that the shape stores. |
| [`NewSemicircle`](#newsemicircle) | Makes a half disc. |
| [`Semicircle.Diameter`](#semicirclediameter) | Tells you the diameter that the shape stores. |
| [`NewCircularSegment`](#newcircularsegment) | Makes the cap of a disc that a straight cut leaves. |
| [`CircularSegment.Radius`](#circularsegmentradius) | Tells you the radius that the shape stores. |
| [`CircularSegment.HalfAngle`](#circularsegmenthalfangle) | Tells you the half angle that the shape stores. |
| [`NewIShape`](#newishape) | Makes an I beam whose top and bottom flanges can differ. |
| [`NewIShapeSymmetric`](#newishapesymmetric) | Makes an I beam with two equal flanges. |
| [`IShape.Depth`](#ishapedepth) | Tells you the total depth that the shape stores. |
| [`IShape.TopWidth`](#ishapetopwidth) | Tells you the top flange width that the shape stores. |
| [`IShape.TopThickness`](#ishapetopthickness) | Tells you the top flange thickness that the shape stores. |
| [`IShape.BottomWidth`](#ishapebottomwidth) | Tells you the bottom flange width that the shape stores. |
| [`IShape.BottomThickness`](#ishapebottomthickness) | Tells you the bottom flange thickness that the shape stores. |
| [`IShape.WebThickness`](#ishapewebthickness) | Tells you the web thickness that the shape stores. |
| [`NewChannel`](#newchannel) | Makes a C-shaped channel with two flanges on one side of the web. |
| [`NewTee`](#newtee) | Makes a T shape: one flange on top of a stem. |
| [`NewAngle`](#newangle) | Makes an L-shaped angle with two legs that can differ. |
| [`NewAngleEqual`](#newangleequal) | Makes an L-shaped angle with two equal legs. |
| [`Angle.LegX`](#anglelegx) | Tells you the leg length along x that the shape stores. |
| [`Angle.LegY`](#anglelegy) | Tells you the leg length along y that the shape stores. |
| [`Angle.Thickness`](#anglethickness) | Tells you the thickness that the shape stores. |
| [`NewZShape`](#newzshape) | Makes a Z shape: two flanges that point to opposite sides of the web. |
| [`ZShape.Depth`](#zshapedepth) | Tells you the total depth that the shape stores. |
| [`ZShape.FlangeWidth`](#zshapeflangewidth) | Tells you the flange width that the shape stores. |
| [`ZShape.FlangeThickness`](#zshapeflangethickness) | Tells you the flange thickness that the shape stores. |
| [`ZShape.WebThickness`](#zshapewebthickness) | Tells you the web thickness that the shape stores. |
| [`Polygon`](#polygon) | Gives the section numbers of any flat shape that you describe by its corner points. |
| [`PolygonPlastic`](#polygonplastic) | Gives the plastic section moduli and the two lines that split the area into equal halves. |
| [`NewComposite`](#newcomposite) | Starts an empty composite section. |
| [`Composite.Add`](#compositeadd) | Adds one part to a composite section, in a place that you choose. |
| [`Composite.Section`](#compositesection) | Gives the section numbers of all parts together. |
| [`Shift`](#shift) | Moves second moments from the centroid to a parallel axis. |
| [`Rotate`](#rotate) | Turns the axes by an angle and gives the new second moments. |
| [`principal`](#principal-go-principalof) | Finds the largest and smallest second moments and the angle of the largest. |
| [`TorsionCircle`](#torsioncircle) | Tells you how well a solid round bar resists twisting. |
| [`TorsionHollowCircle`](#torsionhollowcircle) | Tells you how well a round pipe resists twisting. |
| [`TorsionEllipse`](#torsionellipse) | Tells you how well a solid oval bar resists twisting. |
| [`TorsionEquilateralTriangle`](#torsionequilateraltriangle) | Tells you how well a bar with an equal-sided triangle section resists twisting. |
| [`TorsionRectangle`](#torsionrectangle) | Tells you how well a solid rectangular bar resists twisting. |
| [`TorsionThinWallClosed`](#torsionthinwallclosed) | Tells you how well a thin closed tube of any shape resists twisting. |
| [`TorsionThinWallOpenApprox`](#torsionthinwallopenapprox) | Gives a close value for how well a thin open section resists twisting. |

Not in this language: Angle::shear_centre, ZShape::shear_centre, ZShape::warping_constant, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, polygon_batch, rectangle_batch and batch_kernel.

Not in this language means that the Go package has no such function. Use Rust for the shear centres, the warping constants, the filleted I shape and the batch functions.

### `Shape.Section`

- **In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

- **Call:** `Section() (Section[T], error)`, a method of every shape type. Single precision: call it on a shape made with `float32`.

- **Inputs:** none. The shape. You call it on a value such as a `Rectangle` or an `IShape`.

- **Result:** `Section[T]` and `error`. Fields: `Area` (length^2); `Cx`, `Cy` (length); `Ixx`, `Iyy`, `Ixy`, `Polar`, `I1`, `I2` (length^4); `Theta` (radians); `Rx`, `Ry`, `R1`, `R2` (length); `CLeft`, `CRight`, `CBottom`, `CTop` (length); `ZxBottom`, `ZxTop`, `ZyLeft`, `ZyRight` (length^3); `Zpx`, `Zpy` (length^3, valid only when `HasZpx` or `HasZpy` is true); `HasZpx`, `HasZpy` (bool).

- **Errors:** It fails with `ErrOutOfRange` when a result is not a finite number, or is too small for the number type (for example, very large or very small sizes in `f32`).
  To correct: Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewRectangle(4.0, 6.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=24 cy=3 ixx=72
```

- **Method:** Each shape type uses its own closed formula, then a shared step fills the derived fields (principal moments, radii, moduli).

### `NewRectangle`

- **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `func NewRectangle[T Float](width, height T) (Rectangle[T], error)`. Single precision: `sections.NewRectangle[float32](4, 6)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | the size along x; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the size along y; a length. | It must be a finite number greater than 0. |

- **Result:** `Rectangle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: width, height).
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewRectangle(4.0, 6.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=24 cy=3 ixx=72
```

- **Method:** It checks the inputs and stores them.

### `Rectangle.Width`

- **In plain words:** Tells you the width that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Rectangle[T]) Width() T`. Single precision: the same method on a `Rectangle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewRectangle(4.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("width=%.10g\n", shape.Width())
```

```text
width=4
```

- **Method:** It returns the stored value.

### `Rectangle.Height`

- **In plain words:** Tells you the height that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Rectangle[T]) Height() T`. Single precision: the same method on a `Rectangle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The height, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewRectangle(4.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("height=%.10g\n", shape.Height())
```

```text
height=6
```

- **Method:** It returns the stored value.

### `NewCircle`

- **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `func NewCircle[T Float](diameter T) (Circle[T], error)`. Single precision: `sections.NewCircle[float32](100)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length | the width of the circle; a length. | It must be a finite number greater than 0. |

- **Result:** `Circle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: diameter).
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewCircle(100.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=7853.981634 cy=50 ixx=4908738.521
```

- **Method:** It checks the input and stores it.

### `Circle.Diameter`

- **In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Circle[T]) Diameter() T`. Single precision: the same method on a `Circle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewCircle(100.0)
if err != nil {
	panic(err)
}
fmt.Printf("diameter=%.10g\n", shape.Diameter())
```

```text
diameter=100
```

- **Method:** It returns the stored value.

### `NewHollowCircle`

- **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `func NewHollowCircle[T Float](diameter, thickness T) (HollowCircle[T], error)`. Single precision: `sections.NewHollowCircle[float32](100, 5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length | the outer width; a length. | It must be a finite number greater than 0. |
  | `thickness` | `T` | length | the wall; a length. | It must be a finite number greater than 0. |

- **Result:** `HollowCircle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewHollowCircle(100.0, 5.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=1492.25651 cy=50 ixx=1688115.177
```

- **Method:** It checks the inputs and stores them.

### `HollowCircle.Diameter`

- **In plain words:** Tells you the outer diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x HollowCircle[T]) Diameter() T`. Single precision: the same method on a `HollowCircle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The outer diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewHollowCircle(100.0, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("diameter=%.10g\n", shape.Diameter())
```

```text
diameter=100
```

- **Method:** It returns the stored value.

### `HollowCircle.Thickness`

- **In plain words:** Tells you the wall thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x HollowCircle[T]) Thickness() T`. Single precision: the same method on a `HollowCircle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The wall thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewHollowCircle(100.0, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("thickness=%.10g\n", shape.Thickness())
```

```text
thickness=5
```

- **Method:** It returns the stored value.

### `NewHollowRectangle`

- **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `func NewHollowRectangle[T Float](width, height, thickness T) (HollowRectangle[T], error)`. Single precision: `sections.NewHollowRectangle[float32](4, 6, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | the outer size along x; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the outer size along y; a length. | It must be a finite number greater than 0. |
  | `thickness` | `T` | length | the wall; a length. | It must be a finite number greater than 0. |

- **Result:** `HollowRectangle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewHollowRectangle(4.0, 6.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=9 cy=3 ixx=40.75
```

- **Method:** It checks the inputs and stores them.

### `NewEllipse`

- **In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `func NewEllipse[T Float](width, height T) (Ellipse[T], error)`. Single precision: `sections.NewEllipse[float32](4, 6)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | the full size along x; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the full size along y; a length. | It must be a finite number greater than 0. |

- **Result:** `Ellipse[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: width, height).
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewEllipse(4.0, 6.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=18.84955592 cy=3 ixx=42.41150082
```

- **Method:** It checks the inputs and stores them.

### `NewHollowEllipse`

- **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `func NewHollowEllipse[T Float](width, height, innerWidth, innerHeight T) (HollowEllipse[T], error)`. Single precision: `sections.NewHollowEllipse[float32](4, 6, 2, 3)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | the outer size along x; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the outer size along y; a length. | It must be a finite number greater than 0. |
  | `innerWidth` | `T` | length | the inner size along x; less than `width`; a length. | It must be a finite number greater than 0. |
  | `innerHeight` | `T` | length | the inner size along y; less than `height`; a length. | It must be a finite number greater than 0. |

- **Result:** `HollowEllipse[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewHollowEllipse(4.0, 6.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=14.13716694 cy=3 ixx=39.76078202
```

- **Method:** It checks the inputs and stores them.

### `NewTriangle`

- **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `func NewTriangle[T Float](base, height, apexOffset T) (Triangle[T], error)`. Single precision: `sections.NewTriangle[float32](4, 6, 1)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | `T` | length | the bottom edge; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the height; a length. | It must be a finite number greater than 0. |
  | `apexOffset` | `T` | length | the sideways position of the top point. | any finite number. |

- **Result:** `Triangle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewTriangle(4.0, 6.0, 1.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=12 cy=2 ixx=24
```

- **Method:** It checks the inputs and stores them.

### `NewTrapezoid`

- **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `func NewTrapezoid[T Float](bottomWidth, topWidth, height T) (Trapezoid[T], error)`. Single precision: `sections.NewTrapezoid[float32](6, 4, 3)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottomWidth` | `T` | length | the bottom edge; a length. | It must be a finite number greater than 0. |
  | `topWidth` | `T` | length | the top edge; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the height; a length. | It must be a finite number greater than 0. |

- **Result:** `Trapezoid[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewTrapezoid(6.0, 4.0, 3.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=15 cy=1.4 ixx=11.1
```

- **Method:** It checks the inputs and stores them.

### `NewRegularPolygon`

- **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `func NewRegularPolygon[T Float](sides uint32, circumradius T) (RegularPolygon[T], error)`. Single precision: `sections.NewRegularPolygon[float32](6, 10)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | `uint32` | count | the number of sides, a whole number of 3 or more. | none |
  | `circumradius` | `T` | length | the distance from the middle to a corner; a length. | It must be a finite number greater than 0. |

- **Result:** `RegularPolygon[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewRegularPolygon(6, 10.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=259.8076211 cy=8.660254038 ixx=5412.658774
```

- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

### `NewCircularSector`

- **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `func NewCircularSector[T Float](radius, halfAngle T) (CircularSector[T], error)`. Single precision: `sections.NewCircularSector[float32](10, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | length | the radius; a length. | It must be a finite number greater than 0. |
  | `halfAngle` | `T` | radians | half of the opening angle, in radians. | greater than 0 and not more than pi. |

- **Result:** `CircularSector[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewCircularSector(10.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=50 cy=6.392340515 ixx=258.7378682
```

- **Method:** It checks the inputs and stores them.

### `CircularSector.Radius`

- **In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x CircularSector[T]) Radius() T`. Single precision: the same method on a `CircularSector[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The radius, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewCircularSector(10.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("radius=%.10g\n", shape.Radius())
```

```text
radius=10
```

- **Method:** It returns the stored value.

### `CircularSector.HalfAngle`

- **In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x CircularSector[T]) HalfAngle() T`. Single precision: the same method on a `CircularSector[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The half angle, in the length unit that you used. It is in radians.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewCircularSector(10.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("half_angle=%.10g\n", shape.HalfAngle())
```

```text
half_angle=0.5
```

- **Method:** It returns the stored value.

### `NewSemicircle`

- **In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `func NewSemicircle[T Float](diameter T) (Semicircle[T], error)`. Single precision: `sections.NewSemicircle[float32](10)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length | the width of the full circle; a length. | It must be a finite number greater than 0. |

- **Result:** `Semicircle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: diameter).
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewSemicircle(10.0)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=39.26990817 cy=2.122065908 ixx=68.5981004
```

- **Method:** It checks the input and stores it.

### `Semicircle.Diameter`

- **In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Semicircle[T]) Diameter() T`. Single precision: the same method on a `Semicircle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The diameter, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewSemicircle(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("diameter=%.10g\n", shape.Diameter())
```

```text
diameter=10
```

- **Method:** It returns the stored value.

### `NewCircularSegment`

- **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `func NewCircularSegment[T Float](radius, halfAngle T) (CircularSegment[T], error)`. Single precision: `sections.NewCircularSegment[float32](10, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | length | the radius; a length. | It must be a finite number greater than 0. |
  | `halfAngle` | `T` | radians | half of the angle that the cut spans, in radians. | greater than 0 and not more than pi. |

- **Result:** `CircularSegment[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewCircularSegment(10.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=7.92645076 cy=0.4923332451 ixx=0.8167475907
```

- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `CircularSegment.Radius`

- **In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x CircularSegment[T]) Radius() T`. Single precision: the same method on a `CircularSegment[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The radius, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewCircularSegment(10.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("radius=%.10g\n", shape.Radius())
```

```text
radius=10
```

- **Method:** It returns the stored value.

### `CircularSegment.HalfAngle`

- **In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x CircularSegment[T]) HalfAngle() T`. Single precision: the same method on a `CircularSegment[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The half angle, in the length unit that you used. It is in radians.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewCircularSegment(10.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("half_angle=%.10g\n", shape.HalfAngle())
```

```text
half_angle=0.5
```

- **Method:** It returns the stored value.

### `NewIShape`

- **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `func NewIShape[T Float](depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T) (IShape[T], error)`. Single precision: `sections.NewIShape[float32](10, 6, 1, 4, 1, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length | the total height; a length. | It must be a finite number greater than 0. |
  | `topWidth` | `T` | length | the top flange width; a length. | It must be a finite number greater than 0. |
  | `topThickness` | `T` | length | the top flange thickness; a length. | It must be a finite number greater than 0. |
  | `bottomWidth` | `T` | length | the bottom flange width; a length. | It must be a finite number greater than 0. |
  | `bottomThickness` | `T` | length | the bottom flange thickness; a length. | It must be a finite number greater than 0. |
  | `webThickness` | `T` | length | the web thickness; a length. | It must be a finite number greater than 0. |

- **Result:** `IShape[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=14 cy=5.642857143 ixx=218.8809524
```

- **Method:** It checks the inputs and stores them.

### `NewIShapeSymmetric`

- **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `func NewIShapeSymmetric[T Float](depth, flangeWidth, flangeThickness, webThickness T) (IShape[T], error)`. Single precision: `sections.NewIShapeSymmetric[float32](10, 6, 1, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flangeWidth` | `T` | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flangeThickness` | `T` | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `webThickness` | `T` | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** `IShapeSymmetric[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewIShapeSymmetric(10.0, 6.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=16 cy=5 ixx=265.3333333
```

- **Method:** It checks the inputs and stores them.

### `IShape.Depth`

- **In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) Depth() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The total depth, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("depth=%.10g\n", shape.Depth())
```

```text
depth=10
```

- **Method:** It returns the stored value.

### `IShape.TopWidth`

- **In plain words:** Tells you the top flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) TopWidth() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The top flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("top_width=%.10g\n", shape.TopWidth())
```

```text
top_width=6
```

- **Method:** It returns the stored value.

### `IShape.TopThickness`

- **In plain words:** Tells you the top flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) TopThickness() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The top flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("top_thickness=%.10g\n", shape.TopThickness())
```

```text
top_thickness=1
```

- **Method:** It returns the stored value.

### `IShape.BottomWidth`

- **In plain words:** Tells you the bottom flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) BottomWidth() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The bottom flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("bottom_width=%.10g\n", shape.BottomWidth())
```

```text
bottom_width=4
```

- **Method:** It returns the stored value.

### `IShape.BottomThickness`

- **In plain words:** Tells you the bottom flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) BottomThickness() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The bottom flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("bottom_thickness=%.10g\n", shape.BottomThickness())
```

```text
bottom_thickness=1
```

- **Method:** It returns the stored value.

### `IShape.WebThickness`

- **In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x IShape[T]) WebThickness() T`. Single precision: the same method on a `IShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The web thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewIShape(10.0, 6.0, 1.0, 4.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("web_thickness=%.10g\n", shape.WebThickness())
```

```text
web_thickness=0.5
```

- **Method:** It returns the stored value.

### `NewChannel`

- **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `func NewChannel[T Float](depth, flangeWidth, flangeThickness, webThickness T) (Channel[T], error)`. Single precision: `sections.NewChannel[float32](10, 5, 1, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flangeWidth` | `T` | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flangeThickness` | `T` | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `webThickness` | `T` | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** `Channel[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewChannel(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=14 cy=5 ixx=224.6666667
```

- **Method:** It checks the inputs and stores them.

### `NewTee`

- **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `func NewTee[T Float](depth, flangeWidth, flangeThickness, webThickness T) (Tee[T], error)`. Single precision: `sections.NewTee[float32](10, 6, 1, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flangeWidth` | `T` | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flangeThickness` | `T` | length | the thickness of a flange; less than `depth`; a length. | It must be a finite number greater than 0. |
  | `webThickness` | `T` | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** `Tee[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewTee(10.0, 6.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=10.5 cy=7.357142857 ixx=95.16071429
```

- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `NewAngle`

- **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `func NewAngle[T Float](legX, legY, thickness T) (Angle[T], error)`. Single precision: `sections.NewAngle[float32](6, 4, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `legX` | `T` | length | the length of the leg along x, with the corner; a length. | It must be a finite number greater than 0. |
  | `legY` | `T` | length | the length of the leg along y, with the corner; a length. | It must be a finite number greater than 0. |
  | `thickness` | `T` | length | the thickness of both legs; less than both legs; a length. | It must be a finite number greater than 0. |

- **Result:** `Angle[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewAngle(6.0, 4.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=4.75 cy=0.9868421053 ixx=6.270010965
```

- **Method:** It checks the inputs and stores them.

### `NewAngleEqual`

- **In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `func NewAngleEqual[T Float](leg, thickness T) (Angle[T], error)`. Single precision: `sections.NewAngleEqual[float32](5, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | `T` | length | the length of each leg, with the corner; a length. | It must be a finite number greater than 0. |
  | `thickness` | `T` | length | the thickness; less than `leg`; a length. | It must be a finite number greater than 0. |

- **Result:** `AngleEqual[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewAngleEqual(5.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=4.75 cy=1.434210526 ixx=11.25027412
```

- **Method:** It checks the inputs and stores them.

### `Angle.LegX`

- **In plain words:** Tells you the leg length along x that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Angle[T]) LegX() T`. Single precision: the same method on a `Angle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The leg length along x, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewAngle(6.0, 4.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("leg_x=%.10g\n", shape.LegX())
```

```text
leg_x=6
```

- **Method:** It returns the stored value.

### `Angle.LegY`

- **In plain words:** Tells you the leg length along y that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Angle[T]) LegY() T`. Single precision: the same method on a `Angle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The leg length along y, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewAngle(6.0, 4.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("leg_y=%.10g\n", shape.LegY())
```

```text
leg_y=4
```

- **Method:** It returns the stored value.

### `Angle.Thickness`

- **In plain words:** Tells you the thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x Angle[T]) Thickness() T`. Single precision: the same method on a `Angle[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewAngle(6.0, 4.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("thickness=%.10g\n", shape.Thickness())
```

```text
thickness=0.5
```

- **Method:** It returns the stored value.

### `NewZShape`

- **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `func NewZShape[T Float](depth, flangeWidth, flangeThickness, webThickness T) (ZShape[T], error)`. Single precision: `sections.NewZShape[float32](10, 5, 1, 0.5)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length | the total height, with both flanges; a length. | It must be a finite number greater than 0. |
  | `flangeWidth` | `T` | length | the width of the flange, with the web; a length. | It must be a finite number greater than 0. |
  | `flangeThickness` | `T` | length | the thickness of a flange; less than half of `depth`; a length. | It must be a finite number greater than 0. |
  | `webThickness` | `T` | length | the thickness of the web; less than `flange_width`; a length. | It must be a finite number greater than 0. |

- **Result:** `ZShape[T]` and `error`. The value stores the checked sizes. Call `Section()` on it to get the numbers.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.
  To correct: Give each input a value inside its limits in the Inputs table. `Section()` on the shape gives `ErrOutOfRange` when a result is not a finite number in `T`; use smaller sizes or `float64`.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
shape, err := sections.NewZShape(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
s, err := shape.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=14 cy=5 ixx=224.6666667
```

- **Method:** It checks the inputs and stores them.

### `ZShape.Depth`

- **In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x ZShape[T]) Depth() T`. Single precision: the same method on a `ZShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The total depth, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewZShape(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("depth=%.10g\n", shape.Depth())
```

```text
depth=10
```

- **Method:** It returns the stored value.

### `ZShape.FlangeWidth`

- **In plain words:** Tells you the flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x ZShape[T]) FlangeWidth() T`. Single precision: the same method on a `ZShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The flange width, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewZShape(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("flange_width=%.10g\n", shape.FlangeWidth())
```

```text
flange_width=5
```

- **Method:** It returns the stored value.

### `ZShape.FlangeThickness`

- **In plain words:** Tells you the flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x ZShape[T]) FlangeThickness() T`. Single precision: the same method on a `ZShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The flange thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewZShape(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("flange_thickness=%.10g\n", shape.FlangeThickness())
```

```text
flange_thickness=1
```

- **Method:** It returns the stored value.

### `ZShape.WebThickness`

- **In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `func (x ZShape[T]) WebThickness() T`. Single precision: the same method on a `ZShape[float32]`.

- **Inputs:** none. None. You call it on a shape that you made.

- **Result:** `T`. The web thickness, in the length unit that you used.

- **Errors:** It never fails.

- **Example:**

```go
shape, err := sections.NewZShape(10.0, 5.0, 1.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("web_thickness=%.10g\n", shape.WebThickness())
```

```text
web_thickness=0.5
```

- **Method:** It returns the stored value.

### `Polygon`

- **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `func Polygon[T Float](vertices [][2]T) (Section[T], error)`. Single precision: give `float32` values, or write `sections.Polygon[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | length | a list of at least 3 corner points `[x, y]`, in one length unit. | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** `Section[T]` and `error`. Fields: `Area` (length^2); `Cx`, `Cy` (length); `Ixx`, `Iyy`, `Ixy`, `Polar`, `I1`, `I2` (length^4); `Theta` (radians); `Rx`, `Ry`, `R1`, `R2` (length); `CLeft`, `CRight`, `CBottom`, `CTop` (length); `ZxBottom`, `ZxTop`, `ZyLeft`, `ZyRight` (length^3); `Zpx`, `Zpy` (length^3, valid only when `HasZpx` or `HasZpy` is true); `HasZpx`, `HasZpy` (bool).

- **Errors:** There are fewer than 3 points (`ErrTooFewVertices`), a coordinate is NaN or infinite (`ErrInvalidInput`), the area is 0 (`ErrZeroArea`), or a result is out of range (`ErrOutOfRange`). The library does not check that the edges cross.
  To correct: Give each input a value inside its limits in the Inputs table. Give at least 3 points. Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
s, err := sections.Polygon([][2]float64{{0, 0}, {4, 0}, {4, 6}, {0, 6}})
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cx=%.10g cy=%.10g\n", s.Area, s.Cx, s.Cy)
```

```text
area=24 cx=2 cy=3
```

- **Method:** It applies Green's theorem to the edges.

### `PolygonPlastic`

- **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `func PolygonPlastic[T Float](vertices [][2]T) (Plastic[T], error)`. Single precision: give `float32` values, or write `sections.PolygonPlastic[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | length | a list of at least 3 corner points `[x, y]`, in one length unit. | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** `Plastic[T]` and `error`. Fields: `Zpx`, `Zpy` (length^3) and `XPna`, `YPna` (length, the lines that split the area into equal halves).

- **Errors:** There are fewer than 3 points (`ErrTooFewVertices`), a coordinate is NaN or infinite (`ErrInvalidInput`), the area is 0 (`ErrZeroArea`), or a result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Give at least 3 points. Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
p, err := sections.PolygonPlastic([][2]float64{{0, 0}, {4, 0}, {4, 6}, {0, 6}})
if err != nil {
	panic(err)
}
fmt.Printf("zpx=%.10g zpy=%.10g x_pna=%.10g y_pna=%.10g\n", p.Zpx, p.Zpy, p.XPna, p.YPna)
```

```text
zpx=36 zpy=24 x_pna=2 y_pna=3
```

- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `NewComposite`

- **In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:** `func NewComposite[T Float]() Composite[T]`. Single precision: `sections.NewComposite[float32]()`.

- **Inputs:** none. None.

- **Result:** `Composite[T]`: an empty composite. It gives no error.

- **Errors:** It never fails. Asking for `section` before you add a part gives `ErrZeroArea`.
  To correct: Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area).
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
c := sections.NewComposite[float64]()
_, err := c.Section()
fmt.Printf("empty gives zero area: %t\n", errors.Is(err, sections.ErrZeroArea))
```

```text
empty gives zero area: true
```

- **Method:** It sets all sums to 0.

### `Composite.Add`

- **In plain words:** Adds one part to a composite section, in a place that you choose. Use it once for each part. Give a hole a weight of -1.

- **Call:** `func (c *Composite[T]) Add(part Section[T], dx, dy, angle, weight T) error`. Single precision: use a `Composite[float32]`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `part` | `Section[T]` | none | the `Section` of the part. | none |
  | `dx` | `T` | length | how far the part moves along x and y, in your length unit. | finite. |
  | `dy` | `T` | length | how far the part moves along x and y, in your length unit. | finite. |
  | `angle` | `T` | radians | the turn of the part, in radians, counterclockwise. | finite. |
  | `weight` | `T` | none | 1 for solid, -1 for a hole, or a ratio for a different material. | finite and not 0. |

- **Result:** `error` only. The part is added to the sums when the error is nil.

- **Errors:** `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`ErrInvalidInput`). A refused part changes nothing.
  To correct: Give each input a value inside its limits in the Inputs table.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
outer, _ := sections.NewRectangle(4.0, 6.0)
solid, _ := outer.Section()
hole, _ := sections.NewRectangle(2.0, 2.0)
void, _ := hole.Section()
c := sections.NewComposite[float64]()
if err := c.Add(solid, 0, 0, 0, 1); err != nil {
	panic(err)
}
err := c.Add(void, 1, 2, 0, 0)
fmt.Printf("weight 0 refused: %t\n", errors.Is(err, sections.ErrInvalidInput))
if err := c.Add(void, 1, 2, 0, -1); err != nil {
	panic(err)
}
s, _ := c.Section()
fmt.Printf("area=%.10g\n", s.Area)
```

```text
weight 0 refused: true
area=20
```

- **Method:** It moves the part, then adds its weighted area and moments to the sums.

### `Composite.Section`

- **In plain words:** Gives the section numbers of all parts together.

- **Call:** `func (c Composite[T]) Section() (Section[T], error)`. Single precision: use a `Composite[float32]`.

- **Inputs:** none. None. You call it on a `Composite`.

- **Result:** `Section[T]` and `error`. Fields: `Area` (length^2); `Cx`, `Cy` (length); `Ixx`, `Iyy`, `Ixy`, `Polar`, `I1`, `I2` (length^4); `Theta` (radians); `Rx`, `Ry`, `R1`, `R2` (length); `CLeft`, `CRight`, `CBottom`, `CTop` (length); `ZxBottom`, `ZxTop`, `ZyLeft`, `ZyRight` (length^3); `Zpx`, `Zpy` (length^3, valid only when `HasZpx` or `HasZpy` is true); `HasZpx`, `HasZpy` (bool).

- **Errors:** There is no part, or the weighted area is not greater than 0 (`ErrZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`ErrOutOfRange`).
  To correct: Change the input so that the area is not 0 (for a composite: add a part with a positive weighted area). Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
outer, _ := sections.NewRectangle(4.0, 6.0)
solid, _ := outer.Section()
hole, _ := sections.NewRectangle(2.0, 2.0)
void, _ := hole.Section()
c := sections.NewComposite[float64]()
_ = c.Add(solid, 0, 0, 0, 1)
_ = c.Add(void, 1, 2, 0, -1)
s, err := c.Section()
if err != nil {
	panic(err)
}
fmt.Printf("area=%.10g cy=%.10g ixx=%.10g\n", s.Area, s.Cy, s.Ixx)
```

```text
area=20 cy=3 ixx=70.66666667
```

- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

### `Shift`

- **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `func Shift[T Float](m Moments[T], area, dx, dy T) Moments[T]`. Single precision: give `float32` values, or write `sections.Shift[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `Moments[T]` | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |
  | `area` | `T` | length^2 | the area of the shape, in unit^2. | none |
  | `dx` | `T` | length | the distance between the new axes and the centroid, in your length unit. | none |
  | `dy` | `T` | length | the distance between the new axes and the centroid, in your length unit. | none |

- **Result:** `Moments[T]`, with fields `Ixx`, `Iyy`, `Ixy` (length^4), about the new axes. It gives no error.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```go
m := sections.Shift(sections.Moments[float64]{Ixx: 4, Iyy: 1, Ixy: 0.5}, 24.0, 1.0, 2.0)
fmt.Printf("ixx=%.10g iyy=%.10g ixy=%.10g\n", m.Ixx, m.Iyy, m.Ixy)
```

```text
ixx=100 iyy=25 ixy=48.5
```

- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `Rotate`

- **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `func Rotate[T Float](m Moments[T], angle T) Moments[T]`. Single precision: give `float32` values, or write `sections.Rotate[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `Moments[T]` | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |
  | `angle` | `T` | radians | the turn of the axes, in radians, counterclockwise. | none |

- **Result:** `Moments[T]`, with fields `Ixx`, `Iyy`, `Ixy` (length^4), about the new axes. It gives no error.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```go
m := sections.Rotate(sections.Moments[float64]{Ixx: 4, Iyy: 1, Ixy: 0.5}, 0.5)
fmt.Printf("ixx=%.10g iyy=%.10g ixy=%.10g\n", m.Ixx, m.Iyy, m.Ixy)
```

```text
ixx=2.889717966 iyy=2.110282034 ixy=1.53235763
```

- **Method:** It applies the tensor rotation formulas.

### `principal` (Go: `PrincipalOf`)

- **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `func PrincipalOf[T Float](m Moments[T]) Principal[T]`. Single precision: give `float32` values, or write `sections.PrincipalOf[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `Moments[T]` | length^4 | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. | Use finite numbers. |

- **Result:** `Principal[T]`, with fields `I1` (larger), `I2` (smaller) in length^4, and `Theta` in radians, from the x axis to the axis of `I1`, in (-pi/2, pi/2]. It gives no error.

- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

- **Example:**

```go
p := sections.PrincipalOf(sections.Moments[float64]{Ixx: 4, Iyy: 1, Ixy: 0.5})
fmt.Printf("i1=%.10g i2=%.10g theta=%.10g\n", p.I1, p.I2, p.Theta)
```

```text
i1=4.08113883 i2=0.9188611699 theta=-0.1608752772
```

- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

### `TorsionCircle`

- **In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `func TorsionCircle[T Float](diameter T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionCircle[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length | the width of the bar; a length. | It must be a finite number greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** `diameter` is not a finite number greater than 0 (`ErrInvalidInput`), or the result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionCircle(100.0)
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=9817477.042
```

- **Method:** It uses the exact formula for a circle.

### `TorsionHollowCircle`

- **In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `func TorsionHollowCircle[T Float](diameter, thickness T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionHollowCircle[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length | the outer width; a length. | It must be a finite number greater than 0. |
  | `thickness` | `T` | length | the wall; less than half of `diameter`; a length. | It must be a finite number greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`ErrInvalidInput`), or the result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionHollowCircle(100.0, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=3376230.355
```

- **Method:** It uses the exact formula for a ring.

### `TorsionEllipse`

- **In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `func TorsionEllipse[T Float](width, height T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionEllipse[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | the full size along x; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the full size along y; a length. | It must be a finite number greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`), or the result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionEllipse(4.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=52.19877024
```

- **Method:** It uses the exact formula for an ellipse.

### `TorsionEquilateralTriangle`

- **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `func TorsionEquilateralTriangle[T Float](side T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionEquilateralTriangle[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | `T` | length | the length of one side; a length. | It must be a finite number greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** `side` is not a finite number greater than 0 (`ErrInvalidInput`), or the result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionEquilateralTriangle(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=216.5063509
```

- **Method:** It uses the exact formula for an equilateral triangle.

### `TorsionRectangle`

- **In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `func TorsionRectangle[T Float](width, height T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionRectangle[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length | one side; a length. | It must be a finite number greater than 0. |
  | `height` | `T` | length | the other side; a length. | It must be a finite number greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** An input is not a finite number greater than 0 (`ErrInvalidInput`), or the result is out of range (`ErrOutOfRange`).
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionRectangle(4.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=75.17211221
```

- **Method:** It sums an exact series.

### `TorsionThinWallClosed`

- **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `func TorsionThinWallClosed[T Float](enclosedArea T, segments [][2]T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionThinWallClosed[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosedArea` | `T` | length^2 | the area inside the wall midline, in unit^2. | finite and greater than 0. |
  | `segments` | `[][2]T` | length | a list of `[length, thickness]` pairs for the wall pieces, in your length unit. | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`ErrInvalidInput`), or the result is not finite or is 0 (`ErrOutOfRange`). The library does not check that the wall is thin or closed.
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionThinWallClosed(100.0, [][2]float64{{10, 1}, {10, 1}, {10, 1}, {10, 1}})
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=1000
```

- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `TorsionThinWallOpenApprox`

- **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `func TorsionThinWallOpenApprox[T Float](segments [][2]T) (T, error)`. Single precision: give `float32` values, or write `sections.TorsionThinWallOpenApprox[float32](...)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | `[][2]T` | length | a list of `[length, thickness]` pairs for the strips, in your length unit. | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** `T` and `error`. The the torsion constant, in unit^4.

- **Errors:** `segments` is empty or holds a bad number (`ErrInvalidInput`), or the result is not finite or is 0 (`ErrOutOfRange`). The library does not check that the strips are thin.
  To correct: Give each input a value inside its limits in the Inputs table. Use smaller or less extreme sizes, or use the 64-bit number type.
  To test: `errors.Is(err, sections.ErrX)` for the sentinel, or `errors.As(err, &e)` with a pointer to the concrete type (`*InvalidInputError`, `*TooFewVerticesError`, `*ZeroAreaError`, `*OutOfRangeError`).

- **Example:**

```go
j, err := sections.TorsionThinWallOpenApprox([][2]float64{{10, 1}, {10, 1}})
if err != nil {
	panic(err)
}
fmt.Printf("j=%.10g\n", j)
```

```text
j=6.666666667
```

- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

## Errors

Each function returns an `error`. Test it with `errors.Is` and the four sentinels. Read the details with `errors.As` and a pointer to the concrete type. Both work on wrapped errors.

| Sentinel | Type and fields | Text of `Error()` | Cause |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` | An input is outside its limits. |
| `ErrTooFewVertices` | `*TooFewVerticesError`: `Count` | `a polygon needs at least 3 vertices, got {count}` | A polygon has fewer than 3 points. |
| `ErrZeroArea` | `*ZeroAreaError` | `the area is 0` | A polygon has area 0, or a composite has no positive weighted area. |
| `ErrOutOfRange` | `*OutOfRangeError`: `Name` | `result {name} is out of the range of the float type` | A result is not finite in the number type. |

## Number types

- `Float` is `float32` or `float64`. A named type with one of these as its base type also works.
- Write `NewRectangle[float32](4, 6)` to use `float32`. `NewRectangle(4.0, 6.0)` uses `float64`.
- `RegularPolygon` takes its number of sides as a `uint32`.
- Plastic moduli are valid only when `HasZpx` or `HasZpy` is true. When the flag is false, the field is 0.
- For `float32`, the sine, cosine, arc tangent, hypotenuse and exponential run in `float64` and round once. Other arithmetic uses your type.
- Use one length unit. Area is in length^2, moduli in length^3, second moments and torsion constants in length^4. Angles are in radians.

## Accuracy

The Go results were compared with reference values that were computed with 60 decimal digits. The tests replay 669 `float64` rows and 669 `float32` rows. Every row stays inside the allowed error of its field. The Go results are not equal to the Rust results in every last bit. The Go math functions can give another last bit than the Rust math code. In the Rust library, the largest error is 0.1788 of the allowed error for `float64` and 0.2115 for `float32`. The Go package keeps the same allowed errors.

## Release notes

Newest first. This list holds only what a Go user can see.

- **Go, not released yet.** The Go package has no release. `go get` does not work yet. Use a checkout (see Install).
- **Go package contents (version 0.1.1 in the checkout).** All checked shape constructors, `Polygon`, `PolygonPlastic`, the composite section, `Shift`, `Rotate`, `PrincipalOf` and the seven torsion functions. The numbers follow the Rust library 0.1.1.
- **Rust 0.1.1, 2026-12-08.** Closed-form shapes now compute in your number type. No change to the names or the inputs.
- **Rust 0.1.0, 2026-12-08.** First release of the Rust library on crates.io.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md). The Go notes are in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/go/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sections/issues).

## Technical notes

- A Go release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no promise of stability.
- The package ports the Rust code in pure Go. The tests replay six reference files (`sections.tsv`, `sections_f32.tsv`, `torsion.tsv`, `torsion_f32.tsv`, `plastic.tsv`, `plastic_f32.tsv`) with the limits of the Rust test code. Products that feed a sum are written `T(x*y) + z`, so that no machine fuses them into one multiply-add.
- The optional package `ricemath.com/sections/cgo` calls the Rust C library and gives the exact Rust bits. It needs cgo and a C compiler.
- Run the document tests: `go test -race -run 'Example|Docs' -v ./...` from `go/`. The test `TestDocsFunctionExamples` runs each example of this page and compares its output with the page.
- Full maintainer notes: [docs/go.md](https://github.com/ricemath/ricemath-sections/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

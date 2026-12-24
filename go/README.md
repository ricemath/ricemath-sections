# sections, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sections.svg)](https://pkg.go.dev/ricemath.com/sections)

`ricemath-sections` is a library that measures the shape of a cross section. A cross section is the flat face that you see when you cut a beam, a pipe or a bar straight across. The library tells you the area of that face, where its middle is, and how well the shape resists bending and twisting. An engineer, a maker or a student uses these numbers to choose a beam size or to check a part. For example, you give it a pipe with an outside width of 100 mm and a wall of 5 mm. It returns the area, the position of the middle, and the numbers that say how stiff the pipe is in bending. The library only does geometry. It has no table of standard beams, no design rules and no units. You must check your own design.

The Go package `ricemath.com/sections` is a port of the Rust crate in the same repository. It uses the Go standard library only. It needs no cgo.

## Install

Install the Go module with `go get ricemath.com/sections@v0.1.2`. To build it from a checkout of the repository instead:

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
	if err = c.Add(solid, 0, 0, 0, 1); err != nil {
		panic(err)
	}
	// Move the hole to (1, 2), without turning it; negative weight removes it.
	if err = c.Add(void, 1, 2, 0, -1); err != nil {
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

Not in this language: `Angle::shear_centre`, `ZShape::shear_centre`, `ZShape::warping_constant`, `Channel::shear_centre_x`, `Channel::warping_constant`, `Tee::shear_centre_y`, `CircularSector::annular`, `CircularSector::inner_radius`, `IShape::shear_centre_y`, `IShape::warping_constant`, `polygon_batch`, `rectangle_batch`, `batch_kernel`.

### `Shape.Section`

**In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

- **Call:** `shape.Section() (Section[T], error)`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. Some plastic fields are `None` when this crate has no closed form for the shape.
- **Errors:** It fails with `OutOfRange` when a result is not a finite number, or is too small for the number type (for example, very large or very small sizes in `f32`). Test the error with `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** Each shape type uses its own closed formula, then a shared step fills the derived fields (principal moments, radii, moduli).

## Basic shapes

### `NewRectangle`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

- **Call:** `sections.NewRectangle(width, height T) (Rectangle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length unit | the size along x; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the size along y; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Rectangle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height). Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewCircle`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

- **Call:** `sections.NewCircle(diameter T) (Circle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length unit | the width of the circle; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Circle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter). Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the input and stores it.

### `NewHollowCircle`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

- **Call:** `sections.NewHollowCircle(diameter, thickness T) (HollowCircle[T], error)`
- **Inputs:** none.
- **Result:** Go type `(HollowCircle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewHollowRectangle`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

- **Call:** `sections.NewHollowRectangle(width, height, thickness T) (HollowRectangle[T], error)`
- **Inputs:** none.
- **Result:** Go type `(HollowRectangle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewHollowRectangleRounded`

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

- **Call:** `sections.NewHollowRectangleRounded(width, height, thickness, outerRadius T) (HollowRectangle[T], error)`
- **Inputs:** `width` and `height` are the outside sizes; lengths. `thickness` is the wall; a length. `outerRadius` is the radius of the outside corners; a length. Each must be a finite number greater than 0.
- **Result:** Go type `(HollowRectangle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`). Also fails when the wall is not less than half of the width or half of the height, or when `outerRadius` is too large for the outside size. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewEllipse`

**In plain words:** Makes a solid oval. Use it for an oval bar.

- **Call:** `sections.NewEllipse(width, height T) (Ellipse[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length unit | the full size along x; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the full size along y; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Ellipse[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height). Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewHollowEllipse`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

- **Call:** `sections.NewHollowEllipse(width, height, innerWidth, innerHeight T) (HollowEllipse[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length unit | the outer size along x; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the outer size along y; a length | It must be a finite number greater than 0. |
  | `inner_width` | `T` | length unit | the inner size along x; less than `width`; a length | It must be a finite number greater than 0. |
  | `inner_height` | `T` | length unit | the inner size along y; less than `height`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(HollowEllipse[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

## Straight-edged shapes

### `NewTriangle`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

- **Call:** `sections.NewTriangle(base, height, apexOffset T) (Triangle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `base` | `T` | length unit | the bottom edge; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the height; a length | It must be a finite number greater than 0. |
  | `apex_offset` | `T` | none | the sideways position of the top point | any finite number. |

- **Result:** Go type `(Triangle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewTrapezoid`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

- **Call:** `sections.NewTrapezoid(bottomWidth, topWidth, height T) (Trapezoid[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `bottom_width` | `T` | length unit | the bottom edge; a length | It must be a finite number greater than 0. |
  | `top_width` | `T` | length unit | the top edge; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the height; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Trapezoid[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height). Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewRegularPolygon`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

- **Call:** `sections.NewRegularPolygon(sides uint32, circumradius T) (RegularPolygon[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sides` | `int` | none | the number of sides, a whole number of 3 or more | see meaning |
  | `circumradius` | `T` | length unit | the distance from the middle to a corner; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(RegularPolygon[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

## Circular parts

### `NewCircularSector`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

- **Call:** `sections.NewCircularSector(radius, halfAngle T) (CircularSector[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | length unit | the radius; a length | It must be a finite number greater than 0. |
  | `half_angle` | `T` | radian | half of the opening angle, in radians | greater than 0 and not more than pi. |

- **Result:** Go type `(CircularSector[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewSemicircle`

**In plain words:** Makes a half disc. Use it for half of a round bar.

- **Call:** `sections.NewSemicircle(diameter T) (Semicircle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length unit | the width of the full circle; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Semicircle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter). Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the input and stores it.

### `NewCircularSegment`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

- **Call:** `sections.NewCircularSegment(radius, halfAngle T) (CircularSegment[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius` | `T` | length unit | the radius; a length | It must be a finite number greater than 0. |
  | `half_angle` | `T` | radian | half of the angle that the cut spans, in radians | greater than 0 and not more than pi. |

- **Result:** Go type `(CircularSegment[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them. The section step uses strip quadrature.

### `NewIShape`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

- **Call:** `sections.NewIShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T) (IShape[T], error)`
- **Inputs:** none.
- **Result:** Go type `(IShape[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewIShapeSymmetric`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

- **Call:** `sections.NewIShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness T) (IShape[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | `T` | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | `T` | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | `T` | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(IShape[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewIShapeSymmetricFilleted`

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

- **Call:** `sections.NewIShapeSymmetricFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius T) (IShape[T], error)`
- **Inputs:** `depth` is the total height, with both flanges; a length. `flangeWidth` is the width of the flange, with the web; a length. `flangeThickness` is the thickness of a flange; a length. `webThickness` is the thickness of the web; a length. `rootRadius` is the radius of the four inside corners; a length. Each must be a finite number greater than 0. Also `2*rootRadius < depth - 2*flangeThickness` and `2*rootRadius < flangeWidth - webThickness`.
- **Result:** Go type `(IShape[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `root_radius` is too large for the web and the flanges. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs. Each fillet adds a square of side r and removes a quarter disc.

### `NewChannel`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

- **Call:** `sections.NewChannel(depth, flangeWidth, flangeThickness, webThickness T) (Channel[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | `T` | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | `T` | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | `T` | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Channel[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewTee`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

- **Call:** `sections.NewTee(depth, flangeWidth, flangeThickness, webThickness T) (Tee[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | `T` | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | `T` | length unit | the thickness of a flange; less than `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | `T` | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Tee[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them. The depth includes the flange.

### `NewAngle`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

- **Call:** `sections.NewAngle(legX, legY, thickness T) (Angle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg_x` | `T` | length unit | the length of the leg along x, with the corner; a length | It must be a finite number greater than 0. |
  | `leg_y` | `T` | length unit | the length of the leg along y, with the corner; a length | It must be a finite number greater than 0. |
  | `thickness` | `T` | length unit | the thickness of both legs; less than both legs; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Angle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewAngleEqual`

**In plain words:** Makes an L-shaped angle with two equal legs.

- **Call:** `sections.NewAngleEqual(leg, thickness T) (Angle[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `leg` | `T` | length unit | the length of each leg, with the corner; a length | It must be a finite number greater than 0. |
  | `thickness` | `T` | length unit | the thickness; less than `leg`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(Angle[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `NewZShape`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

- **Call:** `sections.NewZShape(depth, flangeWidth, flangeThickness, webThickness T) (ZShape[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `depth` | `T` | length unit | the total height, with both flanges; a length | It must be a finite number greater than 0. |
  | `flange_width` | `T` | length unit | the width of the flange, with the web; a length | It must be a finite number greater than 0. |
  | `flange_thickness` | `T` | length unit | the thickness of a flange; less than half of `depth`; a length | It must be a finite number greater than 0. |
  | `web_thickness` | `T` | length unit | the thickness of the web; less than `flange_width`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(ZShape[T], error)`. A shape value. Call `Shape::section` on it to get the numbers.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It checks the inputs and stores them.

### `Rectangle.Width`

**In plain words:** Tells you the width that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Width(...) (?)` where `x` is a `Rectangle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The width, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Rectangle.Height`

**In plain words:** Tells you the height that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Height(...) (?)` where `x` is a `Rectangle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The height, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Circle.Diameter`

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Diameter(...) (?)` where `x` is a `Circle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The diameter, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `HollowCircle.Diameter`

**In plain words:** Tells you the outer diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Diameter(...) (?)` where `x` is a `HollowCircle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The outer diameter, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `HollowCircle.Thickness`

**In plain words:** Tells you the wall thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Thickness(...) (?)` where `x` is a `HollowCircle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The wall thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

## Hollow boxes and ellipses

### `CircularSector.Radius`

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Radius(...) (?)` where `x` is a `CircularSector[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The radius, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `CircularSector.HalfAngle`

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:** `x.HalfAngle(...) (?)` where `x` is a `CircularSector[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The half angle, in the length unit that you used. It is in radians.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Semicircle.Diameter`

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Diameter(...) (?)` where `x` is a `Semicircle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The diameter, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `CircularSegment.Radius`

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Radius(...) (?)` where `x` is a `CircularSegment[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The radius, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `CircularSegment.HalfAngle`

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

- **Call:** `x.HalfAngle(...) (?)` where `x` is a `CircularSegment[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The half angle, in the length unit that you used. It is in radians.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

## I, channel, tee, angle and Z shapes

### `IShape.Depth`

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Depth(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The total depth, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.RootRadius`

**In plain words:** Tells you the root radius of the fillets that the shape stores. Use it to check a shape that you made.

- **Call:** `x.RootRadius() T` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `T`. The root radius, in the length unit that you used. Zero for a shape without fillets.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.TopWidth`

**In plain words:** Tells you the top flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `x.TopWidth(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The top flange width, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.TopThickness`

**In plain words:** Tells you the top flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.TopThickness(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The top flange thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.BottomWidth`

**In plain words:** Tells you the bottom flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `x.BottomWidth(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The bottom flange width, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.BottomThickness`

**In plain words:** Tells you the bottom flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.BottomThickness(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The bottom flange thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `IShape.WebThickness`

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.WebThickness(...) (?)` where `x` is a `IShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The web thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Angle.LegX`

**In plain words:** Tells you the leg length along x that the shape stores. Use it to check a shape that you made.

- **Call:** `x.LegX(...) (?)` where `x` is a `Angle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The leg length along x, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Angle.LegY`

**In plain words:** Tells you the leg length along y that the shape stores. Use it to check a shape that you made.

- **Call:** `x.LegY(...) (?)` where `x` is a `Angle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The leg length along y, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Angle.Thickness`

**In plain words:** Tells you the thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Thickness(...) (?)` where `x` is a `Angle[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `ZShape.Depth`

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

- **Call:** `x.Depth(...) (?)` where `x` is a `ZShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The total depth, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `ZShape.FlangeWidth`

**In plain words:** Tells you the flange width that the shape stores. Use it to check a shape that you made.

- **Call:** `x.FlangeWidth(...) (?)` where `x` is a `ZShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The flange width, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `ZShape.FlangeThickness`

**In plain words:** Tells you the flange thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.FlangeThickness(...) (?)` where `x` is a `ZShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The flange thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `ZShape.WebThickness`

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

- **Call:** `x.WebThickness(...) (?)` where `x` is a `ZShape[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. The web thickness, in the length unit that you used.
- **Errors:** none. The function never fails.
- **Method:** It returns the stored value.

### `Polygon`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

- **Call:** `sections.Polygon(vertices [][2]T) (Section[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | length unit | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** Go type `(Section[T], error)`. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.
- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross. Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrTooFewVertices)` `errors.Is(err, sections.ErrZeroArea)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It applies Green's theorem to the edges.

### `PolygonPlastic`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

- **Call:** `sections.PolygonPlastic(vertices [][2]T) (Plastic[T], error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `vertices` | `[][2]T` | length unit | a list of at least 3 corner points `[x, y]`, in one length unit | List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite. |

- **Result:** Go type `(Plastic[T], error)`. A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).
- **Errors:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrTooFewVertices)` `errors.Is(err, sections.ErrZeroArea)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It finds the equal-area lines, then takes the moment of each half about them.

### `TorsionCircle`

**In plain words:** Tells you how well a solid round bar resists twisting.

- **Call:** `sections.TorsionCircle(diameter T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length unit | the width of the bar; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It uses the exact formula for a circle.

### `TorsionEllipse`

**In plain words:** Tells you how well a solid oval bar resists twisting.

- **Call:** `sections.TorsionEllipse(width, height T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length unit | the full size along x; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the full size along y; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It uses the exact formula for an ellipse.

### `TorsionEquilateralTriangle`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

- **Call:** `sections.TorsionEquilateralTriangle(side T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `side` | `T` | length unit | the length of one side; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It uses the exact formula for an equilateral triangle.

### `TorsionHollowCircle`

**In plain words:** Tells you how well a round pipe resists twisting.

- **Call:** `sections.TorsionHollowCircle(diameter, thickness T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diameter` | `T` | length unit | the outer width; a length | It must be a finite number greater than 0. |
  | `thickness` | `T` | length unit | the wall; less than half of `diameter`; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It uses the exact formula for a ring.

### `TorsionRectangle`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

- **Call:** `sections.TorsionRectangle(width, height T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `T` | length unit | one side; a length | It must be a finite number greater than 0. |
  | `height` | `T` | length unit | the other side; a length | It must be a finite number greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It sums an exact series.

### `TorsionThinWallClosed`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

- **Call:** `sections.TorsionThinWallClosed(enclosedArea T, segments [][2]T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enclosed_area` | `T` | none | the area inside the wall midline, in unit^2 | finite and greater than 0. |
  | `segments` | `[][2]T` | length unit | a list of `[length, thickness]` pairs for the wall pieces, in your length unit | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed. Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

### `TorsionThinWallOpenApprox`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

- **Call:** `sections.TorsionThinWallOpenApprox(segments [][2]T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `segments` | `[][2]T` | length unit | a list of `[length, thickness]` pairs for the strips, in your length unit | The list must not be empty. Each number is finite and greater than 0. |

- **Result:** Go type `(T, error)`. The the torsion constant, in unit^4.
- **Errors:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin. Test the error with `errors.Is(err, sections.ErrInvalidInput)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It sums length times thickness cubed over all strips, then divides by 3.

## Batch

### `Shift`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

- **Call:** `sections.Shift(m Moments[T], area, dx, dy T) Moments[T]`
- **Inputs:** none.
- **Result:** Go type `Moments[T]`. A `Moments` record about the new axes.
- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. Test the error with `errors.Is` or `errors.As`.
- **Method:** It applies the parallel-axis rule: add area times the distance squared.

### `Rotate`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

- **Call:** `sections.Rotate(m Moments[T], angle T) Moments[T]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `T` | none | a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4 | Use finite numbers. |
  | `angle` | `int` | radian | the turn of the axes, in radians, counterclockwise | see meaning |

- **Result:** Go type `Moments[T]`. A `Moments` record about the turned axes.
- **Errors:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field. Test the error with `errors.Is` or `errors.As`.
- **Method:** It applies the tensor rotation formulas.

### `NewComposite`

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

- **Call:** `sections.NewComposite() Composite[T]`
- **Inputs:** none.
- **Result:** Go type `Composite[T]`. An empty `Composite`.
- **Errors:** none. The function never fails.
- **Method:** It sets all sums to 0.

### `Composite.Add`

**In plain words:** Adds one part to a composite section, in a place that you choose. Use it once for each part. Give a hole a weight of -1.

- **Call:** `x.Add(...) (?)` where `x` is a `Composite[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. Nothing. The part is added to the sum.
- **Errors:** `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`InvalidInput`). A refused part changes nothing. Test the error with `errors.Is(err, sections.ErrInvalidInput)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It moves the part, then adds its weighted area and moments to the sums.

### `Composite.Section`

**In plain words:** Gives the section numbers of all parts together.

- **Call:** `x.Section(...) (?)` where `x` is a `Composite[T]`
- **Inputs:** none.
- **Result:** Go type `(Section[T], error)`. A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4.
- **Errors:** There is no part, or the weighted area is not greater than 0 (`ZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`OutOfRange`). Test the error with `errors.Is(err, sections.ErrZeroArea)` `errors.Is(err, sections.ErrOutOfRange)`, or get the fields with `errors.As`. Correct the input that the error names.
- **Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

## Moments and axes

### Principal axes: `PrincipalOf`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

- **Call:** `sections.PrincipalOf(m Moments[T]) Principal[T]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `Moments[T]` (fields `Ixx`, `Iyy`, `Ixy`) | length^4 | The second moments about the centroid | Use finite numbers |

- **Result:** A `Principal[T]` struct with the fields `I1` (larger, length^4), `I2` (smaller, length^4) and `Theta` (radian, the angle from the x axis to the axis of `I1`, in (-pi/2, pi/2]).
- **Errors:** none. It does not check its inputs and returns no `error`. A NaN or infinite input gives a NaN or infinite field.
- **Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.


### NewChannelFilleted

**Call:** `shape, err := sections.NewChannelFilleted[float64] (10, 6, 1, 0.5, 0.4)`, then `s, err := shape.Section()`. Use `[float32]` for single precision.

**In plain words:** Makes a channel with two rounded inside corners.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A stored section. Area uses L², moments L⁴ and elastic moduli L³. Plastic moduli are absent for positive radius or slope; zero keeps the sharp section.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `s.Area = 16.068673` (six decimal places).

### NewTeeFilleted

**Call:** `shape, err := sections.NewTeeFilleted[float64] (10, 6, 1, 0.5, 0.4)`, then `s, err := shape.Section()`. Use `[float32]` for single precision.

**In plain words:** Makes a tee with two rounded corners below the flange.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A stored section. Area uses L², moments L⁴ and elastic moduli L³. Plastic moduli are absent for positive radius or slope; zero keeps the sharp section.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `s.Area = 10.568673` (six decimal places).

### NewAngleFilleted

**Call:** `shape, err := sections.NewAngleFilleted[float64] (6, 10, 1, 0.4)`, then `s, err := shape.Section()`. Use `[float32]` for single precision.

**In plain words:** Makes an angle with one rounded inside corner.

**Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A stored section. Area uses L², moments L⁴ and elastic moduli L³. Plastic moduli are absent for positive radius or slope; zero keeps the sharp section.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Example:** The call above gives `s.Area = 15.034336` (six decimal places).

### NewIShapeSymmetricTapered

**Call:** `shape, err := sections.NewIShapeSymmetricTapered[float64] (10, 6, 1, 0.5, 0.1)`, then `s, err := shape.Section()`. Use `[float32]` for single precision.

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A stored section. Area uses L², moments L⁴ and elastic moduli L³. Plastic moduli are absent for positive radius or slope; zero keeps the sharp section.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above gives `s.Area = 17.512500` (six decimal places).

### NewChannelTapered

**Call:** `shape, err := sections.NewChannelTapered[float64] (10, 6, 1, 0.5, 0.1)`, then `s, err := shape.Section()`. Use `[float32]` for single precision.

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A stored section. Area uses L², moments L⁴ and elastic moduli L³. Plastic moduli are absent for positive radius or slope; zero keeps the sharp section.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Example:** The call above gives `s.Area = 19.025000` (six decimal places).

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

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change: same signature, same result bits, no new argument. A caller who wants a standard deviation adds a `U` to the name and gives one `Measured` (value and standard deviation) for each input, in the order of the plain function. `TorsionCircleU`, `TorsionHollowCircleU`, `TorsionEllipseU`, `TorsionEquilateralTriangleU`, `TorsionRectangleU`, `ShiftU` and `RotateU` are the forms in scope. The value has the same bits as the plain result.

```go
j, err := sections.TorsionCircle(10.0) // plain call
u, err := sections.TorsionCircleU(sections.Measured[float64]{Value: 10.0, StdDev: 0.1}) // u.Value == j, u.StdDev is the standard deviation
```

The forms with the ending `Propagate` take slices of values and standard deviations, an optional correlation matrix (`nil` is the identity) and give the full gradient. A standard deviation that is negative, infinite or NaN gives a `*BadStdDevError` that names the input; a bad matrix gives a `*BadCorrelationError`. When a value plus or minus 2 standard deviations leaves the range of an input, `err` is nil, the `Warning` field names the input (`near_limit: diameter`) and `String` shows it. An output that is unavailable has NaN and an `Err` field (`*UnavailableError`). The inputs count as independent unless you give a correlation matrix to a form with the ending `Propagate`.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/CHANGELOG.md) and [go/CHANGELOG.md](https://github.com/ricemath/ricemath-sections/blob/main/go/CHANGELOG.md).

### 0.1.2

- The Go module `ricemath.com/sections` has the version of the Rust crate. It is on proxy.golang.org, so `go get ricemath.com/sections@v0.1.2` works. To build it from a checkout, see [Install](#install).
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

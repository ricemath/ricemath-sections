# Pure Go package

The `go/` module is a pure Go port of the section API, with no C or Rust runtime.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Module, Float, results, errors, transforms and basic shapes | done |
| 2 | Hollow rectangle, ellipse and hollow ellipse | done |
| 3 | Triangle, trapezoid and regular polygon | done |
| 4 | Circular sector, semicircle and circular segment | done |
| 5 | I shapes, channel and tee | done |
| 6 | Angle, Z shape and composite | done |
| 7 | Polygon, polygon plastic and torsion functions | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package over the Rust C library | planned |

## Use

Module path: `github.com/ricemath/ricemath-sections-rust/go`. Package name: `sections`.
Use Go 1.24 or newer. The module uses the standard library only: no third-party
module, `require` dependency or `go.sum`.

The module is not published. Use a local clone and add these lines to your own
application's `go.mod` (adjust the local path):

```gomod
require github.com/ricemath/ricemath-sections-rust/go v0.0.0

replace github.com/ricemath/ricemath-sections-rust/go => ../ricemath-sections-rust/go
```

Import it with:

```go
import sections "github.com/ricemath/ricemath-sections-rust/go"
```

The package gives geometry only. It is unit-neutral: give every length in one
unit L. Area is in L², moduli in L³, second moments and torsion constants in L⁴;
angles are in radians. There is no shape database, material data or design code
check. The results are not a design; the user is responsible for their use.

## API

`Float` accepts `float32` and `float64`, including named types with those underlying
types. Types and calculation functions are generic over `T Float`. For example,
`NewRectangle[float32](4, 6)` uses float32; `NewRectangle(4.0, 6.0)` infers float64.
A checked constructor returns `(ShapeType[T], error)`. Call its `Section()` method
to obtain `(Section[T], error)`. Check both errors. Construct shapes with their
constructors; an uninitialized shape does not represent checked dimensions.

Rust `Shape::new` constructors follow the Go `NewShape` naming pattern:

| Rust type or constructor | Go type | Go constructor |
|---|---|---|
| `Rectangle::new` | `Rectangle` | `NewRectangle` |
| `Circle::new` | `Circle` | `NewCircle` |
| `HollowCircle::new` | `HollowCircle` | `NewHollowCircle` |
| `HollowRectangle::new` | `HollowRectangle` | `NewHollowRectangle` |
| `Ellipse::new` | `Ellipse` | `NewEllipse` |
| `HollowEllipse::new` | `HollowEllipse` | `NewHollowEllipse` |
| `Triangle::new` | `Triangle` | `NewTriangle` |
| `Trapezoid::new` | `Trapezoid` | `NewTrapezoid` |
| `RegularPolygon::new` | `RegularPolygon` | `NewRegularPolygon` |
| `CircularSector::new` | `CircularSector` | `NewCircularSector` |
| `CircularSegment::new` | `CircularSegment` | `NewCircularSegment` |
| `Semicircle::new` | `Semicircle` | `NewSemicircle` |
| `IShape::new` | `IShape` | `NewIShape` |
| `IShape::symmetric` | `IShape` | `NewIShapeSymmetric` |
| `Channel::new` | `Channel` | `NewChannel` |
| `Tee::new` | `Tee` | `NewTee` |
| `Angle::new` | `Angle` | `NewAngle` |
| `Angle::equal` | `Angle` | `NewAngleEqual` |
| `ZShape::new` | `ZShape` | `NewZShape` |
| `Composite::new` | `Composite` | `NewComposite` (call `NewComposite[T]()`) |

Constructor argument order and dimension checks match Rust. Standard shapes use
the lower-left corner of their bounding box as origin. Polygon and composite
results retain the caller's frame. Dimensions must be finite and positive;
inner dimensions and walls must fit inside their outer dimensions.

| Rust item | Go item | Use |
|---|---|---|
| `Float` | `Float` | numeric type constraint |
| `Shape` / `Shape::section` | `Shape` / `Section()` | shape interface and method |
| `Section` | `Section` | section result |
| `Plastic` | `Plastic` | polygon plastic result |
| `Moments` | `Moments` | Ixx, Iyy, Ixy |
| `Principal` | `Principal` | I1, I2, Theta |
| `VERSION` | `Version` | package version |
| `Composite::add` | `Add(part, dx, dy, angle, weight)` | turn, move, then weight a Section value |
| `Composite::section` | `Section()` | summed section; plastic moduli absent |
| `polygon` | `Polygon` | simple boundary as `[][2]T`, either vertex order |
| `polygon_plastic` | `PolygonPlastic` | plastic moduli and equal-area axes |
| `shift` | `Shift` | parallel-axis rule |
| `rotate` | `Rotate` | moments about turned axes |
| `principal` | `PrincipalOf` | principal moments and angle |
| `torsion_circle` | `TorsionCircle` | full diameter |
| `torsion_hollow_circle` | `TorsionHollowCircle` | outer diameter and wall |
| `torsion_ellipse` | `TorsionEllipse` | full width and height |
| `torsion_equilateral_triangle` | `TorsionEquilateralTriangle` | side length |
| `torsion_rectangle` | `TorsionRectangle` | width and height; series solution |
| `torsion_thin_wall_closed` | `TorsionThinWallClosed` | enclosed area and `[][2]T` length/thickness pairs |
| `torsion_thin_wall_open_approx` | `TorsionThinWallOpenApprox` | length/thickness pairs; thin-wall approximation |

`Shift`, `Rotate` and `PrincipalOf` return values directly and do not check
inputs. `Rotate` turns axes counterclockwise; to turn an area in a fixed frame,
use the negative angle. `Composite.Add` turns a part about its own origin before
moving it. Weight 1 adds solid area; -1 removes a hole; another finite nonzero
weight is a modular ratio. Use `NewComposite[T]()` to initialize the accumulator.
Polygon self-intersection is not checked. The closing edge is implied.

Read accessors map snake_case to exported Go methods without underscores:

| Rust accessor | Go method |
|---|---|
| `width`, `height`, `diameter`, `thickness` | `Width()`, `Height()`, `Diameter()`, `Thickness()` |
| `inner_width`, `inner_height` | `InnerWidth()`, `InnerHeight()` |
| `base`, `apex_offset` | `Base()`, `ApexOffset()` |
| `bottom_width`, `top_width` | `BottomWidth()`, `TopWidth()` |
| `sides`, `circumradius` | `Sides()`, `Circumradius()` |
| `radius`, `half_angle` | `Radius()`, `HalfAngle()` |
| `depth`, `flange_width`, `flange_thickness`, `web_thickness` | `Depth()`, `FlangeWidth()`, `FlangeThickness()`, `WebThickness()` |
| `top_thickness`, `bottom_thickness` | `TopThickness()`, `BottomThickness()` |
| `leg_x`, `leg_y` | `LegX()`, `LegY()` |

Result fields have the Rust meanings:

| Rust Section fields | Go Section fields |
|---|---|
| `area`, `cx`, `cy` | `Area`, `Cx`, `Cy` |
| `ixx`, `iyy`, `ixy`, `polar` | `Ixx`, `Iyy`, `Ixy`, `Polar` |
| `i1`, `i2`, `theta` | `I1`, `I2`, `Theta` |
| `rx`, `ry`, `r1`, `r2` | `Rx`, `Ry`, `R1`, `R2` |
| `c_left`, `c_right`, `c_bottom`, `c_top` | `CLeft`, `CRight`, `CBottom`, `CTop` |
| `zx_bottom`, `zx_top`, `zy_left`, `zy_right` | `ZxBottom`, `ZxTop`, `ZyLeft`, `ZyRight` |
| `zpx: Option<T>`, `zpy: Option<T>` | `Zpx`, `Zpy`, with `HasZpx` / `HasZpy` |

Read a plastic modulus only when its `HasZpx` or `HasZpy` flag is true. False
corresponds to Rust `None`, and the numeric field is zero. `Plastic` fields
`zpx`, `zpy`, `x_pna`, `y_pna` become `Zpx`, `Zpy`, `XPna`, `YPna`.
`Polar` is Ixx + Iyy, not the St. Venant torsion constant.

## Errors

Fallible calls return a Go `error`. Use `errors.Is` with a sentinel to classify
it, and `errors.As` with a pointer to the concrete error type to read details.
These checks also work through wrapped errors. The four Rust variants map to:

| Rust Error variant | Go sentinel | Go concrete type and fields |
|---|---|---|
| `InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` |
| `TooFewVertices { count }` | `ErrTooFewVertices` | `*TooFewVerticesError`: `Count` |
| `ZeroArea` | `ErrZeroArea` | `*ZeroAreaError` |
| `OutOfRange { name }` | `ErrOutOfRange` | `*OutOfRangeError`: `Name` |

Rust's `Error` enum is represented by these types, which implement Go's `error`
interface. Their `Error()` texts match Rust `Display`, substituting field values:

| Variant | Text |
|---|---|
| InvalidInput | `invalid input {name}: {reason}` |
| TooFewVertices | `a polygon needs at least 3 vertices, got {count}` |
| ZeroArea | `the area is 0` |
| OutOfRange | `result {name} is out of the range of the float type` |

Invalid dimensions, nonfinite coordinates, angles or weights return invalid
input. Fewer than three polygon vertices return too few vertices. A collinear
polygon, empty composite, or nonpositive weighted composite area returns zero
area. Nonfinite results or positive results below the type's smallest normal
value return out of range. Constructors check parameters in their declared order.

## Results and bits

Go results match Rust within the fixture tolerances `k * eps`, not in every bit.
The fixture comparisons apply the field scales defined by the replay helpers.
Go's `math.Sin`, `math.Cos`, `math.Atan2`, `math.Hypot` and `math.Exp` can give
other last bits than Rust's libm routines. `sqrt` is correctly rounded in both.
For `float32`, Go computes these math calls in `float64` and rounds once to
`float32`. Ordinary arithmetic still uses the selected `T`.

Products that feed a sum are written `T(x*y) + z`: the explicit conversion
requires rounding the product, so no architecture fuses it into an FMA
(fused multiply-add). This keeps that arithmetic step consistent across targets;
it does not make the transcendental functions bit-identical to Rust.

## Tests

The Go tests replay all six generated fixture files in `tests/fixtures/`:
`sections.tsv`, `sections_f32.tsv`, `torsion.tsv`, `torsion_f32.tsv`, `plastic.tsv`
and `plastic_f32.tsv`. They use the routes and scales of `tests/common/mod.rs`:
route O compares the 60-digit mpmath closed form, route S compares an independent
calculation without that closed form, and route P checks geometric properties.
Route X is a coarse numpy polygon check inside the generator, not a replay
column. The gate checks the fixture manifest; it does not regenerate fixtures.

`go/example_test.go` has six examples with `// Output:` blocks checked by Go.
`TestDocsGoHoldsTheExample` checks the two marked example bodies and their output
against this document, reporting the document line when output differs.
`TestDocsGoNamesEveryItem` reads the map in `TestEveryRustItemHasAGoForm` and checks
that every Go form appears here. Run the focused checks from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Its Go steps use the following commands (run from `go/` unless stated):

```sh
go build ./...
go vet ./...
# From the repository root; both commands must print nothing:
gofumpt -l go
goimports -l go
# Back in go/; golangci-lint reads go/.golangci.yml:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The final target checks big-endian compilation. Cross builds do not execute
tests on those targets. The gate sets `GOTOOLCHAIN=local`, `GOPROXY=off`,
`GOWORK=off` and clears `GOFLAGS`. Missing optional tools produce `SKIPPED` lines.
Without a C compiler it runs tests without the race detector. A successful gate
ends with `GATE GREEN`.

## Example

The following bodies are copied from the marked parts of `ExampleComposite`
and `Example_errors` in `go/example_test.go`. Use them inside a function with
imports `fmt`, `errors`, and `sections` as shown above. The other checked examples
show a diameter-100, wall-5 pipe, an I shape with float32 inputs, an L polygon,
and rectangle torsion. Every floating output uses ten significant digits.

```go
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
```

```go
_, err := sections.NewRectangle(-1.0, 2.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, sections.ErrInvalidInput))
var invalid *sections.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("name=%s reason=%s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
composite: area=20 cy=3 ixx=70.66666667
invalid input: true
name=width reason=must be finite and greater than 0
invalid input width: must be finite and greater than 0
```

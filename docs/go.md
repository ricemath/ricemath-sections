# Pure Go package

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Module, Float, results, errors, transforms, basic shapes | done |
| 2 | Hollow rectangle, ellipse, hollow ellipse | done |
| 3 | Triangle, trapezoid, regular polygon | done |
| 4 | Circular sector, semicircle, circular segment | done |
| 5 | I shapes, channel, tee | done |
| 6 | Angle, Z shape, composite | done |
| 7 | Polygon, polygon plastic, torsion | done |
| 8 | Document, checked examples, README | done |
| 9 | cgo package over the Rust C library | done |

## Use

Module `ricemath.com/sections`, package `sections`, requires Go 1.24 or newer and uses the standard library only. Install it from the module proxy:

```sh
go get ricemath.com/sections@latest
```

See [go/README.md](../go/README.md) for more.

Import as `sections "ricemath.com/sections"`. Geometry only, unit-neutral: use one length unit L; area is L², moduli L³, second moments and torsion constants L⁴. Angles are radians. No shape database, material data or design code checks. Results are not a design; the caller is responsible for their use.

## API

`Float` supports `float32` and `float64`, including named underlying types. Types and calculations use `T Float`. Rust `Shape::new` maps to `NewShape`: `NewRectangle[float32](4, 6)` selects float32; `NewRectangle(4.0, 6.0)` infers float64. Constructors return `(ShapeType[T], error)`; call `Section()` for `(Section[T], error)` and check both errors. Use checked constructors, not uninitialized shapes.

| Rust type / constructor | Go type | Go constructor |
|---|---|---|
| `Rectangle::new`, `Circle::new` | `Rectangle`, `Circle` | `NewRectangle`, `NewCircle` |
| `HollowCircle::new`, `HollowRectangle::new` | `HollowCircle`, `HollowRectangle` | `NewHollowCircle`, `NewHollowRectangle` |
| `Ellipse::new`, `HollowEllipse::new` | `Ellipse`, `HollowEllipse` | `NewEllipse`, `NewHollowEllipse` |
| `Triangle::new`, `Trapezoid::new` | `Triangle`, `Trapezoid` | `NewTriangle`, `NewTrapezoid` |
| `RegularPolygon::new`, `CircularSector::new` | `RegularPolygon`, `CircularSector` | `NewRegularPolygon`, `NewCircularSector` |
| `CircularSegment::new`, `Semicircle::new` | `CircularSegment`, `Semicircle` | `NewCircularSegment`, `NewSemicircle` |
| `IShape::new`, `IShape::symmetric` | `IShape` | `NewIShape`, `NewIShapeSymmetric` |
| `Channel::new`, `Tee::new` | `Channel`, `Tee` | `NewChannel`, `NewTee` |
| `Angle::new`, `Angle::equal` | `Angle` | `NewAngle`, `NewAngleEqual` |
| `ZShape::new` | `ZShape` | `NewZShape` |
| `Composite::new` | `Composite` | `NewComposite` (use `NewComposite[T]()`) |

| Rust item | Go item |
|---|---|
| `Float`, `Shape`, `Section`, `Plastic`, `Moments`, `Principal`, `VERSION` | `Float`, `Shape`, `Section`, `Plastic`, `Moments`, `Principal`, `Version` |
| `Shape::section`, `Composite::section`, `Composite::add` | `Section()`, `Section()`, `Add(part, dx, dy, angle, weight)` |
| `polygon`, `polygon_plastic` | `Polygon`, `PolygonPlastic` |
| `shift`, `rotate`, `principal` | `Shift`, `Rotate`, `PrincipalOf` |
| `torsion_circle`, `torsion_hollow_circle` | `TorsionCircle`, `TorsionHollowCircle` |
| `torsion_ellipse`, `torsion_equilateral_triangle` | `TorsionEllipse`, `TorsionEquilateralTriangle` |
| `torsion_rectangle` | `TorsionRectangle` |
| `torsion_thin_wall_closed`, `torsion_thin_wall_open_approx` | `TorsionThinWallClosed`, `TorsionThinWallOpenApprox` |
| `Section.zpx: Option<T>`, `Section.zpy: Option<T>` | `Zpx` / `HasZpx`, `Zpy` / `HasZpy` |

Argument order and checks match Rust. Accessors and result fields use exported names without underscores (`inner_width` → `InnerWidth()`, `zx_top` → `ZxTop`). `Plastic` has `Zpx`, `Zpy`, `XPna`, `YPna`. Read plastic moduli only when their `HasZpx` / `HasZpy` flag is true; false means Rust `None` and a zero numeric field. `Polar` is Ixx + Iyy, not a torsion constant.

Standard shapes start at the lower-left bounding-box corner. Polygon and composite retain the caller's frame. `Polygon` accepts `[][2]T` in either order, with implied closing edge; self-intersection is not checked. Thin-wall torsion takes length/thickness pairs. `Shift`, `Rotate`, `PrincipalOf` return values without input checks. `Rotate` turns axes counterclockwise; negate the angle to turn an area. `Composite.Add` turns about the part's origin, then moves it: weight 1 adds area, -1 removes a hole, another finite nonzero weight is a modular ratio. Composite plastic moduli are absent.

Not in the binding: the three Rust functions `ZShape::warping_constant`, `Channel::warping_constant` and `IShape::warping_constant` (the warping constant `Cw`) have no binding function; call them from Rust.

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

Use `errors.Is` with the four sentinels and `errors.As` with pointers to the concrete types for details, including through wrapped errors. These types represent Rust `Error`; `Error()` matches Rust `Display`, substituting field values:

| Rust variant | Go sentinel | Go type and fields | Display text |
|---|---|---|---|
| `InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` |
| `TooFewVertices { count }` | `ErrTooFewVertices` | `*TooFewVerticesError`: `Count` | `a polygon needs at least 3 vertices, got {count}` |
| `ZeroArea` | `ErrZeroArea` | `*ZeroAreaError` | `the area is 0` |
| `OutOfRange { name }` | `ErrOutOfRange` | `*OutOfRangeError`: `Name` | `result {name} is out of the range of the float type` |

## Results and bits

Go results match Rust within fixture tolerances `k * eps` with field scales, not in every bit. Go's `math.Sin`, `math.Cos`, `math.Atan2`, `math.Hypot`, `math.Exp` can give other last bits than Rust libm. `sqrt` is correctly rounded in both. For `float32`, Go computes these math calls in `float64` and rounds once; ordinary arithmetic uses `T`. Products feeding a sum use `T(x*y) + z`, forcing product rounding so no architecture fuses them into an FMA (fused multiply-add).

## Numbers with an uncertainty

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

Plain calls do not change: same signature, same result bits, no new argument. A caller who wants a standard deviation adds a `U` to the name and gives one `Measured` (value and standard deviation) for each input, in the order of the plain function. `TorsionCircleU`, `TorsionHollowCircleU`, `TorsionEllipseU`, `TorsionEquilateralTriangleU`, `TorsionRectangleU`, `ShiftU` and `RotateU` are the forms in scope. The value has the same bits as the plain result.

```go
j, err := sections.TorsionCircle(10.0) // plain call
u, err := sections.TorsionCircleU(sections.Measured[float64]{Value: 10.0, StdDev: 0.1}) // u.Value == j, u.StdDev is the standard deviation
```

The forms with the ending `Propagate` take slices of values and standard deviations, an optional correlation matrix (`nil` is the identity) and give the full gradient. A standard deviation that is negative, infinite or NaN gives a `*BadStdDevError` that names the input; a bad matrix gives a `*BadCorrelationError`. When a value plus or minus 2 standard deviations leaves the range of an input, `err` is nil, the `Warning` field names the input (`near_limit: diameter`) and `String` shows it. An output that is unavailable has NaN and an `Err` field (`*UnavailableError`). The module uses the standard library only. The reference table is `testdata/uncertain_reference.tsv`, a copy of `tests/data/uncertain_reference.tsv`.

## Tests

Go tests replay six files: `sections.tsv`, `sections_f32.tsv`, `torsion.tsv`, `torsion_f32.tsv`, `plastic.tsv`, `plastic_f32.tsv` in `tests/fixtures/`, with routes and scales from `tests/common/mod.rs`. Route O uses 60-digit mpmath closed forms; S uses independent calculations without those forms; P checks geometric properties. Route X is a coarse numpy polygon check inside the generator. The gate checks the fixture manifest without regenerating it.

Run `go test -race -run 'Example|Docs' -v ./...` from `go/` for six examples and two document tests. `TestDocsGoHoldsTheExample` checks marked code and output, reporting the document line on output drift. `TestDocsGoNamesEveryItem` checks the map in `TestEveryRustItemHasAGoForm`.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Go commands follow (from `go/` except the formatting commands):

```sh
go build ./...
go vet ./...
gofumpt -l go # repository root; must print nothing
goimports -l go # repository root; must print nothing
staticcheck ./...
golangci-lint run ./... # reads go/.golangci.yml
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Cross builds include big-endian linux/s390x; they do not execute target tests. The gate sets `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off`, clears `GOFLAGS`, skips unavailable optional tools, and falls back to tests without race detection when no C compiler exists. Success ends with `GATE GREEN`.

## Example

The marked bodies of `ExampleComposite` and `Example_errors` in `go/example_test.go` follow. Use inside a function with imports `fmt`, `errors` and `sections` above. Other checked examples cover a diameter-100, wall-5 pipe, float32 I shape, L polygon and rectangle torsion. Floating output uses ten significant digits.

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

## cgo package

The optional package is `ricemath.com/sections/cgo`
(package name `sectionscgo`). Build the Rust static library from the repository root first:

```sh
cargo build --release -p ricemath-sections-capi -j 2
cd go
CGO_ENABLED=1 go test -race ./cgo
```

It needs cgo, a C compiler, and `target/release/libricemath_sections_capi.a` for the
host platform. Import it as:

```go
import sectionscgo "ricemath.com/sections/cgo"
```

Functions such as `Rectangle(w, h)` return `sections.Section[float64]` and an error;
`RectangleF32` takes float32 inputs and returns `sections.Section[float32]`.
All C core calculations have wrappers, including polygon plastic moduli, the seven
torsion functions, and `Shift`, `Rotate`, `PrincipalOf` (which also return errors).
`Composite` accepts `[]Part`; `CompositeF32` accepts `[]PartF32`. Their `Shape` numbers
and six constructor `Params` follow [the C API](c-api.md); `Dx`, `Dy`, `Angle`, and
`Weight` specify placement. Empty buffers reach the bridge as nil with count zero;
local C sentinels let the core return the same geometry errors as pure Go.
Errors use the pure Go error types and sentinels. The bridge reads caller-owned C
details in the calculation call; no stored error or OS-thread locking is needed.
Absent plastic moduli have false `HasZpx` / `HasZpy` flags.

The cgo results retain the bits of the Rust calculations, including its libm math.
Pure Go agrees within the fixture tolerances. `TestAgreement` replays every row of
all six fixture files, compares full error records, and compares all present value
fields within twice the route O tolerance (`2 * k * eps * scale`). Its equal-bit
counts below mean every numeric field in a successful row has equal bits, including
signed zero and the angle even where the fixture permits any principal angle:

| Precision | Equal-bit value rows | Share |
|---|---:|---:|
| float64 | 269 / 320 | 84.06% |
| float32 | 264 / 268 | 98.51% |
| Total | 533 / 588 | 90.65% |

One run of `go test -run '^$' -bench . -benchtime 200ms ./cgo` on an Intel Core
i7-11850H gave these results. The polygon has 64 vertices; timings depend on the host
and system load. The gate also runs all four benchmarks once with `-benchtime 1x`.

| Benchmark | ns/op |
|---|---:|
| BenchmarkIShapeGo | 1982 |
| BenchmarkIShapeCgo | 2605 |
| BenchmarkPolygonGo | 4546 |
| BenchmarkPolygonCgo | 5220 |

Choose pure Go by default for portability and simple builds; it was faster in this
run. Choose cgo when Rust's exact result bits are needed. With `CGO_ENABLED=0`, only
the cgo package comment is built; calculations remain available in pure Go.

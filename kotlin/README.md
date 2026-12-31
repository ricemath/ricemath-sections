# Kotlin: ricemath-sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)


Measure the geometry of a beam, bar, tube or other flat cross section.
Get its area, centroid, bending moments, elastic moduli and available plastic moduli.
Torsion functions and triangle-mesh functions also give torsion, warping and shear properties.
These are geometric results. They do not check a design or select a material.

This package is a thin Kotlin layer over the [Java package](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md).
It adds named and default arguments. It does no calculation: each call goes to the Java class, and from there to the C library.

## Install

Use a desktop or server JVM with Java 22 or later. The package does not run on Android.
implementation("com.ricemath:ricemath-sections:0.1.2")

If the registry does not have this version, build it from the source:

1. Run `cargo build --release -p ricemath-sections-capi` to build the C library.
2. Compile the Java files: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin.jar $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Put `build/java`, `build/kotlin.jar` and `kotlin-stdlib.jar` on the class path of your program.
5. Start Java with `--enable-native-access=ALL-UNNAMED` and `-Dricemath.sections.lib=<path of the checkout>/target/release/libricemath_sections_capi.so`.

The library file is `libricemath_sections_capi.so` on Linux, `libricemath_sections_capi.dylib` on macOS and `ricemath_sections_capi.dll` on Windows.

## Example

```kotlin
import com.ricemath.sections.kotlin.Measured
import com.ricemath.sections.kotlin.Sections
import com.ricemath.sections.kotlin.SectionsException

fun main() {
    val section = Sections.rectangle(width = 0.2, height = 0.4)
    println("area = ${section.area}")
    println("ixx = ${section.ixx}")
    val j = Sections.torsionCircle(Measured(0.1, 0.001))
    println("j = ${j.value()}, std dev = ${j.stdDev()}")
    try {
        Sections.rectangle(width = -1.0, height = 2.0)
    } catch (error: SectionsException) {
        println("error: ${error.kind} on ${error.field}: ${error.reason}")
    }
}
```

Output:

```text
area = 0.08000000000000002
ixx = 0.001066666666666667
j = 9.817477042468107E-6, std dev = 3.926990816987242E-7
error: INVALID_INPUT on width: must be finite and greater than 0
```

## Results and errors

Call the functions of `com.ricemath.sections.kotlin.Sections`. A `Double` input selects the `Double` function. A `Float` input selects the `Float` function.
A result has named fields: `section.area`, `section.cx`, `section.ixx`. The float results have the suffix `F32`, for example `SectionF32`.
`zpx` or `zpy` is `NaN` when the shape has no closed form for that plastic modulus.
Each function has a KDoc comment that names its C function.

An error is a `SectionsException`. It has `kind`, `field` (the input or result that failed) and `reason`.
Read `kind` first. A bad Java array length raises `IllegalArgumentException`.
A calculation never returns a status code.

A call with a `Measured` input gives an `UncertainResult`. `Measured(value, stdDev)` holds a value and its standard deviation.
`stdDev` is 0 for an exact input. Read the result with `value()`, `stdDev()` and `gradient()`.
Always read `warnings()` too: a status of success does not mean that the note is empty.
The warning `near_limit` says that an input is within 2 standard deviations of its limit; the result is still valid.
When `isAvailable()` is false, the output has no value (a jump), and `reason()` tells why.
`shift` and `rotate` give an `UncertainMoments` with the results `ixx`, `iyy` and `ixy`.
The functions with the ending `Propagate` take arrays of values and standard deviations, and an optional correlation matrix (`corr`, default none).

## Functions

The `Double`, `Float`, `Measured` and `Propagate` forms of a function share one line.
A slice is a `DoubleArray` or a `FloatArray`. Coordinates are consecutive x, y pairs.
Triangle indices are a `LongArray`, three node indices for each triangle.
Lengths are in one unit, and angles are in radians. A moment of area is in length to the fourth power.
A composite part is made with `Sections.part(shape, params, dx = 0.0, dy = 0.0, angle = 0.0, weight = 1.0)`.
The library has no `bulk` or `batch` call in the C headers now; `kotlin/not-in-this-package.tsv` lists each C function that this package does not call.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `rectangle` | `width`: a length, `height`: a length | A shape value | Double, Float |
| `circle` | `diameter`: a length | A shape value | Double, Float |
| `hollowCircle` | `diameter`: a length, `thickness`: a length | A shape value | Double, Float |
| `hollowRectangle` | `width`: a length, `height`: a length, `thickness`: a length | A shape value | Double, Float |
| `hollowRectangleRounded` | `width`: a length, `height`: a length, `thickness`: a length, `outerRadius`: a length | A shape value | Double, Float |
| `ellipse` | `width`: a length, `height`: a length | A shape value | Double, Float |
| `hollowEllipse` | `width`: a length, `height`: a length, `innerWidth`: a length, `innerHeight`: a length | A shape value | Double, Float |
| `triangle` | `base`: a length, `height`: a length, `apexOffset`: any finite number | A shape value | Double, Float |
| `trapezoid` | `bottomWidth`: a length, `topWidth`: a length, `height`: a length | A shape value | Double, Float |
| `regularPolygon` | `sides`: number, `circumradius`: a length | A shape value | Double, Float |
| `circularSector` | `radius`: a length, `halfAngle`: greater than 0 and not more than pi | A shape value | Double, Float |
| `circularSegment` | `radius`: a length, `halfAngle`: greater than 0 and not more than pi | A shape value | Double, Float |
| `semicircle` | `diameter`: a length | A shape value | Double, Float |
| `iShape` | `depth`: a length, `topWidth`: a length, `topThickness`: a length, `bottomWidth`: a length, `bottomThickness`: a length, `webThickness`: a length | A shape value | Double, Float |
| `iShapeSymmetric` | `depth`: a length, `flangeWidth`: a length, `flangeThickness`: a length, `webThickness`: a length | A shape value | Double, Float |
| `iShapeSymmetricFilleted` | `depth`: a length, `flangeWidth`: a length, `flangeThickness`: a length, `webThickness`: a length, `rootRadius`: a length | A shape value | Double, Float |
| `channelFilleted` | `depth`: number, `flangeWidth`: number, `flangeThickness`: number, `webThickness`: number, `rootRadius`: number | A shape on which you call `Shape::section` | Double, Float |
| `teeFilleted` | `depth`: number, `flangeWidth`: number, `flangeThickness`: number, `webThickness`: number, `rootRadius`: number | A shape on which you call `Shape::section` | Double, Float |
| `angleFilleted` | `legX`: number, `legY`: number, `thickness`: number, `rootRadius`: number | A shape on which you call `Shape::section` | Double, Float |
| `iShapeSymmetricTapered` | `depth`: number, `flangeWidth`: number, `flangeThickness`: number, `webThickness`: number, `slope`: number | A shape on which you call `Shape::section` | Double, Float |
| `channelTapered` | `depth`: number, `flangeWidth`: number, `flangeThickness`: number, `webThickness`: number, `slope`: number | A shape on which you call `Shape::section` | Double, Float |
| `channel` | `depth`: a length, `flangeWidth`: a length, `flangeThickness`: a length, `webThickness`: a length | A shape value | Double, Float |
| `tee` | `depth`: a length, `flangeWidth`: a length, `flangeThickness`: a length, `webThickness`: a length | A shape value | Double, Float |
| `angle` | `legX`: a length, `legY`: a length, `thickness`: a length | A shape value | Double, Float |
| `angleEqual` | `leg`: a length, `thickness`: a length | A shape value | Double, Float |
| `zShape` | `depth`: a length, `flangeWidth`: a length, `flangeThickness`: a length, `webThickness`: a length | A shape value | Double, Float |
| `polygon` | `xy`: number | A `Section`: a record of the area, the centroid, the second moments, the section moduli and more | Double, Float |
| `polygonPlastic` | `xy`: number | A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit) | Double, Float |
| `composite` | `parts`: number | An empty `Composite` | Double, Float |
| `torsionCircle` | `diameter`: a length | The the torsion constant, in unit^4 | Double, Float, Measured, Propagate |
| `torsionHollowCircle` | `diameter`: a length, `thickness`: a length | The the torsion constant, in unit^4 | Double, Float, Measured, Propagate |
| `torsionEllipse` | `width`: a length, `height`: a length | The the torsion constant, in unit^4 | Double, Float, Measured, Propagate |
| `torsionEquilateralTriangle` | `side`: a length | The the torsion constant, in unit^4 | Double, Float, Measured, Propagate |
| `torsionRectangle` | `width`: a length, `height`: a length | The the torsion constant, in unit^4 | Double, Float, Measured, Propagate |
| `torsionThinWallClosed` | `enclosedArea`: finite and greater than 0, `segments`: number | The the torsion constant, in unit^4 | Double, Float |
| `torsionThinWallOpenApprox` | `segments`: number | The the torsion constant, in unit^4 | Double, Float |
| `femTorsionConstant` | `nodes`: number, `triangles`: number | Double | Double, Float |
| `femWarpingConstant` | `nodes`: number, `triangles`: number | Double | Double, Float |
| `femShearCentre` | `nodes`: number, `triangles`: number | Point | Double, Float |
| `femShearAreasPilkey` | `nodes`: number, `triangles`: number, `poissonRatio`: number | ShearAreas | Double, Float |
| `femShearAreasCowper` | `nodes`: number, `triangles`: number, `poissonRatio`: number | ShearAreas | Double, Float |
| `shift` | `ixx`: number, `iyy`: number, `ixy`: number, `area`: number, `dx`: number, `dy`: number | A `Moments` record about the new axes | Double, Float, Measured, Propagate |
| `rotate` | `ixx`: number, `iyy`: number, `ixy`: number, `angle`: number | A `Moments` record about the turned axes | Double, Float, Measured, Propagate |
| `principal` | `ixx`: number, `iyy`: number, `ixy`: number | A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the a | Double, Float |
| `errorKind` | `code`: number | ErrorKind | Double |
| `errorKindName` | `code`: number | String | Double |
| `statusName` | `status`: number | String | Double |
| `version` | none | String | Double |
| `part` | `shape`: shape number, `params`: lengths, `dx`, `dy`: lengths, `angle`: radians, `weight`: number | `Double` part of a composite | Double |
| `partF32` | `shape`: shape number, `params`: lengths, `dx`, `dy`: lengths, `angle`: radians, `weight`: number | `Float` part of a composite | Float |

### rectangle

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

### circle

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

### hollowCircle

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

### hollowRectangle

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

### hollowRectangleRounded

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

### ellipse

**In plain words:** Makes a solid oval. Use it for an oval bar.

### hollowEllipse

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

### triangle

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

### trapezoid

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

### regularPolygon

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

### circularSector

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

### circularSegment

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

### semicircle

**In plain words:** Makes a half disc. Use it for half of a round bar.

### iShape

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

### iShapeSymmetric

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

### iShapeSymmetricFilleted

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

### channelFilleted

**In plain words:** Makes a channel with two rounded inside corners.

### teeFilleted

**In plain words:** Makes a tee with two rounded corners below the flange.

### angleFilleted

**In plain words:** Makes an angle with one rounded inside corner.

### iShapeSymmetricTapered

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

### channelTapered

**In plain words:** Makes a channel with flanges that thicken toward the web.

### channel

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

### tee

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

### angle

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

### angleEqual

**In plain words:** Makes an L-shaped angle with two equal legs.

### zShape

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

### polygon

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

### polygonPlastic

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

### composite

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

### torsionCircle

**In plain words:** Tells you how well a solid round bar resists twisting.

### torsionHollowCircle

**In plain words:** Tells you how well a round pipe resists twisting.

### torsionEllipse

**In plain words:** Tells you how well a solid oval bar resists twisting.

### torsionEquilateralTriangle

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

### torsionRectangle

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

### torsionThinWallClosed

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

### torsionThinWallOpenApprox

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

### femTorsionConstant

**In plain words:** 

### femWarpingConstant

**In plain words:** 

### femShearCentre

**In plain words:** 

### femShearAreasPilkey

**In plain words:** 

### femShearAreasCowper

**In plain words:** 

### shift

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

### rotate

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

### principal

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

### errorKind

**In plain words:** Turns the code of an error into its kind.

### errorKindName

**In plain words:** Gives the name of the kind of an error code.

### statusName

**In plain words:** Gives the name of a status code.

### version

**In plain words:** Gives the version of the native library.

### part

**In plain words:** Makes one part of a composite section.

### partF32

**In plain words:** Makes one part of a composite section.

Not in this language: Rectangle::width, Rectangle::height, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, CircularSegment::radius, CircularSegment::half_angle, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, IShape::shear_centre_y, IShape::warping_constant, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Composite::add, Composite::section, polygon_batch, rectangle_batch, batch_kernel, Shape::section

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

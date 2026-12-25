# C# and .NET: RiceMath.Sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

Measure the geometry of a beam, bar, tube or other flat cross section.
Get its area, centroid, bending moments, elastic moduli and available plastic moduli.
Torsion functions and triangle-mesh functions also give torsion, warping and shear properties.
These are geometric results. They do not check a design or select a material.

## Install

Use .NET 10 or later. The assembly `RiceMath.Sections` has no third-party package.
It calls the native library `ricemath_sections_capi` through `LibraryImport`.

The package is not on NuGet yet. Build it from the source of this repository. In a checkout, run these steps:

1. Run `cargo build --release -p ricemath-sections-capi` to build the C library.
2. Run `dotnet build csharp/src/RiceMath.Sections.csproj` to build the assembly.
3. In your project, run `dotnet add reference <path of the checkout>/csharp/src/RiceMath.Sections.csproj`.
4. Set the environment variable `RICEMATH_SECTIONS_LIB` to the full path of the C library, for example `<path of the checkout>/target/release/libricemath_sections_capi.so`.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Sections --version 0.1.2
```

The package holds the C library in `runtimes/<platform>/native` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
The platform `win-arm64` is not built, so the package has no library for it.
On `win-arm64` build the C library yourself and set `RICEMATH_SECTIONS_LIB`.

The library is found in this order:

1. The file named by the environment variable `RICEMATH_SECTIONS_LIB`.
2. The native library of the package, in `runtimes/<platform>/native`.
3. The system search path.

If none works, the error message names `RICEMATH_SECTIONS_LIB` and the file name to look for:
`libricemath_sections_capi.so` on Linux, `libricemath_sections_capi.dylib` on macOS and
`ricemath_sections_capi.dll` on Windows.

## Example

```csharp
using System;
using System.Globalization;
using RiceMath.Sections;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
var beam = SectionLibrary.Rectangle(100.0, 200.0);
Console.WriteLine($"area: {beam.Area:F1}");
Console.WriteLine($"ixx: {beam.Ixx:F1}");
Console.WriteLine($"zxTop: {beam.ZxTop:F1}");
Console.WriteLine($"zpx: {beam.Zpx:F1}");
try
{
    SectionLibrary.Rectangle(-100.0, 200.0);
}
catch (SectionsException error)
{
    Console.WriteLine($"kind: {error.Kind}");
    Console.WriteLine($"field: {error.Field}");
    Console.WriteLine($"reason: {error.Reason}");
}
```

Output:

```text
area: 20000.0
ixx: 66666666.7
zxTop: 666666.7
zpx: 1000000.0
kind: InvalidInput
field: width
reason: must be finite and greater than 0
```

Use one length unit throughout. Lengths, coordinates and radii use L; areas use L²;
elastic and plastic moduli use L³; second moments and torsion constants use L⁴.
Warping constants use L⁶. Angles use radians. Poisson's ratio and shear coefficients have no units.

### F#

```fsharp
open RiceMath.Sections

let beam = SectionLibrary.Rectangle(100.0, 200.0)
printfn "area: %.1f" beam.Area
```

### Visual Basic

```vb
Imports RiceMath.Sections

Module Example
    Sub Main()
        Dim beam = SectionLibrary.Rectangle(100.0, 200.0)
        Console.WriteLine("area: " & beam.Area.ToString("F1", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Results and errors

Call static methods on `RiceMath.Sections.SectionLibrary`.
`double` inputs select the f64 method. `float` inputs select the f32 overload.
`Section`, `Plastic`, `Moments`, `PrincipalMoments`, `Point` and `ShearAreas` are
`readonly record struct` types; the f32 types have the suffix `F32` and hold `float` values.
`Zpx` or `Zpy` is `NaN` when the shape has no closed form for that plastic modulus.
All results are copied values that stay valid after the call.

`SectionsException` is the one exception for a rejected input. `Kind` is the enum
`SectionErrorKind`. `Field` names the input or result, and `Reason` explains the failure.
`Code` is the encoded C diagnostic; `ArgumentPosition` decodes its zero-based C argument
position, or is -1 if no argument applies. `Set` holds presence flags: 1 for `Expected`,
2 for `Found`, 4 for `Index`, 8 for `ExpectedValue` and 16 for `FoundValue`.
A calculation never returns a numeric status code, and the process keeps running after an error.

Methods may run at the same time from several threads. Do not change an input span during a call.

## Functions

Calculation methods below have both `double` and `float` overloads.
The four status and version methods at the end have one signature each.
A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`.
Coordinates are consecutive x, y pairs. Wall segments are consecutive length, thickness pairs.
Triangle indices are a `ReadOnlySpan<nuint>`, three node indices per triangle.

### Rectangle

`SectionLibrary.Rectangle(width, height)`

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**Inputs:** - `width`: the size along x; a length. It must be a finite number greater than 0.
- `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_rectangle`, `rm_sections_rectangle_f32`.

### Circle

`SectionLibrary.Circle(diameter)`

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**Inputs:** - `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_circle`, `rm_sections_circle_f32`.

### HollowCircle

`SectionLibrary.HollowCircle(diameter, thickness)`

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**Inputs:** - `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `diameter`.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_hollow_circle`, `rm_sections_hollow_circle_f32`.

### HollowRectangle

`SectionLibrary.HollowRectangle(width, height, thickness)`

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `width` and less than half of `height`.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_hollow_rectangle`, `rm_sections_hollow_rectangle_f32`.

### HollowRectangleRounded

`SectionLibrary.HollowRectangleRounded(width, height, thickness, outerRadius)`

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `outer_radius`: the radius of the outer corners; a length. It must be a finite number greater than 0.
- `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_hollow_rectangle_rounded`, `rm_sections_hollow_rectangle_rounded_f32`.

### Ellipse

`SectionLibrary.Ellipse(width, height)`

**In plain words:** Makes a solid oval. Use it for an oval bar.

**Inputs:** - `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_ellipse`, `rm_sections_ellipse_f32`.

### HollowEllipse

`SectionLibrary.HollowEllipse(width, height, innerWidth, innerHeight)`

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**Inputs:** - `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_hollow_ellipse`, `rm_sections_hollow_ellipse_f32`.

### Triangle

`SectionLibrary.Triangle(base, height, apexOffset)`

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**Inputs:** - `base`: the bottom edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.
- `apex_offset`: the sideways position of the top point; any finite number.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_triangle`, `rm_sections_triangle_f32`.

### Trapezoid

`SectionLibrary.Trapezoid(bottomWidth, topWidth, height)`

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**Inputs:** - `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0.
- `top_width`: the top edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_trapezoid`, `rm_sections_trapezoid_f32`.

### RegularPolygon

`SectionLibrary.RegularPolygon(sides, circumradius)`

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**Inputs:** - `sides`: the number of sides, a whole number of 3 or more.
- `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_regular_polygon`, `rm_sections_regular_polygon_f32`.

### CircularSector

`SectionLibrary.CircularSector(radius, halfAngle)`

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**Inputs:** - `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_circular_sector`, `rm_sections_circular_sector_f32`.

### CircularSegment

`SectionLibrary.CircularSegment(radius, halfAngle)`

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**Inputs:** - `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_circular_segment`, `rm_sections_circular_segment_f32`.

### Semicircle

`SectionLibrary.Semicircle(diameter)`

**In plain words:** Makes a half disc. Use it for half of a round bar.

**Inputs:** - `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_semicircle`, `rm_sections_semicircle_f32`.

### IShape

`SectionLibrary.IShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)`

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**Inputs:** - `depth`: the total height; a length. It must be a finite number greater than 0.
- `top_width`: the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness`: the web thickness; a length. It must be a finite number greater than 0.
- The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_i_shape`, `rm_sections_i_shape_f32`.

### IShapeSymmetric

`SectionLibrary.IShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)`

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_i_shape_symmetric`, `rm_sections_i_shape_symmetric_f32`.

### IShapeSymmetricFilleted

`SectionLibrary.IShapeSymmetricFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)`

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.
- `root_radius`: the radius of the four inside corners; a length. It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_i_shape_symmetric_filleted`, `rm_sections_i_shape_symmetric_filleted_f32`.

### ChannelFilleted

`SectionLibrary.ChannelFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)`

**In plain words:** Makes a channel with two rounded inside corners.

**Inputs:** `depth, flangeWidth, flangeThickness, webThickness, rootRadius`, in that order. Lengths use one caller unit. Radius or slope may be zero; slope is dimensionless. Tapered flange thickness is measured at the free edge. Double arguments select `Section`; float arguments select `SectionF32`.

**Result:** `Section` (or `SectionF32`): area L², centroid and distances L, moments L⁴, moduli L³ and angles in radians. Positive radius or slope has NaN plastic moduli. Zero gives the sharp section.

**Errors:** `SectionsException` for nonfinite or nonpositive dimensions, negative radius or slope, roots that reach adjacent edges, a tapered root flange thickness at least half the depth, or results outside the number range.

**C functions:** `rm_sections_channel_filleted`, `rm_sections_channel_filleted_f32`.


**Example:**

```java
var result = SectionLibrary.ChannelFilleted(10.0, 6.0, 1.0, 0.5, 0.25);
System.out.println("area: " + result.area());
```

```text
area: 16.026825229575316
```

### TeeFilleted

`SectionLibrary.TeeFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)`

**In plain words:** Makes a tee with two rounded corners below the flange.

**Inputs:** `depth, flangeWidth, flangeThickness, webThickness, rootRadius`, in that order. Lengths use one caller unit. Radius or slope may be zero; slope is dimensionless. Tapered flange thickness is measured at the free edge. Double arguments select `Section`; float arguments select `SectionF32`.

**Result:** `Section` (or `SectionF32`): area L², centroid and distances L, moments L⁴, moduli L³ and angles in radians. Positive radius or slope has NaN plastic moduli. Zero gives the sharp section.

**Errors:** `SectionsException` for nonfinite or nonpositive dimensions, negative radius or slope, roots that reach adjacent edges, a tapered root flange thickness at least half the depth, or results outside the number range.

**C functions:** `rm_sections_tee_filleted`, `rm_sections_tee_filleted_f32`.


**Example:**

```java
var result = SectionLibrary.TeeFilleted(10.0, 6.0, 1.0, 0.5, 0.25);
System.out.println("area: " + result.area());
```

```text
area: 10.52682522957532
```

### AngleFilleted

`SectionLibrary.AngleFilleted(legX, legY, thickness, rootRadius)`

**In plain words:** Makes an angle with one rounded inside corner.

**Inputs:** `legX, legY, thickness, rootRadius`, in that order. Lengths use one caller unit. Radius or slope may be zero; slope is dimensionless. Tapered flange thickness is measured at the free edge. Double arguments select `Section`; float arguments select `SectionF32`.

**Result:** `Section` (or `SectionF32`): area L², centroid and distances L, moments L⁴, moduli L³ and angles in radians. Positive radius or slope has NaN plastic moduli. Zero gives the sharp section.

**Errors:** `SectionsException` for nonfinite or nonpositive dimensions, negative radius or slope, roots that reach adjacent edges, a tapered root flange thickness at least half the depth, or results outside the number range.

**C functions:** `rm_sections_angle_filleted`, `rm_sections_angle_filleted_f32`.


**Example:**

```java
var result = SectionLibrary.AngleFilleted(6.0, 10.0, 1.0, 0.25);
System.out.println("area: " + result.area());
```

```text
area: 15.01341261478766
```

### IShapeSymmetricTapered

`SectionLibrary.IShapeSymmetricTapered(depth, flangeWidth, flangeThickness, webThickness, slope)`

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**Inputs:** `depth, flangeWidth, flangeThickness, webThickness, slope`, in that order. Lengths use one caller unit. Radius or slope may be zero; slope is dimensionless. Tapered flange thickness is measured at the free edge. Double arguments select `Section`; float arguments select `SectionF32`.

**Result:** `Section` (or `SectionF32`): area L², centroid and distances L, moments L⁴, moduli L³ and angles in radians. Positive radius or slope has NaN plastic moduli. Zero gives the sharp section.

**Errors:** `SectionsException` for nonfinite or nonpositive dimensions, negative radius or slope, roots that reach adjacent edges, a tapered root flange thickness at least half the depth, or results outside the number range.

**C functions:** `rm_sections_i_shape_symmetric_tapered`, `rm_sections_i_shape_symmetric_tapered_f32`.


**Example:**

```java
var result = SectionLibrary.IShapeSymmetricTapered(10.0, 6.0, 1.0, 0.5, 0.1);
System.out.println("area: " + result.area());
```

```text
area: 17.512500000000003
```

### ChannelTapered

`SectionLibrary.ChannelTapered(depth, flangeWidth, flangeThickness, webThickness, slope)`

**In plain words:** Makes a channel with flanges that thicken toward the web.

**Inputs:** `depth, flangeWidth, flangeThickness, webThickness, slope`, in that order. Lengths use one caller unit. Radius or slope may be zero; slope is dimensionless. Tapered flange thickness is measured at the free edge. Double arguments select `Section`; float arguments select `SectionF32`.

**Result:** `Section` (or `SectionF32`): area L², centroid and distances L, moments L⁴, moduli L³ and angles in radians. Positive radius or slope has NaN plastic moduli. Zero gives the sharp section.

**Errors:** `SectionsException` for nonfinite or nonpositive dimensions, negative radius or slope, roots that reach adjacent edges, a tapered root flange thickness at least half the depth, or results outside the number range.

**C functions:** `rm_sections_channel_tapered`, `rm_sections_channel_tapered_f32`.


**Example:**

```java
var result = SectionLibrary.ChannelTapered(10.0, 6.0, 1.0, 0.5, 0.1);
System.out.println("area: " + result.area());
```

```text
area: 19.025000000000002
```

### Channel

`SectionLibrary.Channel(depth, flangeWidth, flangeThickness, webThickness)`

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_channel`, `rm_sections_channel_f32`.

### Tee

`SectionLibrary.Tee(depth, flangeWidth, flangeThickness, webThickness)`

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_tee`, `rm_sections_tee_f32`.

### Angle

`SectionLibrary.Angle(legX, legY, thickness)`

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**Inputs:** - `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_angle`, `rm_sections_angle_f32`.

### AngleEqual

`SectionLibrary.AngleEqual(leg, thickness)`

**In plain words:** Makes an L-shaped angle with two equal legs.

**Inputs:** - `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_angle_equal`, `rm_sections_angle_equal_f32`.

### ZShape

`SectionLibrary.ZShape(depth, flangeWidth, flangeThickness, webThickness)`

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**Inputs:** - `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_z_shape`, `rm_sections_z_shape_f32`.

### Polygon

`SectionLibrary.Polygon(xy)`

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**Inputs:** - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

**C functions:** `rm_sections_polygon`, `rm_sections_polygon_f32`.

### PolygonPlastic

`SectionLibrary.PolygonPlastic(xy)`

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**Inputs:** - `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** `Plastic` (or `PlasticF32`): zpx and zpy in L³, xPna and yPna in L.

**C functions:** `rm_sections_polygon_plastic`, `rm_sections_polygon_plastic_f32`.

### Composite

`SectionLibrary.Composite(parts)`

**In plain words:** Gives the section numbers of all parts together.

**Inputs:** - None. You call it on a `Composite`.

**Result:** `Section` (or `SectionF32`): area L², centroid L, centroidal moments L⁴, angle radians, radii and extreme distances L, and moduli L³.

Supply a `ReadOnlySpan<Part>` or `ReadOnlySpan<PartF32>`. Each part stores a `ShapeKind` identifier, up to six parameters in the shape method's order, dx, dy, angle and weight. Negative weight represents a hole. Params are copied.

**C functions:** `rm_sections_composite`, `rm_sections_composite_f32`.

### TorsionCircle

`SectionLibrary.TorsionCircle(diameter)`

**In plain words:** Tells you how well a solid round bar resists twisting.

**Inputs:** - `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_circle`, `rm_sections_torsion_circle_f32`.

### TorsionHollowCircle

`SectionLibrary.TorsionHollowCircle(diameter, thickness)`

**In plain words:** Tells you how well a round pipe resists twisting.

**Inputs:** - `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_hollow_circle`, `rm_sections_torsion_hollow_circle_f32`.

### TorsionEllipse

`SectionLibrary.TorsionEllipse(width, height)`

**In plain words:** Tells you how well a solid oval bar resists twisting.

**Inputs:** - `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_ellipse`, `rm_sections_torsion_ellipse_f32`.

### TorsionEquilateralTriangle

`SectionLibrary.TorsionEquilateralTriangle(side)`

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**Inputs:** - `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_equilateral_triangle`, `rm_sections_torsion_equilateral_triangle_f32`.

### TorsionRectangle

`SectionLibrary.TorsionRectangle(width, height)`

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**Inputs:** - `width`: one side; a length. It must be a finite number greater than 0.
- `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_rectangle`, `rm_sections_torsion_rectangle_f32`.

### TorsionThinWallClosed

`SectionLibrary.TorsionThinWallClosed(enclosedArea, segments)`

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**Inputs:** - `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_thin_wall_closed`, `rm_sections_torsion_thin_wall_closed_f32`.

### TorsionThinWallOpenApprox

`SectionLibrary.TorsionThinWallOpenApprox(segments)`

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**Inputs:** - `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_torsion_thin_wall_open_approx`, `rm_sections_torsion_thin_wall_open_approx_f32`.

### FemTorsionConstant

`SectionLibrary.FemTorsionConstant(nodes, triangles)`

**In plain words:** Finds the torsion constant from a triangle mesh.

**Inputs:** `nodes` in L and `triangles` as node index triples.

**Result:** `double` or `float`, in L⁴.

**C functions:** `rm_sections_fem_torsion_constant`, `rm_sections_fem_torsion_constant_f32`.

### FemWarpingConstant

`SectionLibrary.FemWarpingConstant(nodes, triangles)`

**In plain words:** Finds the warping constant from a triangle mesh.

**Inputs:** `nodes` in L and `triangles` as node index triples.

**Result:** `double` or `float`, in L⁶.

**C functions:** `rm_sections_fem_warping_constant`, `rm_sections_fem_warping_constant_f32`.

### FemShearCentre

`SectionLibrary.FemShearCentre(nodes, triangles)`

**In plain words:** Finds the shear centre from a triangle mesh.

**Inputs:** `nodes` in L and `triangles` as node index triples.

**Result:** `Point` (or `PointF32`): x and y in L.

**C functions:** `rm_sections_fem_shear_centre`, `rm_sections_fem_shear_centre_f32`.

### FemShearAreasPilkey

`SectionLibrary.FemShearAreasPilkey(nodes, triangles, poissonRatio)`

**In plain words:** Finds shear areas and coefficients by the energy method.

**Inputs:** `nodes` in L and `triangles` as node index triples; `poissonRatio` must be finite and greater than -1 and at most 0.5.

**Result:** `ShearAreas` (or `ShearAreasF32`): asy and asz in L², ky and kz without units.

**C functions:** `rm_sections_fem_shear_areas_pilkey`, `rm_sections_fem_shear_areas_pilkey_f32`.

### FemShearAreasCowper

`SectionLibrary.FemShearAreasCowper(nodes, triangles, poissonRatio)`

**In plain words:** Finds shear areas and coefficients with the Poisson correction.

**Inputs:** `nodes` in L and `triangles` as node index triples; `poissonRatio` must be finite and greater than -1 and at most 0.5.

**Result:** `ShearAreas` (or `ShearAreasF32`): asy and asz in L², ky and kz without units.

**C functions:** `rm_sections_fem_shear_areas_cowper`, `rm_sections_fem_shear_areas_cowper_f32`.

### Shift

`SectionLibrary.Shift(ixx, iyy, ixy, area, dx, dy)`

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**Inputs:** - `m`: three numbers, or a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `area`: the area of the shape, in unit^2.
- `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** `Moments` (or `MomentsF32`): ixx, iyy and ixy in L⁴.

**C functions:** `rm_sections_shift`, `rm_sections_shift_f32`.

### Rotate

`SectionLibrary.Rotate(ixx, iyy, ixy, angle)`

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**Inputs:** - `m`: three numbers, or a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** `Moments` (or `MomentsF32`): ixx, iyy and ixy in L⁴.

**C functions:** `rm_sections_rotate`, `rm_sections_rotate_f32`.

### Principal

`SectionLibrary.Principal(ixx, iyy, ixy)`

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**Inputs:** - `m`: three numbers, or a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** `PrincipalMoments` (or `PrincipalMomentsF32`): i1 and i2 in L⁴ and theta in radians.

**C functions:** `rm_sections_principal`, `rm_sections_principal_f32`.

### ErrorKind

`SectionLibrary.ErrorKind(code)`

Decode an encoded C code to `SectionsException.Kind`. Input is an `int`; result has no units. Calls `rm_sections_error_kind`.

### ErrorKindName

`SectionLibrary.ErrorKindName(code)`

Copy the static C kind name to a C# string. Input is an encoded `int`; result has no units. Calls `rm_sections_error_kind_name`.

### StatusName

`SectionLibrary.StatusName(status)`

Copy the static status name to a C# string. Input is an encoded `int`; result has no units. Calls `rm_sections_status_name`.

### Version

`SectionLibrary.Version()`

Return the native version as a C# string. No input or units. Calls `rm_sections_version`.

### Composite::section

**In plain words:** Gives the section numbers of all parts together.

Use `SectionLibrary.Composite`. The signature and units are given above.

## Numbers with an uncertainty

Use this section only when you have measured numbers. Plain calls do not change: same
arguments, same result type, same result bits. For an uncertain call, give one
`Measured(value, stdDev)` for each input, in the order of the plain method. `Measured.Exact(x)`
is an exact input. The method has the same name. It returns an `UncertainOutput` (`Shift` and
`Rotate` return an `UncertainMoments`) with `Value`, `StdDev`, `Gradient` and `Warnings`.

```csharp
using System;
using System.Globalization;
using RiceMath.Sections;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
double plain = SectionLibrary.TorsionRectangle(6.0, 4.0);
var uncertain = SectionLibrary.TorsionRectangle(new Measured(6.0, 0.1), new Measured(4.0, 0.1));
var near = SectionLibrary.TorsionHollowCircle(new Measured(10.0, 0.1), new Measured(4.9, 0.1));
Console.WriteLine($"plain: {plain:R}");
Console.WriteLine(uncertain);
Console.WriteLine(near);
```

Output:

```text
plain: 75.1721122082089
j: 75.1721122082089 +/- 4.883833238042727
j: 981.7475471671778 +/- 39.26959401563365; WARNING near_limit: input thickness is within 2 standard deviations of its limit or of a formula seam
```

A warning is not a failure: you get the full result, and `Warnings` names the input that is
within 2 standard deviations of its limit. `ToString` shows it. When an output is unavailable
(`IsAvailable` is false), reading `Value` or `StdDev` throws a `SectionsException` of kind
`Unavailable` with the reason. A `stdDev` that is negative, infinite or NaN throws kind
`BadStdDev`. For linked inputs, use the `Propagate` method (for example
`TorsionRectanglePropagate(value, stdDev, corr)`) with spans and a correlation matrix
(row-major; an empty span means independent inputs). Uncertain overloads exist for the double
forms of the torsion methods of solid shapes, `Shift` and `Rotate`. The guide
[Use numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md)
has the rules.

## C interface limits

All functions in the C header have a C# method. This header has no C callback, so no
delegate is needed. No function is left out for a technical reason.
The following Rust-only operations have no C export, so they have no C# method.

Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, IShape::shear_centre_y, IShape::warping_constant, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel

## Release notes

Version 0.1.2: C# methods for every C export, both precisions, copied errors,
composite sections and triangle-mesh calculations.

Source: https://github.com/ricemath/ricemath-sections/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

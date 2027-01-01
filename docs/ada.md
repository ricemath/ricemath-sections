# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sections/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sections/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sections/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sections/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

This Ada 2022 library measures a flat cross section. It finds its area, balance point, bending moments, plastic moduli and resistance to twisting. It gives geometry only. It has no shape database, material data or design code checks. You are responsible for the use of a result.
## Install

`alr with ricemath_sections`. If the registry does not have this version, build it from the source: to use it from an Alire project, make a copy of this repository and run `alr with ricemath_sections --use=<path of the copy>/ada` in your project. The crate name is the name in `ada/alire.toml`.

From a clone, build with GNAT and GPRbuild. No Rust or C library is needed.
Run `gprbuild -j2 -P ada/ricemath_sections.gpr` to build the library.
Run `gprbuild -j2 -P ada/examples/examples.gpr`, then `ada/obj/bin/sections_example` to run the example.

For your program, add `with "ricemath_sections.gpr";` to its GPR file. Set `GPR_PROJECT_PATH` to the clone's `ada/` directory. Enable Ada 2022 with `-gnat2022`.
## Types and errors

The packages are generic over `type Real is digits <>`. Use `Float` or `Long_Float`. The example below shows the package instances P, G, T and X used in the calls. Instances have distinct types: use P.Geometry for points shared with P. `Types_Float` and `Types_Long_Float` are ready instances of `Types`.

Use one length unit L. Areas use L², moduli L³, moments and torsion constants L⁴. Angles use radians. Polygon coordinates retain your frame. Read a result's `Value` only when `Ok` is True. Otherwise read `Fault`. Its `Kind` is `Invalid_Input` (Name, Reason), `Too_Few_Vertices` (Count), `Zero_Area`, or `Out_Of_Range` (Field). `Errors.Message` gives its text. Geometry errors are values, not exceptions.

`Section` holds Area, Cx, Cy, Ixx, Iyy, Ixy, Polar, I1, I2, Theta, Rx, Ry, R1, R2, C_Left, C_Right, C_Bottom, C_Top, Zx_Bottom, Zx_Top, Zy_Left and Zy_Right. Zpx and Zpy have a `Present` flag; read their `Value` only when present. Positive computed properties must be normal and finite. Extremely large or small geometry can return `Out_Of_Range`.
## Geometry functions
### Composite
**Call:** `A.Composite (Items)`, with `package A is new Ricemath_Sections.Assembly (Long_Float);`. **Inputs:** `Items: A.Parts`, an array of `(Value, Dx, Dy, Angle, Weight)` records; obtain sections through `A.Shapes`. Each part turns about its frame origin, then moves by `(Dx, Dy)`. A negative weight removes material; a positive weight can represent a modular ratio. **Units:** offsets L, angle radians, weight dimensionless, area L², moments L⁴, moduli L³. **Result:** Section_Result; plastic moduli are absent. Bounds cover the turned boxes of positive parts. **Errors:** Zero_Area for empty or nonpositive weighted area; Invalid_Input for nonfinite offsets, angle or weight, or zero weight; Out_Of_Range for result fields. **Example:** `A.Composite ([(Value => A.Shapes.Rectangle (2.0, 1.0).Value, others => <>)])` has area 2.0.

### Polygon
**Call:** `G.Polygon (Vertices)`. **Inputs:** Vertices: G.Points; at least three finite (X, Y) points in boundary order. Either winding works. The closing edge is implicit; crossed edges are not checked. **Units:** coordinates and radii L; area L²; moments L⁴; moduli L³; Theta radians. **Result:** Section_Result: area, centroid, moments, radii and elastic moduli. Plastic fields are absent. **Errors:** Too_Few_Vertices, Invalid_Input, Zero_Area, Out_Of_Range. **Example:** `G.Polygon (Vertices)`. **In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.
### Polygon_Plastic
**Call:** `P.Polygon_Plastic (Vertices)`. **Inputs:** Vertices: P.Points; the same limits as Polygon. **Units:** moduli L³; neutral axes L. **Result:** Plastic_Result: Zpx, Zpy, X_Pna and Y_Pna. **Errors:** Too_Few_Vertices, Invalid_Input, Zero_Area, Out_Of_Range. **Example:** `P.Polygon_Plastic (Vertices)`. **In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.
### Shift
**Call:** `X.Shift ((72.0, 32.0, 0.0), 24.0, 1.0, 0.0)`. **Inputs:** M: X.Values.Moments; Area, Dx, Dy: Real. Use finite values. **Units:** M L⁴; Area L²; offsets L; result L⁴. **Result:** X.Values.Moments about parallel axes. **Errors:** no checks or error result; nonfinite values flow through. **Example:** `X.Shift ((72.0, 32.0, 0.0), 24.0, 1.0, 0.0)`. **In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.
### Rotate
**Call:** `X.Rotate ((72.0, 32.0, 0.0), 0.0)`. **Inputs:** M: X.Values.Moments; Angle: Real, counterclockwise. Use finite values. **Units:** moments L⁴; angle radians. **Result:** X.Values.Moments about turned axes. Use a negative angle to turn the area in fixed axes. **Errors:** no checks or error result; nonfinite values flow through. **Example:** `X.Rotate ((72.0, 32.0, 0.0), 0.0)`. **In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.
### Principal
**Call:** `X.Principal ((72.0, 32.0, 0.0))`. **Inputs:** M: X.Values.Moments; use finite values. **Units:** moments L⁴; Theta radians. **Result:** X.Values.Principal: I1 >= I2 and Theta in (-pi/2, pi/2]. **Errors:** no checks or error result; nonfinite values flow through. **Example:** `X.Principal ((72.0, 32.0, 0.0))`. **In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.
### Torsion_Circle
**Call:** `T.Torsion_Circle (4.0)`. **Inputs:** Diameter: Real. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Circle (4.0)`. **In plain words:** Tells you how well a solid round bar resists twisting.
### Torsion_Hollow_Circle
**Call:** `T.Torsion_Hollow_Circle (4.0, 0.2)`. **Inputs:** Diameter, Thickness: Real; 2 * Thickness < Diameter. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Hollow_Circle (4.0, 0.2)`. **In plain words:** Tells you how well a round pipe resists twisting.
### Torsion_Ellipse
**Call:** `T.Torsion_Ellipse (4.0, 6.0)`. **Inputs:** Width, Height: Real; full axes. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Ellipse (4.0, 6.0)`. **In plain words:** Tells you how well a solid oval bar resists twisting.
### Torsion_Equilateral_Triangle
**Call:** `T.Torsion_Equilateral_Triangle (4.0)`. **Inputs:** Side: Real. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Equilateral_Triangle (4.0)`. **In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.
### Torsion_Rectangle
**Call:** `T.Torsion_Rectangle (4.0, 6.0)`. **Inputs:** Width, Height: Real. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Rectangle (4.0, 6.0)`. **In plain words:** Tells you how well a solid rectangular bar resists twisting.
### Torsion_Thin_Wall_Closed
**Call:** `T.Torsion_Thin_Wall_Closed (24.0, [(20.0, 0.1)])`. **Inputs:** Enclosed_Area: Real in L², inside the wall midline; S: T.Segments of (Length, Thickness). S must not be empty. The wall must form a thin closed cell; this is not checked. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Thin_Wall_Closed (24.0, [(20.0, 0.1)])`. **In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.
### Torsion_Thin_Wall_Open_Approx
**Call:** `T.Torsion_Thin_Wall_Open_Approx ([(4.0, 0.1)])`. **Inputs:** S: T.Segments of (Length, Thickness), not empty. Strips must be thin; this is not checked. Each numeric input must be finite and positive. **Units:** lengths L; result L⁴. **Result:** Torsion_Result with the torsion constant J. **Errors:** Invalid_Input for a bad input; Out_Of_Range for nonfinite or subnormal J. **Example:** `T.Torsion_Thin_Wall_Open_Approx ([(4.0, 0.1)])`. **In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.
### Fem_Work_Len
**Call:** `F.Fem_Work_Len (Node_Count)`. **Inputs:** Count: Natural, the number of nodes. **Units:** a count of Real values. **Result:** Natural: the length of Work for Torsion_Constant_Fem, Shear_Centre_Trefftz and Warping_Constant_Fem. It saturates and does not wrap. **Errors:** none. **Example:** `F.Fem_Work_Len (3)`. **In plain words:** Tells you how big a work array to allocate for the torsion and warping functions.
### Shear_Work_Len
**Call:** `F.Shear_Work_Len (Node_Count)`. **Inputs:** Count: Natural, the number of nodes. **Units:** a count of Real values. **Result:** Natural: the length of Work for Shear_Areas_Pilkey and Shear_Areas_Cowper. It saturates and does not wrap. **Errors:** none. **Example:** `F.Shear_Work_Len (3)`. **In plain words:** Tells you how big a work array to allocate for the shear-area functions.
### Torsion_Constant_Fem
**Call:** `F.Torsion_Constant_Fem (Node_List, Triangle_List, Work)`. **Inputs:** Node_List: F.Nodes; Triangle_List: F.Triangles; Work: Reals of at least Fem_Work_Len values, overwritten. **Units:** coordinates L; result L⁴. **Result:** Real_Result with the Saint-Venant torsion constant J of the triangle mesh. **Errors:** Too_Few_Vertices, Invalid_Input, Zero_Area, Out_Of_Range. **Example:** `F.Torsion_Constant_Fem (Node_List, Triangle_List, Work)`. **In plain words:** Gives how well a bar of any meshed shape resists twisting.
### Shear_Centre_Trefftz
**Call:** `F.Shear_Centre_Trefftz (Node_List, Triangle_List, Work)`. **Inputs:** as Torsion_Constant_Fem. **Units:** coordinates L. **Result:** Centre_Result with the Trefftz shear centre in the frame of Node_List. **Errors:** as Torsion_Constant_Fem. **Example:** `F.Shear_Centre_Trefftz (Node_List, Triangle_List, Work)`. **In plain words:** Gives the point where a shear load causes no twist.
### Warping_Constant_Fem
**Call:** `F.Warping_Constant_Fem (Node_List, Triangle_List, Work)`. **Inputs:** as Torsion_Constant_Fem. **Units:** coordinates L; result L⁶. **Result:** Real_Result with the warping constant about the Trefftz centre. **Errors:** as Torsion_Constant_Fem. **Example:** `F.Warping_Constant_Fem (Node_List, Triangle_List, Work)`. **In plain words:** Gives how much the section resists warping out of its plane when it twists.
### Shear_Areas_Pilkey
**Call:** `F.Shear_Areas_Pilkey (Node_List, Triangle_List, 0.3, Work)`. **Inputs:** Node_List, Triangle_List as above; Poisson_Ratio: Real in (-1, 0.5]; Work: Reals of at least Shear_Work_Len values. **Units:** areas L². **Result:** Shear_Result with Asy, Asz, Ky and Kz by strain energy. Asy follows the first coordinate. **Errors:** Too_Few_Vertices, Invalid_Input, Zero_Area, Out_Of_Range. **Example:** `F.Shear_Areas_Pilkey (Node_List, Triangle_List, 0.3, Work)`. **In plain words:** Gives the part of the area that carries shear in each direction.
### Shear_Areas_Cowper
**Call:** `F.Shear_Areas_Cowper (Node_List, Triangle_List, 0.3, Work)`. **Inputs:** as Shear_Areas_Pilkey. **Units:** areas L². **Result:** Shear_Result by Cowper's mean shear angle. **Errors:** as Shear_Areas_Pilkey. **Example:** `F.Shear_Areas_Cowper (Node_List, Triangle_List, 0.3, Work)`. **In plain words:** Gives the shear areas with Cowper's simpler formula.
### Channel_Filleted
**Call:** `F.Channel_Filleted (10.0, 6.0, 1.0, 0.5, 0.4)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. **Units:** lengths L, area L², moduli L³, moments L⁴; slope has no unit. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent, including at zero: Ada has no sharp-shape constructor or exact rectangle plastic helper to delegate to. **Errors:** Invalid_Input for dimensions, radius or slope; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 16.068673` (six decimal places).


**In plain words:** Makes a channel with two rounded inside corners.

### Tee_Filleted
**Call:** `F.Tee_Filleted (10.0, 6.0, 1.0, 0.5, 0.4)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. **Units:** lengths L, area L², moduli L³, moments L⁴; slope has no unit. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent, including at zero: Ada has no sharp-shape constructor or exact rectangle plastic helper to delegate to. **Errors:** Invalid_Input for dimensions, radius or slope; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 10.568673` (six decimal places).


**In plain words:** Makes a tee with two rounded corners below the flange.

### Angle_Filleted
**Call:** `F.Angle_Filleted (6.0, 10.0, 1.0, 0.4)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor. **Units:** lengths L, area L², moduli L³, moments L⁴; slope has no unit. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent, including at zero: Ada has no sharp-shape constructor or exact rectangle plastic helper to delegate to. **Errors:** Invalid_Input for dimensions, radius or slope; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 15.034336` (six decimal places).


**In plain words:** Makes an angle with one rounded inside corner.

### Angle_Equal
**Call:** `F.Angle_Equal (6.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `leg`, `thickness`, both finite and positive; the legs are equal. **Units:** lengths L, area L², moduli L³, moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input for leg or thickness, including thickness not below the leg; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 5.75`. **In plain words:** Makes an L-shaped angle with two equal legs.

### Hollow_Rectangle_Rounded
**Call:** `F.Hollow_Rectangle_Rounded (8.0, 6.0, 0.5, 1.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `width`, `height`, `thickness`, `outer_radius`, in that order. All lengths use one unit and must be finite and positive. The thickness must be less than half of the width and of the height. The outer radius must be greater than the thickness and less than half of the width and of the height. The inner corner radius is outer_radius - thickness. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent: Ada has no exact plastic helper for this section. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 12.356194` (six decimal places).
### IShape_Symmetric_Filleted
**Call:** `F.IShape_Symmetric_Filleted (10.0, 6.0, 1.0, 0.5, 0.4)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive. The flange thickness must be less than half of the depth. The web thickness must be less than the flange width. The root radius must satisfy 2*r < depth - 2*flange thickness and 2*r < flange width - web thickness; zero is not allowed. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 16.137345` (six decimal places).
### IShape_Symmetric_Tapered
**Call:** `F.IShape_Symmetric_Tapered (10.0, 6.0, 1.0, 0.5, 0.1)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor. **Units:** lengths L, area L², moduli L³, moments L⁴; slope has no unit. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent, including at zero: Ada has no sharp-shape constructor or exact rectangle plastic helper to delegate to. **Errors:** Invalid_Input for dimensions, radius or slope; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 17.512500` (six decimal places).


**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

### Channel_Tapered
**Call:** `F.Channel_Tapered (10.0, 6.0, 1.0, 0.5, 0.1)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor. **Units:** lengths L, area L², moduli L³, moments L⁴; slope has no unit. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent, including at zero: Ada has no sharp-shape constructor or exact rectangle plastic helper to delegate to. **Errors:** Invalid_Input for dimensions, radius or slope; Out_Of_Range for a result. **Example:** The call above gives `Value.Area = 19.025000` (six decimal places).


**In plain words:** Makes a channel with flanges that thicken toward the web.

### Rectangle
**Call:** `F.Rectangle (4.0, 3.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `width`, `height`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 12.000000` (six decimal places). **In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

### Circle
**Call:** `F.Circle (2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `diameter`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 3.141593` (six decimal places). **In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

### Hollow_Circle
**Call:** `F.Hollow_Circle (4.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `diameter`, `thickness`; the thickness is less than half of the diameter, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 5.497787` (six decimal places). **In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

### Hollow_Rectangle
**Call:** `F.Hollow_Rectangle (8.0, 6.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `width`, `height`, `thickness`; the thickness is less than half of the width and of the height, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 13.000000` (six decimal places). **In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

### Ellipse
**Call:** `F.Ellipse (4.0, 2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `width`, `height`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 6.283185` (six decimal places). **In plain words:** Makes a solid oval. Use it for an oval bar.

### Hollow_Ellipse
**Call:** `F.Hollow_Ellipse (4.0, 2.0, 2.0, 1.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `width`, `height`, `inner_width`, `inner_height`; the inner ellipse is smaller than the outer one, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 4.712389` (six decimal places). **In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

### Triangle
**Call:** `F.Triangle (4.0, 3.0, 1.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `base`, `height`, `apex_offset`; the offset is the x of the apex and may be negative, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 6.000000` (six decimal places). **In plain words:** Makes a triangle. Use it for a gusset or a wedge.

### Trapezoid
**Call:** `F.Trapezoid (6.0, 4.0, 2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `bottom_width`, `top_width`, `height`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 10.000000` (six decimal places). **In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

### Regular_Polygon
**Call:** `F.Regular_Polygon (6, 1.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `sides` (at least 3), `circumradius`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 2.598076` (six decimal places). **In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

### IShape
**Call:** `F.IShape (10.0, 6.0, 1.0, 4.0, 1.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `top_width`, `top_thickness`, `bottom_width`, `bottom_thickness`, `web_thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 14.000000` (six decimal places). **In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

### IShape_Symmetric
**Call:** `F.IShape_Symmetric (10.0, 6.0, 1.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 16.000000` (six decimal places). **In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

### Channel
**Call:** `F.Channel (10.0, 6.0, 1.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 16.000000` (six decimal places). **In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

### Tee
**Call:** `F.Tee (10.0, 6.0, 1.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 10.500000` (six decimal places). **In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

### Angle
**Call:** `F.Angle (6.0, 4.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `leg_x`, `leg_y`, `thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 4.750000` (six decimal places). **In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

### Z_Shape
**Call:** `F.Z_Shape (10.0, 6.0, 1.0, 0.5)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 16.000000` (six decimal places). **In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

### Circular_Sector
**Call:** `F.Circular_Sector (2.0, Ada.Numerics.Pi / 2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `radius`, `half_angle` in radians, greater than 0 and at most Pi, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 6.283185` (six decimal places). **In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

### Circular_Segment
**Call:** `F.Circular_Segment (1.0, Ada.Numerics.Pi / 2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `radius`, `half_angle` in radians, greater than 0 and at most Pi, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 1.570796` (six decimal places). **In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

### Semicircle
**Call:** `F.Semicircle (2.0)`, with `package F is new Ricemath_Sections.Formed (Long_Float);`. **Inputs:** `diameter` of the flat side, in that order. Each length is finite and positive, except where the text says other. All lengths use one unit. **Units:** lengths L, area L², moments L⁴. **Result:** Section_Result; read Value only if Ok. Plastic moduli are absent. **Errors:** Invalid_Input names the first bad input; Out_Of_Range reports a result outside Real. **Example:** The call above gives `Value.Area = 1.570796` (six decimal places). **In plain words:** Makes a half disc. Use it for half of a round bar.

## Shared helpers

These calls use `package E renames Ricemath_Sections.Errors;` and `package H is new Ricemath_Sections.Libm (Long_Float);`. Helper exceptions follow Ada rules; they are not geometry error results.
### To_Text
**Call:** `E.To_Text ("width")`. **Inputs and result:** S: String, at most 80 characters; returns E.Text. **Units:** none. **Errors:** a longer string violates the precondition. **Example:** `E.To_Text ("width")`. Stores a short text.
### Image
**Call:** `E.Image (E.To_Text ("width"))`. **Inputs and result:** T: E.Text; returns String. **Units:** none. **Errors:** none. **Example:** `E.Image (E.To_Text ("width"))`. Reads a short text.
### Message
**Call:** `E.Message ((Kind => E.Zero_Area))`. **Inputs and result:** E: E.Error; returns String. **Units:** none. **Errors:** none. **Example:** `E.Message ((Kind => E.Zero_Area))`. Explains a geometry error.
### From_F64
**Call:** `H.From_F64 (2.0)`. **Inputs and result:** X: Long_Float; returns Real. **Units:** preserved. **Errors:** Constraint_Error if conversion is out of range. **Example:** `H.From_F64 (2.0)`. Converts a long float.
### From_U32
**Call:** `H.From_U32 (2)`. **Inputs and result:** X: Interfaces.Unsigned_32; returns Real. **Units:** preserved. **Errors:** Constraint_Error if conversion is out of range. **Example:** `H.From_U32 (2)`. Converts an unsigned integer.
### To_F64
**Call:** `H.To_F64 (2.0)`. **Inputs and result:** X: Real; returns Long_Float. **Units:** preserved. **Errors:** Constraint_Error if conversion is out of range. **Example:** `H.To_F64 (2.0)`. Converts to a long float.
### Absolute
**Call:** `H.Absolute (-2.0)`. **Inputs and result:** X: Real; returns Real. **Units:** preserved. **Errors:** Ada arithmetic limits apply. **Example:** `H.Absolute (-2.0)`. Returns the magnitude.
### Is_Nan
**Call:** `H.Is_Nan (2.0)`. **Inputs and result:** X: Real; returns Boolean. **Units:** none. **Errors:** none. **Example:** `H.Is_Nan (2.0)`. Tests for a NaN value.
### Is_Finite
**Call:** `H.Is_Finite (2.0)`. **Inputs and result:** X: Real; returns Boolean. **Units:** none. **Errors:** none. **Example:** `H.Is_Finite (2.0)`. Tests for a finite value.
### Sqrt
**Call:** `H.Sqrt (4.0)`. **Inputs and result:** X: Real >= 0; returns Real. **Units:** square root of input unit. **Errors:** Argument_Error for a negative argument. **Example:** `H.Sqrt (4.0)`. Returns the square root.
### Sin
**Call:** `H.Sin (0.0)`. **Inputs and result:** X: Real; returns Real. **Units:** input radians; output none. **Errors:** Ada elementary function limits apply. **Example:** `H.Sin (0.0)`. Returns the sine.
### Cos
**Call:** `H.Cos (0.0)`. **Inputs and result:** X: Real; returns Real. **Units:** input radians; output none. **Errors:** Ada elementary function limits apply. **Example:** `H.Cos (0.0)`. Returns the cosine.
### Exp
**Call:** `H.Exp (1.0)`. **Inputs and result:** X: Real; returns Real. **Units:** none. **Errors:** Constraint_Error on overflow. **Example:** `H.Exp (1.0)`. Returns the exponential.
### Tanh
**Call:** `H.Tanh (0.0)`. **Inputs and result:** X: Real; returns Real. **Units:** none. **Errors:** Ada elementary function limits apply. **Example:** `H.Tanh (0.0)`. Returns the hyperbolic tangent.
### Atan2
**Call:** `H.Atan2 (1.0, 1.0)`. **Inputs and result:** Y, X: Real; returns Real; accepts signed zero. **Units:** inputs in the same unit; output radians. **Errors:** nonfinite inputs propagate or give a limiting angle. **Example:** `H.Atan2 (1.0, 1.0)`. Returns the angle of a vector.
### Hypot
**Call:** `H.Hypot (3.0, 4.0)`. **Inputs and result:** X, Y: Real; returns Real. **Units:** same for inputs and output. **Errors:** Ada arithmetic limits apply; nonfinite inputs propagate. **Example:** `H.Hypot (3.0, 4.0)`. Returns the length of a vector.
### Mul_Add
**Call:** `H.Mul_Add (2.0, 3.0, 1.0)`. **Inputs and result:** X, Y, Z: Real; returns Real; use Float or Long_Float precision. **Units:** X * Y and Z must have the same unit. **Errors:** Ada arithmetic limits apply. **Example:** `H.Mul_Add (2.0, 3.0, 1.0)`. Returns X * Y + Z with one rounding.
### Value_Of
**Call:** `U.Value_Of (Meas.Item.Ixx)`. **Inputs and result:** one output of an uncertain result; returns Real, the value of that output. **Units:** same as the output. **Errors:** raises `Unavailable_Output` when the output is unavailable. **Example:** `U.Value_Of (Meas.Item.Ixx)`. Returns the value of one output of an uncertain call, with the same bits as the plain call.
## Checked example

The complete program in `ada/examples/sections_example.adb` follows. AUnit checks its source and every output line against this page.

```ada
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Sections.Errors;
with Ricemath_Sections.Plastic;
with Ricemath_Sections.Torsion;
with Ricemath_Sections.Transform;
procedure Sections_Example with
  SPARK_Mode => Off  --  The example computes floating point geometry.
is
   package P is new Ricemath_Sections.Plastic (Long_Float);
   package G renames P.Geometry;
   package T is new Ricemath_Sections.Torsion (Long_Float);
   package X is new Ricemath_Sections.Transform (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Vertices : constant P.Points := [(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)];
   S : constant G.Section_Result := G.Polygon (Vertices);
   Z : constant P.Plastic_Result := P.Polygon_Plastic (Vertices);
   J : constant T.Torsion_Result := T.Torsion_Rectangle (4.0, 6.0);
   M : constant X.Values.Moments := X.Shift ((72.0, 32.0, 0.0), 24.0, 1.0, 0.0);
   R : constant X.Values.Principal := X.Principal (X.Rotate (M, 0.0));
   Bad : constant T.Torsion_Result := T.Torsion_Circle (-1.0);
   procedure Show (Label_Text : String; Value : Long_Float) is
   begin
      Put (Label_Text & "="); Numbers.Put (Value, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;
begin
   if S.Ok and then Z.Ok and then J.Ok then
      Show ("area", S.Value.Area);
      Show ("zpx", Z.Value.Zpx);
      Show ("j", J.Value);
      Show ("i1", R.I1);
   end if;
   if not Bad.Ok then Put_Line (Ricemath_Sections.Errors.Message (Bad.Fault)); end if;
end Sections_Example;
```

Output:

```text
area=24.000
zpx=36.000
j=75.172
i1=72.000
invalid input diameter: must be finite and greater than 0
```
## API limits

The Ada API above has no composite accumulator, batch API or warping functions. Describe a shape by its polygon boundary when possible.

Not in this language: Shape::section, Angle::leg_x, Angle::leg_y, Angle::thickness, Angle::shear_centre, ZShape::depth, ZShape::flange_width, ZShape::flange_thickness, ZShape::web_thickness, ZShape::shear_centre, ZShape::warping_constant, Circle::diameter, HollowCircle::diameter, HollowCircle::thickness, Rectangle::width, Rectangle::height, Channel::shear_centre_x, Channel::warping_constant, Tee::shear_centre_y, CircularSector::annular, CircularSector::inner_radius, CircularSector::radius, CircularSector::half_angle, Semicircle::diameter, Composite::new, Composite::add, Composite::section, HollowRectangle::rounded, IShape::shear_centre_y, IShape::warping_constant, IShape::symmetric_filleted, IShape::root_radius, IShape::depth, IShape::top_width, IShape::top_thickness, IShape::bottom_width, IShape::bottom_thickness, IShape::web_thickness, CircularSegment::radius, CircularSegment::half_angle, polygon_batch, rectangle_batch, batch_kernel
## Release notes

**0.1.1:** Native Ada 2022 polygon properties, polygon plastic moduli, seven torsion functions and moment transforms. Errors are returned as values. The math uses Ada elementary functions; result bits can differ from Rust.

## Uncertainty (optional)

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

This section is for a caller who has a measured number with a standard deviation. Plain calls do not change.

Plain call and uncertain call side by side:

```ada
package U is new Ricemath_Sections.Uncertain (Long_Float);
Plain : constant T.Torsion_Result := T.Torsion_Rectangle (6.0, 4.0);
Meas  : constant U.Result := U.Torsion_Rectangle ((6.0, 0.1), (4.0, 0.1));
```

Each input is one `Measured` (Value, Std_Dev), in the order of the plain function. The result has the value (the same bits as the plain call), `Std_Dev` and the gradient. Pass a correlation matrix as the last argument when inputs are linked.

How to read the note: `Meas.Item.Note.Kind` is `None` or `Near_Limit`. `Near_Limit` is not an error: the result is complete, and `Note.Input` is the position of the input that is within 2 standard deviations of its limit. `Image (Note)` shows it. `Value_Of` raises `Unavailable_Output` for an output that is unavailable. A std_dev that is negative, infinite or NaN gives an error that names std_dev.

Plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

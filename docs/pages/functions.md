# ricemath-sections

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

## In plain words

`ricemath-sections` measures the flat face of a beam, pipe or bar cut straight across: its [<abbr title="The flat face exposed by a cut straight across an object.">cross section</abbr>](https://en.wikipedia.org/wiki/Cross_section_(geometry)).
It gives the size of that face and the numbers engineers use to work out how a part bends or twists.

**What you can do with it**

- Measure a plank with [`Rectangle::new`](#rectanglenew), then [`Shape::section`](#shapesection).
  Read its [area](https://en.wikipedia.org/wiki/Area) and its balance point, the [<abbr title="The balance point of the area of a cross section.">centroid</abbr>](https://en.wikipedia.org/wiki/Centroid).
- Compare pipes with [`HollowCircle::new`](#hollowcirclenew) and [`Shape::section`](#shapesection).
  For example, give a pipe an outside width of 100 mm and a wall of 5 mm.
  Read how the area spreads about each axis: the [<abbr title="The integral of squared distance from an axis over the area.">second moment of area</abbr>](https://en.wikipedia.org/wiki/Second_moment_of_area).
- Measure a custom outline with [`polygon`](#polygon).
  Use [`polygon_plastic`](#polygon_plastic) for its [<abbr title="A geometric measure used for bending when the whole section has yielded.">plastic section modulus</abbr>](https://en.wikipedia.org/wiki/Section_modulus#Plastic_section_modulus).
- Build a shape from parts with [`Composite::new`](#compositenew), [`Composite::add`](#compositeadd) and [`Composite::section`](#compositesection).
  A [<abbr title="A cross section assembled from several parts.">composite section</abbr>](https://en.wikipedia.org/wiki/Composite_construction) can include a steel beam and a concrete slab.
  Give a hole a weight of -1.
- Compare bending directions with [`rotate`](#rotate) and [`principal`](#principal).
  Find the strongest and weakest directions, the [<abbr title="Perpendicular axes giving the largest and smallest second moments of area.">principal axes</abbr>](https://en.wikipedia.org/wiki/Second_moment_of_area).
- Measure resistance to twisting with [`torsion_hollow_circle`](#torsion_hollow_circle) or [`torsion_rectangle`](#torsion_rectangle).
  Each returns a [<abbr title="A geometric quantity used to calculate resistance to twisting.">torsion constant</abbr>](https://en.wikipedia.org/wiki/Torsion_constant).
- Process many outlines with [`polygon_batch`](#polygon_batch), or many planks with [`rectangle_batch`](#rectangle_batch).
  Each output slot holds one shape's result or error.

**Who uses it**

- Structural engineers compare beam shapes for floors and frames.
- Mechanical engineers compare bars and pipes for machine parts that bend or twist.
- Fabricators check the area and balance point of a built-up part before choosing its dimensions.
- Engineering students check hand calculations against a computed result.

**Main topics**

- [Cross-section geometry](https://en.wikipedia.org/wiki/Cross_section_(geometry)) describes the area and balance point of a cut face.
- [Bending](https://en.wikipedia.org/wiki/Bending) uses second moments of area and the [<abbr title="The second moment of area divided by the distance to an outer edge.">elastic section modulus</abbr>](https://en.wikipedia.org/wiki/Section_modulus#Elastic_section_modulus) to relate shape to bending behaviour.
- [Plastic bending](https://en.wikipedia.org/wiki/Plastic_bending) uses plastic section moduli when the whole section has yielded.
- [Axes and moments](https://en.wikipedia.org/wiki/Second_moment_of_area) describe how area spreads in different directions.
- [Composite construction](https://en.wikipedia.org/wiki/Composite_construction) combines parts into one section calculation.
- [Twisting](https://en.wikipedia.org/wiki/Torsion_(mechanics)) uses a torsion constant to describe the shape's contribution to twist resistance.
- [Thin-wall torsion](https://en.wikipedia.org/wiki/Torsion_constant#Thin_walled_open_tube_of_uniform_thickness) concerns twisting in shapes with walls much thinner than their other sizes.
  The <abbr title="A shape whose wall is much thinner than its other sizes.">thin-wall</abbr> formulas are approximations for such shapes.
- [Finite-element analysis](https://en.wikipedia.org/wiki/Finite_element_method) divides a shape into small elements for a numerical calculation.

**A short worked example**

Use millimetres for every input to [`Rectangle::new`](#rectanglenew).
Choose a width of 4 mm and a height of 2 mm.
Call [`Shape::section`](#shapesection) on that rectangle.
The returned `Section` has `area = 4 * 2 = 8 mm²`.
Its centroid is `(cx, cy) = (2, 1) mm`, measured from the lower-left corner.
Its `ixx = 4 * 2³ / 12 = 8/3 mm⁴` about the horizontal axis through that point.
Its `iyy = 2 * 4³ / 12 = 32/3 mm⁴` about the vertical axis through that point.
These are geometric results you can use in a separate bending calculation.

The library only does geometry.
It has no table of standard beams, no design rules and no built-in [<abbr title="The common length measure used for every input and the resulting powers of that measure.">unit</abbr>](https://en.wikipedia.org/wiki/Unit_of_measurement).
You must check your own design.
Wikipedia links on this page are reading aids.
They are not sources for the library's formulas or validation.

## Words to know

- **[Cross section](https://en.wikipedia.org/wiki/Cross_section_(geometry)):** the flat face that you see when you cut an object straight across.
- **[Centroid](https://en.wikipedia.org/wiki/Centroid):** the balance point of a cross section.
  It is the middle of the area.
- **[Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area):** a number that tells how well a shape resists bending.
  A tall shape has a larger number than a flat shape of the same area.
  People also call it the moment of inertia.
- **[<abbr title="The integral of the product of the two coordinate distances over the area.">Product of inertia</abbr>](https://en.wikipedia.org/wiki/Second_moment_of_area#Product_moment_of_area):** a number that tells how lopsided a shape is.
  It is 0 for a shape that is symmetric about the axes.
- **[Principal axes](https://en.wikipedia.org/wiki/Second_moment_of_area):** the two perpendicular directions in which the second moment is largest and smallest.
- **[<abbr title="A length describing how far area is spread from an axis.">Radius of gyration</abbr>](https://en.wikipedia.org/wiki/Radius_of_gyration):** a length that tells how far the area is spread from an axis.
- **[Section modulus (elastic)](https://en.wikipedia.org/wiki/Section_modulus#Elastic_section_modulus):** the second moment divided by the distance to the outer edge.
  It tells how much bending the shape can take before the outer edge reaches a given [stress](https://en.wikipedia.org/wiki/Stress_(mechanics)).
- **[Plastic section modulus](https://en.wikipedia.org/wiki/Section_modulus#Plastic_section_modulus):** a section modulus for a beam that has [yielded](https://en.wikipedia.org/wiki/Yield_(engineering)) all the way through.
- **[<abbr title="The line that divides a section into equal areas for plastic bending.">Plastic neutral axis</abbr>](https://en.wikipedia.org/wiki/Section_modulus#Plastic_section_modulus):** the line that splits the area into two equal halves.
- **[Torsion constant](https://en.wikipedia.org/wiki/Torsion_constant):** a number that tells how well a shape resists twisting.
  It is not the [polar moment](https://en.wikipedia.org/wiki/Polar_moment_of_inertia).
- **<abbr title="The point where a sideways load causes no twist.">Shear centre</abbr>:** the point where a sideways load causes no twist.
- **<abbr title="A geometric measure used to describe resistance to nonuniform twisting with warping.">Warping constant</abbr>:** a number that tells how much a thin open shape bends out of its plane when it twists.
- **[Thin-wall](https://en.wikipedia.org/wiki/Torsion_constant#Thin_walled_open_tube_of_uniform_thickness):** a shape whose wall is much thinner than the other sizes.
  Thin-wall formulas are only close for such shapes.
- **[<abbr title="The wide plates of an I, channel or T shape.">Flange</abbr> and <abbr title="The plate joining the flanges of an I, channel or T shape.">web</abbr>](https://en.wikipedia.org/wiki/I-beam):** in an I, channel or T shape, the flanges are the wide plates.
  The web is the plate that joins them.
- **[<abbr title="A rounded inside corner.">Fillet</abbr>](https://en.wikipedia.org/wiki/Fillet_(mechanics)):** a rounded inside corner.
- **[<abbr title="An angle unit equal to the angle subtended by an arc as long as its radius.">Radian</abbr>](https://en.wikipedia.org/wiki/Radian):** a unit of angle.
  180 degrees is about 3.14159 radians.
- **[Composite section](https://en.wikipedia.org/wiki/Composite_construction):** a shape made of several parts, for example a steel beam with a concrete slab.
- **<abbr title="The 32-bit and 64-bit floating-point number types used by the library.">f32 and f64</abbr>:** two number types of the computer.
  [`f64`](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) is more exact.
  [`f32`](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) is smaller.
- **[Unit](https://en.wikipedia.org/wiki/Unit_of_measurement):** the library has no units.
  Use one length unit for all inputs.
  Then the area is in unit^2, the moduli are in unit^3 and the second moments are in unit^4.
  Angles are in radians.

## How the parts fit together

- **Choose dimensions, then measure a shape.**
  Start with a shape maker such as [`Rectangle::new`](#rectanglenew), [`Circle::new`](#circlenew) or [`IShape::symmetric`](#ishapesymmetric).
  Each checks its dimensions and returns a shape or an error.
  Pass that shape to [`Shape::section`](#shapesection) to get its `Section` result.
  Read the area, centroid, moments and moduli from that result.
  Use [`HollowRectangle::rounded`](#hollowrectanglerounded) for rounded corners or [`IShape::symmetric_tapered`](#ishapesymmetric_tapered) for sloping flanges.
- **Use corner points as an alternative.**
  Pass the outline directly to [`polygon`](#polygon) to get a `Section` without making a standard shape.
  Pass the same outline separately to [`polygon_plastic`](#polygon_plastic) to get a `Plastic` result.
  The `polygon` result has no plastic fields filled in.
  The separate result provides `zpx`, `zpy`, `x_pna` and `y_pna`.
- **Combine measured parts.**
  Call [`Composite::new`](#compositenew) once.
  Feed each part's `Section` to [`Composite::add`](#compositeadd) with its move, turn and weight.
  Use weight 1 for a solid or -1 for a hole.
  Call [`Composite::section`](#compositesection) after adding the parts to get the combined `Section`.
- **Choose the axes for moments.**
  Copy `ixx`, `iyy` and `ixy` from a `Section` into a `Moments` record.
  Feed it and the section's area to [`shift`](#shift) to use parallel axes away from the centroid.
  Alternatively, feed it to [`rotate`](#rotate) to turn the axes.
  Feed moments to [`principal`](#principal) to get the largest and smallest values and their angle.
  A `Section` already includes principal values about its centroid.
  Use radians for turn angles.
- **Calculate twisting properties separately.**
  Feed dimensions directly to [`torsion_circle`](#torsion_circle), [`torsion_hollow_circle`](#torsion_hollow_circle), [`torsion_ellipse`](#torsion_ellipse), [`torsion_equilateral_triangle`](#torsion_equilateral_triangle) or [`torsion_rectangle`](#torsion_rectangle).
  Each returns a torsion constant rather than a `Section`.
  For thin walls, use [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) for a closed loop or [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) for open strips.
  For suitable shapes, [`Channel::shear_centre_x`](#channelshear_centre_x) and [`Channel::warping_constant`](#channelwarping_constant) take the shape directly.
- **Use small elements for more general shapes.**
  The [finite-element functions in Perl](#finite-element-functions-in-perl) take node pairs and triangle indices instead of a `Section`.
  Use `torsion_constant_fem`, `warping_constant_fem` or `shear_centre_trefftz` for the corresponding property.
  Use `shear_areas_pilkey` or `shear_areas_cowper` for [shear](https://en.wikipedia.org/wiki/Shear_stress) areas.
  Those functions also take [Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio).
- **Repeat a calculation in batches.**
  Use [`rectangle_batch`](#rectangle_batch) for lists of widths and heights.
  Use [`polygon_batch`](#polygon_batch) for outlines with the same number of corners.
  Each fills caller-provided result slots with a `Section` or an error.
  [`batch_kernel`](#batch_kernel) reports the code path used by this build.

## Finite-element functions in Perl

The [Perl guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md#finite-element-sections) describes these functions and their `_f32` twins. They take node pairs and triangle indices; the shear-area functions also take Poisson's ratio.

| Perl function | Result |
|---|---|
| `torsion_constant_fem` | One number, the torsion constant J, in unit^4. |
| `warping_constant_fem` | One number, the warping constant Cw about the shear centre, in unit^6. |
| `shear_centre_trefftz` | An array ref `[x, y]`, the shear centre in the frame and length unit of the input. |
| `shear_areas_pilkey` | A hash ref with `asy` and `asz` in unit^2, and the unitless coefficients `ky = asy / area` and `kz = asz / area`. |
| `shear_areas_cowper` | A hash ref with `asy` and `asz` in unit^2, and the unitless coefficients `ky = asy / area` and `kz = asz / area`. |

## Shared items

### Shape::section

**In plain words:** Gives all the section numbers of a shape that you made. Use it when you want the area, the centroid, the moments and the moduli.

**More detail:** The returned record describes area spread about axes through the centroid, not a load capacity. Each shape supplies area and moments to a shared finishing step using the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem) and principal-axis formulas. The finishing step rejects nonfinite fields and positive properties below the smallest normal value of the chosen number type. Plastic fields remain `None` where that shape has no supported formula.

**How it fits:** Make a shape first with a constructor such as [`Rectangle::new`](#rectanglenew). Use [`principal`](#principal) on a separate set of moments when you need another principal-axis calculation.

**Inputs:**
- The shape. You call it on a value such as a `Rectangle` or an `IShape`.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. Some plastic fields are `None` when this crate has no closed form for the shape.

**It fails when:** It fails with `OutOfRange` when a result is not a finite number, or is too small for the number type (for example, very large or very small sizes in `f32`).

**Method:** Each shape type uses its own closed formula, then a shared step fills the derived fields (principal moments, radii, moduli).

**With an uncertainty:** This function takes plain numbers only.

## Basic shapes

### Rectangle::new

**In plain words:** Makes a solid rectangle. Use it for a plank, a bar or a slab.

**More detail:** The result stores a checked [rectangle](https://en.wikipedia.org/wiki/Rectangle) for later measurement. Its section step multiplies width by height for area and uses width times height cubed divided by twelve for the horizontal second moment. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `width`: the size along x; a length. It must be a finite number greater than 0.
- `height`: the size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/basic.md#rectanglenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.RECTANGLE` (and `SECTIONS.RECTANGLE_F32` for single precision). The result is the 24 section properties.

### Rectangle::width

**In plain words:** Tells you the width that the shape stores. Use it to check a shape that you made.

**More detail:** The width. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/basic.md#rectangle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Rectangle::height

**In plain words:** Tells you the height that the shape stores. Use it to check a shape that you made.

**More detail:** The height. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The height, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/basic.md#rectangle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Circle::new

**In plain words:** Makes a solid round bar. Use it for a rod or a shaft.

**More detail:** The result stores a checked [circle](https://en.wikipedia.org/wiki/Circle) for later measurement. Its section step uses pi times radius squared for area and pi times radius to the fourth power divided by four for either centroidal second moment. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `diameter`: the width of the circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

**Method:** It checks the input and stores it.

**Sources:** definition. Method: `docs/methods/basic.md#circlenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.CIRCLE` (and `SECTIONS.CIRCLE_F32` for single precision). The result is the 24 section properties.

### Circle::diameter

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

**More detail:** The diameter. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/basic.md#circle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### HollowCircle::new

**In plain words:** Makes a round pipe. Use it when you know the outer diameter and the wall.

**More detail:** The result stores a checked [circular tube](https://en.wikipedia.org/wiki/Annulus_(mathematics)) for later measurement. Its section step factors the difference between outer and inner circle properties to limit lost precision for thin walls. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `diameter`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter, thickness). Also fails when `thickness` is not less than half of `diameter`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/basic.md#hollowcirclenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.HOLLOW_CIRCLE` (and `SECTIONS.HOLLOW_CIRCLE_F32` for single precision). The result is the 24 section properties.

### HollowCircle::diameter

**In plain words:** Tells you the outer diameter that the shape stores. Use it to check a shape that you made.

**More detail:** The outer diameter. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The outer diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/basic.md#hollowcircle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### HollowCircle::thickness

**In plain words:** Tells you the wall thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The wall thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The wall thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/basic.md#hollowcircle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

## Hollow boxes and ellipses

### HollowRectangle::new

**In plain words:** Makes a rectangular tube with sharp corners. Use it for a box beam.

**More detail:** The result stores a checked [rectangular tube](https://en.wikipedia.org/wiki/Structural_steel) for later measurement. Its section step sums the walls as positive rectangles to avoid subtracting nearly equal solid boxes. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `thickness` must be less than half of `width` and less than half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness). Also fails when the wall is not less than half of the width or half of the height.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/hollow_box_ellipse.md#hollowrectanglenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### HollowRectangle::rounded

**In plain words:** Makes a rectangular tube with round outer corners. Use it for a square or rectangular tube from a mill.

**More detail:** The result stores a tube with rounded outer and inner corners. Its section step subtracts rounded regions built from rectangles and [circular sectors](https://en.wikipedia.org/wiki/Circular_sector). The inner radius is the outer radius minus wall thickness. Strict radius limits keep both rounded outlines inside the stated width and height.

**How it fits:** Use [`HollowRectangle::new`](#hollowrectanglenew) for sharp corners. Call [`Shape::section`](#shapesection) to measure either shape.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `thickness`: the wall; a length. It must be a finite number greater than 0.
- `outer_radius`: the radius of the outer corners; a length. It must be a finite number greater than 0.
- `outer_radius` must be greater than `thickness` and less than half of `width` and half of `height`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, thickness, outer_radius). Also fails when `outer_radius` is not greater than `thickness`, or not less than half of both outer sizes.

**Method:** It checks the inputs and stores them. The inner corner radius is `outer_radius - thickness`.

**Sources:** definition. Method: `docs/methods/hollow_box_ellipse.md#hollowrectanglerounded`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Ellipse::new

**In plain words:** Makes a solid oval. Use it for an oval bar.

**More detail:** The result stores a checked [ellipse](https://en.wikipedia.org/wiki/Ellipse) for later measurement. Its section step uses the two half-widths to scale circle area and moment formulas. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height).

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/hollow_box_ellipse.md#ellipsenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.ELLIPSE` (and `SECTIONS.ELLIPSE_F32` for single precision). The result is the 24 section properties.

### HollowEllipse::new

**In plain words:** Makes an oval tube. Use it when you know the outer and the inner oval sizes.

**More detail:** The result stores a checked [oval tube](https://en.wikipedia.org/wiki/Ellipse) for later measurement. Its section step subtracts the inner oval area and uses factored differences for the moments. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `width`: the outer size along x; a length. It must be a finite number greater than 0.
- `height`: the outer size along y; a length. It must be a finite number greater than 0.
- `inner_width`: the inner size along x; less than `width`; a length. It must be a finite number greater than 0.
- `inner_height`: the inner size along y; less than `height`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: width, height, inner_width, inner_height). Also fails when an inner size is not less than its outer size.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/hollow_box_ellipse.md#hollowellipsenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.HOLLOW_ELLIPSE` (and `SECTIONS.HOLLOW_ELLIPSE_F32` for single precision). The result is the 24 section properties.

## Straight-edged shapes

### Triangle::new

**In plain words:** Makes a triangle. Use it for a gusset or a wedge.

**More detail:** The result stores a checked [triangle](https://en.wikipedia.org/wiki/Triangle) for later measurement. Its section step uses half the base times height for area and the average of the three corner coordinates for the centroid. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `base`: the bottom edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.
- `apex_offset`: the sideways position of the top point; any finite number.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: base, height). Also fails when `apex_offset` is NaN or infinite.

**Method:** It checks the inputs and stores them.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.TRIANGLE` (and `SECTIONS.TRIANGLE_F32` for single precision). The result is the 24 section properties.

### Trapezoid::new

**In plain words:** Makes a trapezoid with two parallel edges. Use it for a sloped bank or a tapered bar.

**More detail:** The result stores a checked [trapezoid](https://en.wikipedia.org/wiki/Trapezoid) for later measurement. Its section step uses the average of the parallel widths times height for area and weights the centroid toward the wider edge. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `bottom_width`: the bottom edge; a length. It must be a finite number greater than 0.
- `top_width`: the top edge; a length. It must be a finite number greater than 0.
- `height`: the height; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: bottom_width, top_width, height).

**Method:** It checks the inputs and stores them.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.TRAPEZOID` (and `SECTIONS.TRAPEZOID_F32` for single precision). The result is the 24 section properties.

### RegularPolygon::new

**In plain words:** Makes a shape with equal sides and equal angles, such as a hexagon. Use it for a hex bar or a nut.

**More detail:** The result stores a checked [regular polygon](https://en.wikipedia.org/wiki/Regular_polygon) for later measurement. Its section step sums corner contributions through 4096 sides and uses closed forms above that count to keep the work bounded. The side count may be any `u32` value of at least 3.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `sides`: the number of sides, a whole number of 3 or more.
- `circumradius`: the distance from the middle to a corner; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: sides, circumradius). Also fails when `sides` is less than 3.

**Method:** It checks the inputs and stores them. For a large side count it uses closed forms.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.REGULAR_POLYGON` (and `SECTIONS.REGULAR_POLYGON_F32` for single precision). The result is the 24 section properties.

## Circular parts

### CircularSector::new

**In plain words:** Makes a pie slice of a disc. Use it for a wedge of a round part.

**More detail:** The result stores a checked [circular sector](https://en.wikipedia.org/wiki/Circular_sector) for later measurement. Its section step uses radius squared times the half angle for area and places the centroid on the symmetry line. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/circular.md#circularsectornew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### CircularSector::annular

**In plain words:** Makes a pie slice with the middle cut out. Use it for a part of a ring.

**More detail:** The result stores the portion of an [annulus](https://en.wikipedia.org/wiki/Annulus_(mathematics)) between two radii and two radial edges. Its section step uses factored differences of radius powers to preserve thin-ring precision. The inner radius must be positive and strictly smaller than the outer radius.

**How it fits:** Use [`CircularSector::new`](#circularsectornew) for a solid wedge. Read [`CircularSector::inner_radius`](#circularsectorinner_radius) to check the hole before calling [`Shape::section`](#shapesection).

**Inputs:**
- `radius`: the outer radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the opening angle, in radians; greater than 0 and not more than pi.
- `inner_radius`: the radius of the cut-out; greater than 0 and less than `radius`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle, inner_radius). Also fails when `inner_radius` is not greater than 0 and less than `radius`.

**Method:** It checks the inputs and removes the inner sector.

**Sources:** definition. Method: `docs/methods/circular.md#circularsectorannular`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### CircularSector::inner_radius

**In plain words:** Tells you the inner radius that the shape stores. Use it to check a shape that you made.

**More detail:** The inner radius. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs. A solid sector has a zero inner radius.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The inner radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/circular.md#circularsector-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### CircularSector::radius

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

**More detail:** The radius. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/circular.md#circularsector-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### CircularSector::half_angle

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

**More detail:** The half angle. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The angle is in radians, not a length unit.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The half angle, in the length unit that you used. It is in radians.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/circular.md#circularsector-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Semicircle::new

**In plain words:** Makes a half disc. Use it for half of a round bar.

**More detail:** The result stores a checked [semicircle](https://en.wikipedia.org/wiki/Semicircle) for later measurement. Its section step uses half the disc area and places the centroid four radii divided by three pi above the straight edge. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `diameter`: the width of the full circle; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: diameter).

**Method:** It checks the input and stores it.

**Sources:** definition. Method: `docs/methods/circular.md#semicirclenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Semicircle::diameter

**In plain words:** Tells you the diameter that the shape stores. Use it to check a shape that you made.

**More detail:** The diameter. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The diameter, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/circular.md#semicircle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### CircularSegment::new

**In plain words:** Makes the cap of a disc that a straight cut leaves. Use it for the filled part of a part-full pipe.

**More detail:** The result stores the dimensions of a [circular segment](https://en.wikipedia.org/wiki/Circular_segment) for later measurement. For a half angle at most pi/2, its section step sums narrow strips with a 16-point [Gauss–Legendre rule](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature) to avoid subtracting nearly equal quantities. Above pi/2 it uses closed formulas. The constructor accepts half angles greater than 0 and at most pi.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `radius`: the radius; a length. It must be a finite number greater than 0.
- `half_angle`: half of the angle that the cut spans, in radians; greater than 0 and not more than pi.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: radius, half_angle). Also fails when `half_angle` is not greater than 0 or is greater than pi.

**Method:** It checks the inputs and stores them. The section step uses strip quadrature.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### CircularSegment::radius

**In plain words:** Tells you the radius that the shape stores. Use it to check a shape that you made.

**More detail:** The radius. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The radius, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**With an uncertainty:** This function takes plain numbers only.

### CircularSegment::half_angle

**In plain words:** Tells you the half angle that the shape stores. Use it to check a shape that you made.

**More detail:** The half angle. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The angle is in radians, not a length unit.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The half angle, in the length unit that you used. It is in radians.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**With an uncertainty:** This function takes plain numbers only.

## I, channel, tee, angle and Z shapes

### IShape::new

**In plain words:** Makes an I beam whose top and bottom flanges can differ. Use it for a built-up girder.

**More detail:** The result stores a checked [I section](https://en.wikipedia.org/wiki/I-beam) for later measurement. Its sharp-corner section step sums two flanges and the intervening web as separate rectangles. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `depth`: the total height; a length. It must be a finite number greater than 0.
- `top_width`: the top flange width; a length. It must be a finite number greater than 0.
- `top_thickness`: the top flange thickness; a length. It must be a finite number greater than 0.
- `bottom_width`: the bottom flange width; a length. It must be a finite number greater than 0.
- `bottom_thickness`: the bottom flange thickness; a length. It must be a finite number greater than 0.
- `web_thickness`: the web thickness; a length. It must be a finite number greater than 0.
- The two flange thicknesses together must be less than `depth`, and `web_thickness` must be less than each flange width.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness). Also fails when the flanges together are not less than `depth`, or when `web_thickness` is not less than a flange width.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishapenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### IShape::symmetric

**In plain words:** Makes an I beam with two equal flanges. Use it for a rolled I beam with sharp corners.

**More detail:** The result stores a checked [I section](https://en.wikipedia.org/wiki/I-beam) for later measurement. Its sharp-corner section step sums two flanges and the intervening web as separate rectangles. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishapesymmetric`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.I_SHAPE_SYMMETRIC` (and `SECTIONS.I_SHAPE_SYMMETRIC_F32` for single precision). The result is the 24 section properties.

### IShape::symmetric_filleted

**In plain words:** Makes an equal-flange I beam with rounded inside corners. Use it for a rolled I beam from a mill.

**More detail:** The result stores equal flanges with four [fillets](https://en.wikipedia.org/wiki/Fillet_(mechanics)) at the web. Each added corner is a square minus a quarter disc, combined with the rectangles by the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem). The radius must be positive and fit strictly within the clear space between the web and flange edges.

**How it fits:** Use [`IShape::symmetric`](#ishapesymmetric) for sharp corners. Call [`Shape::section`](#shapesection) for the area properties or [`IShape::root_radius`](#ishaperoot_radius) to read the stored corner size.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.
- `root_radius`: the radius of the four inside corners; a length. It must be a finite number greater than 0. It must also satisfy `2*r < depth - 2*flange_thickness` and `2*r < flange_width - web_thickness`.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness, root_radius). Also fails when `root_radius` is too large for the web and the flanges.

**Method:** It checks the inputs. Each fillet adds a square of side r and removes a quarter disc.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishapesymmetric_filleted`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### IShape::root_radius

**In plain words:** Tells you the root radius of the fillets that the shape stores. Use it to check a shape that you made.

**More detail:** The root radius of the fillets. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs. A sharp shape has a zero root radius.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The root radius of the fillets, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::depth

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

**More detail:** The total depth. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The total depth, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::top_width

**In plain words:** Tells you the top flange width that the shape stores. Use it to check a shape that you made.

**More detail:** The top flange width. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The top flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::top_thickness

**In plain words:** Tells you the top flange thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The top flange thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The top flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::bottom_width

**In plain words:** Tells you the bottom flange width that the shape stores. Use it to check a shape that you made.

**More detail:** The bottom flange width. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The bottom flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::bottom_thickness

**In plain words:** Tells you the bottom flange thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The bottom flange thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The bottom flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::web_thickness

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The web thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The web thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/i_shape.md#ishape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### IShape::shear_centre_y

**In plain words:** Tells you the height of the shear centre above the bottom face. Use it when a sideways load must cause no twist.

**More detail:** The result locates the point where a sideways load causes no twist, using the bottom face as the height origin. The [thin-wall shear-centre model](https://en.wikipedia.org/wiki/Shear_center) weights the flange positions by their second moments about the web centreline. Equal flanges put this point halfway up the depth. Root fillets do not alter this approximation, and extreme dimensions can overflow or underflow.

**How it fits:** Create the beam with [`IShape::new`](#ishapenew) or [`IShape::symmetric`](#ishapesymmetric). Use [`IShape::warping_constant`](#ishapewarping_constant) for the related thin-wall warping measure.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance from the bottom face to the shear centre, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model with the two flange stiffnesses.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapeshear_centre_y`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### IShape::warping_constant

**In plain words:** Tells you how strongly the I beam resists out-of-plane bending when it twists. Use it for a lateral buckling check.

**More detail:** The result is a geometric measure for out-of-plane deformation during [warping torsion](https://en.wikipedia.org/wiki/Warping_(mechanics)), in unit^6. It multiplies the squared flange-midline spacing by the product of flange second moments divided by their sum. This thin-wall approximation omits finite-thickness corner effects. Extreme dimensions can overflow or underflow.

**How it fits:** Use [`IShape::shear_centre_y`](#ishapeshear_centre_y) to locate the reference point for this model. Use [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) for a separate twisting constant rather than a warping constant.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapewarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### Channel::new

**In plain words:** Makes a C-shaped channel with two flanges on one side of the web. Use it for a purlin or a rail.

**More detail:** The result stores a checked [channel](https://en.wikipedia.org/wiki/Structural_channel) for later measurement. Its sharp-corner section step sums the web and two projecting flange rectangles. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/channel_tee.md#channelnew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.CHANNEL` (and `SECTIONS.CHANNEL_F32` for single precision). The result is the 24 section properties.

### Channel::shear_centre_x

**In plain words:** Tells you where the shear centre of a channel lies. It is outside the web, so a load through the web makes the channel twist.

**More detail:** The result is the sideways coordinate of the [shear centre](https://en.wikipedia.org/wiki/Shear_center) measured from the web face. The thin-wall formula balances the flange and web contributions along their midlines. The point can lie outside the channel, to the left of its web. This is a thin-wall approximation even when the constructor accepts thick walls.

**How it fits:** Create a channel with [`Channel::new`](#channelnew) first. Use [`Channel::warping_constant`](#channelwarping_constant) for the related warping measure.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance of the shear centre from the web face, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelshear_centre_x`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### Channel::warping_constant

**In plain words:** Tells you how strongly the channel resists out-of-plane bending when it twists.

**More detail:** The result is a geometric measure for out-of-plane deformation during [warping torsion](https://en.wikipedia.org/wiki/Warping_(mechanics)), in unit^6. It integrates a squared measure of the area swept from the shear centre along the wall midlines, weighted by wall thickness. This thin-wall approximation omits finite-thickness corner effects. Extreme dimensions can overflow or underflow.

**How it fits:** Use [`Channel::shear_centre_x`](#channelshear_centre_x) to locate the reference point for this model. Use [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) for a separate twisting constant rather than a warping constant.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelwarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### Tee::new

**In plain words:** Makes a T shape: one flange on top of a stem. Use it for a cut beam or a rib.

**More detail:** The result stores a checked [tee](https://en.wikipedia.org/wiki/T-beam) for later measurement. Its sharp-corner section step sums the flange and the stem below it as separate rectangles. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them. The depth includes the flange.

**Sources:** definition. Method: `docs/methods/channel_tee.md#teenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Tee::shear_centre_y

**In plain words:** Tells you the height of the shear centre of a T shape.

**More detail:** The result places the [shear centre](https://en.wikipedia.org/wiki/Shear_center) halfway through the flange thickness, measured from the stem end. The thin-wall model uses the meeting point of the stem and flange midlines. It does not account for finite-thickness corner effects.

**How it fits:** Create a tee with [`Tee::new`](#teenew) first. Compare the point with the centroid returned by [`Shape::section`](#shapesection).

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The distance of the shear centre from the stem end, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#teeshear_centre_y`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### Angle::new

**In plain words:** Makes an L-shaped angle with two legs that can differ. Use it for an angle iron.

**More detail:** The result stores a checked [angle](https://en.wikipedia.org/wiki/Structural_steel) for later measurement. Its sharp-corner section step sums one full leg and the part of the other leg outside it. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `leg_x`: the length of the leg along x, with the corner; a length. It must be a finite number greater than 0.
- `leg_y`: the length of the leg along y, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness of both legs; less than both legs; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg_x, leg_y, thickness). Also fails when `thickness` is not less than `leg_x` or `leg_y`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/angle_z.md#anglenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.ANGLE` (and `SECTIONS.ANGLE_F32` for single precision). The result is the 24 section properties.

### Angle::equal

**In plain words:** Makes an L-shaped angle with two equal legs.

**More detail:** The result stores a checked [angle](https://en.wikipedia.org/wiki/Structural_steel) for later measurement. Its sharp-corner section step sums one full leg and the part of the other leg outside it. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `leg`: the length of each leg, with the corner; a length. It must be a finite number greater than 0.
- `thickness`: the thickness; less than `leg`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: leg, thickness). Also fails when `thickness` is not less than `leg`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/angle_z.md#angleequal`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.ANGLE_EQUAL` (and `SECTIONS.ANGLE_EQUAL_F32` for single precision). The result is the 24 section properties.

### Angle::leg_x

**In plain words:** Tells you the leg length along x that the shape stores. Use it to check a shape that you made.

**More detail:** The leg length along x. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The leg length along x, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#angle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Angle::leg_y

**In plain words:** Tells you the leg length along y that the shape stores. Use it to check a shape that you made.

**More detail:** The leg length along y. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The leg length along y, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#angle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Angle::thickness

**In plain words:** Tells you the thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#angle-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### Angle::shear_centre

**In plain words:** Tells you where the shear centre of an angle lies. It lies at the corner point, half a thickness from each outer face.

**More detail:** The returned pair locates the meeting point of the leg midlines. The [thin-wall shear-centre model](https://en.wikipedia.org/wiki/Shear_center) puts each coordinate at half the thickness. This approximation omits corner effects and does not generally give the area centroid.

**How it fits:** Create the angle with [`Angle::new`](#anglenew) or [`Angle::equal`](#angleequal). Use [`Shape::section`](#shapesection) for its area centroid.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** Two numbers `[x, y]`, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#angleshear_centre`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::new

**In plain words:** Makes a Z shape: two flanges that point to opposite sides of the web. Use it for a Z purlin.

**More detail:** The result stores a checked [Z section](https://en.wikipedia.org/wiki/Structural_steel) for later measurement. Its section step sums three rectangles with the flanges on opposite sides of the web. The constructor checks the stated input limits before storing dimensions in the chosen number type.

**How it fits:** Call [`Shape::section`](#shapesection) next to calculate the geometric properties. Use [`polygon`](#polygon) instead when your outline does not match this standard shape.

**Inputs:**
- `depth`: the total height, with both flanges; a length. It must be a finite number greater than 0.
- `flange_width`: the width of the flange, with the web; a length. It must be a finite number greater than 0.
- `flange_thickness`: the thickness of a flange; less than half of `depth`; a length. It must be a finite number greater than 0.
- `web_thickness`: the thickness of the web; less than `flange_width`; a length. It must be a finite number greater than 0.

**Result:** A shape value. Call `Shape::section` on it to get the numbers.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`; the checks run in the order of the inputs: depth, flange_width, flange_thickness, web_thickness). Also fails when `flange_thickness` is not less than half of `depth`, or when `web_thickness` is not less than `flange_width`.

**Method:** It checks the inputs and stores them.

**Sources:** definition. Method: `docs/methods/angle_z.md#zshapenew`.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

**Excel XLL:** Call `SECTIONS.Z_SHAPE` (and `SECTIONS.Z_SHAPE_F32` for single precision). The result is the 24 section properties.

### ZShape::depth

**In plain words:** Tells you the total depth that the shape stores. Use it to check a shape that you made.

**More detail:** The total depth. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The total depth, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#zshape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::flange_width

**In plain words:** Tells you the flange width that the shape stores. Use it to check a shape that you made.

**More detail:** The flange width. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The flange width, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#zshape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::flange_thickness

**In plain words:** Tells you the flange thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The flange thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The flange thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#zshape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::web_thickness

**In plain words:** Tells you the web thickness that the shape stores. Use it to check a shape that you made.

**More detail:** The web thickness. This [accessor method](https://en.wikipedia.org/wiki/Method_(computer_programming)) copies the stored field without recalculating it, so it adds no rounding. The value uses the same length unit as the constructor inputs.

**How it fits:** Read this value after constructing the shape. Call [`Shape::section`](#shapesection) for calculated properties rather than stored dimensions.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The web thickness, in the length unit that you used.

**It fails when:** It never fails.

**Method:** It returns the stored value.

**Sources:** definition. Method: `docs/methods/angle_z.md#zshape-accessors`.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::shear_centre

**In plain words:** Tells you where the shear centre of a Z shape lies.

**More detail:** The returned pair locates the [shear centre](https://en.wikipedia.org/wiki/Shear_center) in the input frame. Point symmetry puts it at the area centroid: half the depth and a flange width minus half the web thickness from the left edge. The calculation uses the thin-wall model.

**How it fits:** Create the section with [`ZShape::new`](#zshapenew). Use [`ZShape::warping_constant`](#zshapewarping_constant) for warping about this point.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** Two numbers `[x, y]`, in your length unit.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#zshapeshear_centre`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### ZShape::warping_constant

**In plain words:** Tells you how strongly the Z shape resists out-of-plane bending when it twists.

**More detail:** The result is a geometric measure for out-of-plane deformation during [warping torsion](https://en.wikipedia.org/wiki/Warping_(mechanics)), in unit^6. It sums the squared, mean-adjusted measure of area swept from the shear centre along three wall midlines, weighted by wall thickness. This thin-wall approximation omits finite-thickness corner effects. Extreme dimensions can overflow or underflow.

**How it fits:** Use [`ZShape::shear_centre`](#zshapeshear_centre) to locate the reference point for this model. Use [`torsion_thin_wall_open_approx`](#torsion_thin_wall_open_approx) for a separate twisting constant rather than a warping constant.

**Inputs:**
- None. You call it on a shape that you made.

**Result:** The warping constant, in unit^6.

**It fails when:** It never fails.

**Method:** It uses the thin-wall midline model.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#zshapewarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

## Polygons and composite sections

### polygon

**In plain words:** Gives the section numbers of any flat shape that you describe by its corner points. Use it when no standard shape fits.

**More detail:** The result contains elastic area properties about the centroid of your outline. [Green’s theorem](https://en.wikipedia.org/wiki/Green%27s_theorem) replaces area integrals with sums along the edges. Coordinates are shifted to the first vertex before summing to reduce loss of precision far from the origin. Either boundary order is accepted, but the code does not check for crossing edges.

**How it fits:** Use [`polygon_plastic`](#polygon_plastic) separately for plastic moduli and equal-area lines. Use [`polygon_batch`](#polygon_batch) when many outlines share the same corner count.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4. The plastic fields are `None`.

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`). The library does not check that the edges cross.

**Method:** It applies Green's theorem to the edges.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/polygon.md#polygon`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### polygon_plastic

**In plain words:** Gives the plastic section moduli and the two lines that split the area into equal halves. Use it when you design for full yield of the section.

**More detail:** The result gives the equal-area lines and the sums of area times distance from them. The [bisection method](https://en.wikipedia.org/wiki/Bisection_method) halves a bracket around each line until the chosen number type cannot represent a midpoint strictly inside it. Edge integrals give each half’s area and first moment without allocating a clipped polygon. The outline must be simple, with no crossing edges; the code does not check this condition.

**How it fits:** Pass the same outline to [`polygon`](#polygon) for elastic properties. For a standard rectangle, [`Rectangle::new`](#rectanglenew) followed by [`Shape::section`](#shapesection) gives both elastic and plastic moduli.

**Inputs:**
- `vertices`: a list of at least 3 corner points `[x, y]`, in one length unit. List them in order along the edge. Either direction is allowed. The last point joins to the first point by itself. Each coordinate must be finite.

**Result:** A `Plastic` record: `zpx` and `zpy` (unit^3) and the equal-area lines `x_pna` and `y_pna` (unit).

**It fails when:** There are fewer than 3 points (`TooFewVertices`), a coordinate is NaN or infinite (`InvalidInput`), the area is 0 (`ZeroArea`), or a result is out of range (`OutOfRange`).

**Method:** It finds the equal-area lines, then takes the moment of each half about them.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/plastic.md#polygon_plastic`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

### Composite::new

**In plain words:** Starts an empty composite section. Use it before you add the parts of a built-up shape.

**More detail:** The result is an empty accumulator for a [composite section](https://en.wikipedia.org/wiki/Composite_construction). It initializes the weighted area and moment sums to zero without allocating storage. An empty accumulator cannot yet produce a valid section.

**How it fits:** Call [`Composite::add`](#compositeadd) for each measured part. Call [`Composite::section`](#compositesection) after the combined weighted area becomes positive.

**Inputs:**
- None.

**Result:** An empty `Composite`.

**It fails when:** It never fails. Asking for `section` before you add a part gives `ZeroArea`.

**Method:** It sets all sums to 0.

**Sources:** definition. Method: `docs/methods/composite.md#compositenew`.

**With an uncertainty:** This function takes plain numbers only.

### Composite::add

**In plain words:** Adds one part to a composite section, in a place that you choose. Use it once for each part. Give a hole a weight of -1.

**More detail:** This call updates the accumulated weighted area and moments rather than returning a new section. It turns the part about its own origin, moves it, then applies the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem). A negative weight subtracts a hole; a positive material ratio weights a transformed section. Sums use the first part’s centroid as a local origin to reduce loss of precision for distant coordinates.

**How it fits:** Begin with [`Composite::new`](#compositenew) and obtain each part with [`Shape::section`](#shapesection) or [`polygon`](#polygon). Finish with [`Composite::section`](#compositesection).

**Inputs:**
- `part`: the `Section` of the part.
- `dx`, `dy`: how far the part moves along x and y, in your length unit; finite.
- `angle`: the turn of the part, in radians, counterclockwise; finite.
- `weight`: 1 for solid, -1 for a hole, or a ratio for a different material; finite and not 0.

**Result:** Nothing. The part is added to the sum.

**It fails when:** `dx`, `dy` or `angle` is NaN or infinite, or `weight` is NaN, infinite or 0 (`InvalidInput`). A refused part changes nothing.

**Method:** It moves the part, then adds its weighted area and moments to the sums.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/composite.md#compositeadd`. Open gap: textbook parallel-axis sums; the derivation from the parallel-axis rule is not written out in this file; no source text was read.

**With an uncertainty:** This function takes plain numbers only.

### Composite::section

**In plain words:** Gives the section numbers of all parts together.

**More detail:** The result describes the combined weighted area about its own centroid. The [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem) removes the accumulated offset contributions from the summed moments. Only positive-weight parts contribute to the bounding box, so holes do not expand it. The combined area must be positive, and plastic moduli remain unavailable.

**How it fits:** Call [`Composite::add`](#compositeadd) for all parts before reading this result. Use [`principal`](#principal) if you later assemble another set of moments.

**Inputs:**
- None. You call it on a `Composite`.

**Result:** A `Section`: a record of the area, the centroid, the second moments, the section moduli and more. The area uses unit^2, the moduli unit^3, the moments unit^4.

**It fails when:** There is no part, or the weighted area is not greater than 0 (`ZeroArea`); or a result is out of range, or the centroid is outside the box of the parts (`OutOfRange`).

**Method:** It sums the weighted areas and moments, then uses the parallel-axis rule about the new centroid.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/composite.md#compositesection`. Open gap: textbook parallel-axis sums; the derivation is not written out in this file; no source text was read.

**With an uncertainty:** This function takes plain numbers only.

**Excel XLL:** Call `SECTIONS.COMPOSITE` (and `SECTIONS.COMPOSITE_F32` for single precision). The result is the 24 section properties.

## Moments and axes

### shift

**In plain words:** Moves second moments from the centroid to a parallel axis. Use it when you need the moment about an axis that is not through the centroid.

**More detail:** The result describes moments about parallel axes displaced from the centroid. The [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem) adds area times squared offset to each second moment and area times both offsets to the product of inertia. A large offset can round away a small centroidal contribution. This function performs unchecked arithmetic in the chosen number type.

**How it fits:** Start from the centroidal moments returned by [`Shape::section`](#shapesection) or [`polygon`](#polygon). Use [`rotate`](#rotate) to turn axes without moving their origin.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `area`: the area of the shape, in unit^2.
- `dx`, `dy`: the distance between the new axes and the centroid, in your length unit.

**Result:** A `Moments` record about the new axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It applies the parallel-axis rule: add area times the distance squared.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#shift`.

**With an uncertainty:** `shift_u` takes one `Measured` for each of `ixx`, `iyy`, `ixy`, `area`, `dx` and `dy`, in that order. The value has the same bits as the plain result, and the result has a `std_dev`. It has no input limit, so it gives no `near_limit` warning. It has no corner and no jump: every output is available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### rotate

**In plain words:** Turns the axes by an angle and gives the new second moments. Use it when your load is not along the axes of the shape.

**More detail:** The result describes the same area measured about turned axes. A [tensor rotation](https://en.wikipedia.org/wiki/Rotation_of_axes) combines the old moments with sine and cosine of twice the angle. To turn the area within fixed axes, use the negative of its turn angle. A zero angle returns the input unchanged; other inputs are not checked for range or finiteness.

**How it fits:** Use [`shift`](#shift) for parallel axes at another origin. Use [`principal`](#principal) to find the turn that makes the product of inertia zero.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.
- `angle`: the turn of the axes, in radians, counterclockwise.

**Result:** A `Moments` record about the turned axes.

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It applies the tensor rotation formulas.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#rotate`.

**With an uncertainty:** `rotate_u` takes one `Measured` for each of `ixx`, `iyy`, `ixy` and `angle`, in that order. The value has the same bits as the plain result, and the result has a `std_dev`. It has no input limit, so it gives no `near_limit` warning. It has no corner and no jump: every output is available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### principal

**In plain words:** Finds the largest and smallest second moments and the angle of the largest. Use it to find the weak and the strong direction of a shape.

**More detail:** The result gives the largest and smallest second moments and the direction of the larger one. The [eigenvalue method](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) treats the moments as a symmetric two-by-two array of numbers. When the moments are nearly equal, small input changes can greatly change the angle. Inputs are unchecked, and the reported angle uses radians in (-pi/2, pi/2].

**How it fits:** Read centroidal moments from [`Shape::section`](#shapesection) or [`polygon`](#polygon). Pass the resulting angle to [`rotate`](#rotate) to evaluate moments along the principal axes.

**Inputs:**
- `m`: a `Moments` record with `ixx`, `iyy` and `ixy`, in unit^4. Use finite numbers.

**Result:** A `Principal` record: `i1` (larger), `i2` (smaller) and `theta`, the angle in radians from the x axis to the axis of `i1`, in (-pi/2, pi/2].

**It fails when:** It does not check its inputs. A NaN or infinite input gives a NaN or infinite field.

**Method:** It solves the eigenvalue problem of the 2 by 2 moment tensor.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#principal`.

**With an uncertainty:** In Fortran, `rm_sections_principal_u` takes one `measured` for each of `ixx`, `iyy` and `ixy`, and gives `i1`, `i2` and `theta` with a `std_dev`, a gradient and a note each. The note of `theta` is unavailable when the angle has a jump, and the notes of `i1` and `i2` are `near_limit` when `ixx` equals `iyy` and `ixy` is zero. A language that has no uncertain form for this function takes plain numbers.

## Torsion constants

### torsion_circle

**In plain words:** Tells you how well a solid round bar resists twisting.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The circle formula multiplies pi by diameter to the fourth power and divides by 32. It applies to a solid circle without a thin-wall assumption. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`torsion_hollow_circle`](#torsion_hollow_circle) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `diameter`: the width of the bar; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `diameter` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for a circle.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_circle`.

**With an uncertainty:** `torsion_circle_u` takes one `Measured` for `diameter`. The value has the same bits as the plain result, and the result has a `std_dev`. The diameter must be greater than 0. The call gives the warning `near_limit` on `diameter` when the diameter is within 2 standard deviations of 0. It has no corner and no jump: the result is always available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### torsion_hollow_circle

**In plain words:** Tells you how well a round pipe resists twisting.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The ring formula factors the difference of outer and inner fourth powers into products. This form limits lost precision for thin walls and requires twice the thickness to be less than the diameter. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`torsion_circle`](#torsion_circle) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `diameter`: the outer width; a length. It must be a finite number greater than 0.
- `thickness`: the wall; less than half of `diameter`; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0, or `thickness` is not less than half of `diameter` (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for a ring.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_hollow_circle`.

**With an uncertainty:** `torsion_hollow_circle_u` takes one `Measured` for `diameter` and one for `thickness`, in that order. The value has the same bits as the plain result, and the result has a `std_dev`. The thickness must be greater than 0 and less than half the diameter. The call gives the warning `near_limit` on `thickness` when the thickness is within 2 standard deviations of 0 or of half the diameter. It has no corner and no jump: the result is always available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### torsion_ellipse

**In plain words:** Tells you how well a solid oval bar resists twisting.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The ellipse formula uses pi times the cube of the product of the two half-widths, divided by the sum of their squares. Inputs are full widths, and no thin-wall assumption is used. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`Ellipse::new`](#ellipsenew) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `width`: the full size along x; a length. It must be a finite number greater than 0.
- `height`: the full size along y; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for an ellipse.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_ellipse`.

**With an uncertainty:** `torsion_ellipse_u` takes one `Measured` for `width` and one for `height`, in that order. The value has the same bits as the plain result, and the result has a `std_dev`. Each must be greater than 0. The call gives the warning `near_limit` on `width` or `height` when it is within 2 standard deviations of 0. It has no corner and no jump: the result is always available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### torsion_equilateral_triangle

**In plain words:** Tells you how well a bar with an equal-sided triangle section resists twisting.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The equilateral-triangle formula multiplies the fourth power of the side by the square root of three and divides by 80. It applies only when all three sides are equal. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`Triangle::new`](#trianglenew) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `side`: the length of one side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `side` is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It uses the exact formula for an equilateral triangle.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_equilateral_triangle`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** `torsion_equilateral_triangle_u` takes one `Measured` for `side`. The value has the same bits as the plain result, and the result has a `std_dev`. The side must be greater than 0. The call gives the warning `near_limit` on `side` when the side is within 2 standard deviations of 0. It has no corner and no jump: the result is always available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### torsion_rectangle

**In plain words:** Tells you how well a solid rectangular bar resists twisting.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The exact rectangle series uses the longer and shorter sides, so either input order is accepted. The tail sum stops when a term is at most 2^-60 times its stored series constant, or after the odd term numbered 4001; this stopping rule is not a universal relative-error bound. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`Rectangle::new`](#rectanglenew) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `width`: one side; a length. It must be a finite number greater than 0.
- `height`: the other side; a length. It must be a finite number greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** An input is not a finite number greater than 0 (`InvalidInput`), or the result is out of range (`OutOfRange`).

**Method:** It sums an exact series.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_rectangle`. Open gap: series of the Prandtl stress function; no source text was read and the series is not derived here.

**With an uncertainty:** `torsion_rectangle_u` takes one `Measured` for `width` and one for `height`, in that order. The value has the same bits as the plain result, and the result has a `std_dev`. Each must be greater than 0. The call gives the warning `near_limit` when an input is within 2 standard deviations of 0. At `width` equal to `height` the formula has a corner: the result is complete, the warning `near_limit` names `width`, and the larger `std_dev` is given. It has no jump: the result is always available. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### torsion_thin_wall_closed

**In plain words:** Tells you how well a thin closed tube of any shape resists twisting. Use it for a box or a hull that is not round.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The Bredt formula divides four times the enclosed midline area squared by the sum of wall length divided by thickness. The caller must supply a closed thin wall; the code checks positive dimensions but does not verify either assumption. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`torsion_hollow_circle`](#torsion_hollow_circle) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `enclosed_area`: the area inside the wall midline, in unit^2; finite and greater than 0.
- `segments`: a list of `[length, thickness]` pairs for the wall pieces, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `enclosed_area` is not finite and greater than 0, or `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the wall is thin or closed.

**Method:** It uses the Bredt formula: 4 times the area squared, divided by the sum of length over thickness.

**Sources:** derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_thin_wall_closed`.

**With an uncertainty:** This function takes plain numbers only.

### torsion_thin_wall_open_approx

**In plain words:** Gives a close value for how well a thin open section resists twisting. Use it for an angle, a channel or an I shape made of thin strips.

**More detail:** The result is a [Saint-Venant torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) in unit^4 for a separate twist calculation. The open-strip formula adds each strip length times its thickness cubed, then divides by three. This is a thin-wall approximation; the code does not check that the strips are thin. A nonfinite result or a result below the smallest positive normal value of the number type gives `OutOfRange`.

**How it fits:** Compare with [`torsion_thin_wall_closed`](#torsion_thin_wall_closed) for related geometry or another torsion model. Use [`Shape::section`](#shapesection) separately when you also need bending properties.

**Inputs:**
- `segments`: a list of `[length, thickness]` pairs for the strips, in your length unit. The list must not be empty. Each number is finite and greater than 0.

**Result:** The the torsion constant, in unit^4.

**It fails when:** `segments` is empty or holds a bad number (`InvalidInput`), or the result is not finite or is 0 (`OutOfRange`). The library does not check that the strips are thin.

**Method:** It sums length times thickness cubed over all strips, then divides by 3.

**Sources:** textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_thin_wall_open_approx`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.

**With an uncertainty:** This function takes plain numbers only.

## Batch

### polygon_batch

**In plain words:** Computes many polygons that have the same number of corners in one call. Use it when you have thousands of shapes.

**More detail:** The call writes one independent section result or error per outline. The [Green’s theorem](https://en.wikipedia.org/wiki/Green%27s_theorem) edge sums follow the single-polygon calculation in the same order, giving identical result bits. Coordinates group the same corner of all polygons together. A list-size error leaves all output slots untouched.

**How it fits:** Use [`polygon`](#polygon) for a single outline. Read [`batch_kernel`](#batch_kernel) to identify the batch implementation selected for this build.

**Inputs:**
- `x`, `y`: the corner coordinates of all polygons. Corner i of polygon k is at place `i * polygons + k`.
- `polygons`: the number of polygons.
- `out`: a list of `polygons` result slots that the call fills.

**Result:** The call fills `out`. Each slot holds the same `Section` that `polygon` gives, or its error.

**It fails when:** The lists have wrong lengths, or `x.len()` is not a multiple of `polygons` (`BatchError`). Nothing is written then. A slot holds the error of its own polygon.

**Method:** It runs the same steps as `polygon` for each slot, and gives the same bits.

**Sources:** Same method as `polygon`.

**With an uncertainty:** This function takes plain numbers only.

### rectangle_batch

**In plain words:** Computes many solid rectangles in one call.

**More detail:** The call writes one independent section result or error per pair of dimensions. Each rectangle uses the same [second-moment formulas](https://en.wikipedia.org/wiki/Second_moment_of_area) and arithmetic order as the single-shape path, giving identical result bits. A list-size error leaves all output slots untouched.

**How it fits:** Use [`Rectangle::new`](#rectanglenew) and [`Shape::section`](#shapesection) for one rectangle. Read [`batch_kernel`](#batch_kernel) to identify the selected implementation.

**Inputs:**
- `width`, `height`: the sizes of the rectangles, in your length unit.
- `out`: a list of result slots, one for each rectangle.

**Result:** The call fills `out`. Each slot holds the same `Section` that a `Rectangle` gives, or its error.

**It fails when:** `height` or `out` has a different length from `width` (`BatchError`). Nothing is written then. A slot holds the error of its own rectangle.

**Method:** It runs the same steps as `Rectangle`, and gives the same bits.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/batch.md#rectangle_batch`. Open gap: bulk form of `Shape::section` of `Rectangle`; that trait method is not an entry of this register yet; no source text was read.

**With an uncertainty:** This function takes plain numbers only.

### batch_kernel

**In plain words:** Tells you which code path the batch functions use in this build.

**More detail:** The returned text names the batch calculation path compiled into this build. A scalar path processes ordinary values; a [SIMD path](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) groups values into machine instructions. Selection happens at build time, so this call does not measure speed or inspect individual inputs. Without the `simd` feature the name is always `scalar`.

**How it fits:** Use the name when describing how [`polygon_batch`](#polygon_batch) or [`rectangle_batch`](#rectangle_batch) was built. It does not change how you call either function.

**Inputs:**
- None.

**Result:** A text: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`. Without the `simd` feature it is always `scalar`.

**It fails when:** It never fails.

**Method:** It returns the name of the kernel that was chosen at build time.

**Sources:** definition. Method: `docs/methods/batch.md#batch_kernel`.

**With an uncertainty:** This function takes plain numbers only.

## Circular roots and sloping flanges

### Channel::filleted

**In plain words:** Makes a channel with two rounded inside corners.

**More detail:** The result includes rounded material at the inside corners of the [channel](https://en.wikipedia.org/wiki/Structural_channel). Exact circular areas combine with the straight parts through the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem). A zero radius gives the sharp shape with identical bits. Positive radii must satisfy the strict fit limits and leave plastic moduli unavailable.

**How it fits:** Compare with [`Channel::new`](#channelnew) for sharp corners. Call [`Shape::section`](#shapesection) after construction to read the calculated properties.

**Availability:** Rust, C, Go, Java, Python, JavaScript and TypeScript, Perl, MATLAB and Octave, R, Ada, Fortran, COBOL and Excel XLL.

```rust
use ricemath_sections::{channel_tee::Channel, Shape};
let section = Channel::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4).unwrap().section().unwrap();
assert!(section.area > 0.0);
```

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < width - web and 2*r < depth - 2*flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelfilleted`. Open gap: derived in src/fillets.rs, not written out here as a full derivation; no source text was read.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Tee::filleted

**In plain words:** Makes a tee with two rounded corners below the flange.

**More detail:** The result includes rounded material at the inside corners of the [tee](https://en.wikipedia.org/wiki/T-beam). Exact circular areas combine with the straight parts through the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem). A zero radius gives the sharp shape with identical bits. Positive radii must satisfy the strict fit limits and leave plastic moduli unavailable.

**How it fits:** Compare with [`Tee::new`](#teenew) for sharp corners. Call [`Shape::section`](#shapesection) after construction to read the calculated properties.

**Availability:** Rust, C, Go, Java, Python, JavaScript and TypeScript, Perl, MATLAB and Octave, R, Ada, Fortran, COBOL and Excel XLL.

```rust
use ricemath_sections::{channel_tee::Tee, Shape};
let section = Tee::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4).unwrap().section().unwrap();
assert!(section.area > 0.0);
```

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; 2*r < width - web and r < depth - flange thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#teefilleted`. Open gap: derived in src/fillets.rs, not written out here as a full derivation; no source text was read.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Angle::filleted

**In plain words:** Makes an angle with one rounded inside corner.

**More detail:** The result includes rounded material at the inside corners of the [angle](https://en.wikipedia.org/wiki/Structural_steel). Exact circular areas combine with the straight parts through the [parallel-axis theorem](https://en.wikipedia.org/wiki/Parallel_axis_theorem). A zero radius gives the sharp shape with identical bits. Positive radii must satisfy the strict fit limits and leave plastic moduli unavailable.

**How it fits:** Compare with [`Angle::new`](#anglenew) for sharp corners. Call [`Shape::section`](#shapesection) after construction to read the calculated properties.

**Availability:** Rust, C, Go, Java, Python, JavaScript and TypeScript, Perl, MATLAB and Octave, R, Ada, Fortran, COBOL and Excel XLL.

```rust
use ricemath_sections::{angle_z::Angle, Shape};
let section = Angle::filleted(6.0_f64, 10.0, 0.5, 0.4).unwrap().section().unwrap();
assert!(section.area > 0.0);
```

**Inputs:** `leg_x`, `leg_y`, `thickness`, `root_radius`, in that order. All lengths use one unit and must be finite and positive, except the radius may be zero. The radius is finite and nonnegative; r < leg_x - thickness and r < leg_y - thickness. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Radius zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

**It fails when:** Base dimensions are invalid, then when root_radius is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact circular areas and the parallel-axis rule. No table of shapes is used.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#anglefilleted`. Open gap: derived in src/fillets.rs, not written out as a full derivation in this method file; no source text was read.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### IShape::symmetric_tapered

**In plain words:** Makes a symmetric I shape with flanges that thicken toward the web.

**More detail:** The result stores flanges whose thickness grows linearly toward the web. The section step integrates the straight outline with [Green’s theorem](https://en.wikipedia.org/wiki/Green%27s_theorem). Zero slope gives the sharp shape with identical bits. Positive slope must leave a gap between the flanges at the web and leaves plastic moduli unavailable.

**How it fits:** Use [`IShape::symmetric`](#ishapesymmetric) for constant flange thickness. Call [`Shape::section`](#shapesection) to measure the tapered shape.

**Availability:** Rust, C, Go, Java, Python, JavaScript and TypeScript, Perl, MATLAB and Octave, R, Ada, Fortran, COBOL and Excel XLL.

```rust
use ricemath_sections::{i_shape::IShape, Shape};
let section = IShape::symmetric_tapered(10.0_f64, 6.0, 1.0, 0.5, 0.1).unwrap().section().unwrap();
assert!(section.area > 0.0);
```

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapesymmetric_tapered`. Open gap: derived in src/tapered.rs, not written out here as a full derivation; no source text was read.

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.

### Channel::tapered

**In plain words:** Makes a channel with flanges that thicken toward the web.

**More detail:** The result stores flanges whose thickness grows linearly toward the web. The section step integrates the straight outline with [Green’s theorem](https://en.wikipedia.org/wiki/Green%27s_theorem). Zero slope gives the sharp shape with identical bits. Positive slope must leave a gap between the flanges at the web and leaves plastic moduli unavailable.

**How it fits:** Use [`Channel::new`](#channelnew) for constant flange thickness. Call [`Shape::section`](#shapesection) to measure the tapered shape.

**Availability:** Rust, C, Go, Java, Python, JavaScript and TypeScript, Perl, MATLAB and Octave, R, Ada, Fortran, COBOL and Excel XLL.

```rust
use ricemath_sections::{channel_tee::Channel, Shape};
let section = Channel::tapered(10.0_f64, 6.0, 1.0, 0.5, 0.1).unwrap().section().unwrap();
assert!(section.area > 0.0);
```

**Inputs:** `depth`, `flange_width`, `flange_thickness`, `web_thickness`, `slope`, in that order. All lengths use one unit and must be finite and positive. The slope is finite, nonnegative and dimensionless. Flange thickness is measured at the free edge. At inward distance x, thickness is flange_thickness + slope*x; twice the thickness at the web must be less than depth. Base thicknesses must fit inside the depth and widths as for the sharp constructor.

**Result:** A shape on which you call `Shape::section`. The origin is the lower left corner. Area uses unit^2, moments unit^4, elastic moduli unit^3. Slope zero gives the sharp shape, with the same bits and plastic moduli. For a positive value the plastic moduli are `None`.

**It fails when:** Base dimensions are invalid, then when slope is invalid or reaches its strict fit limit (`InvalidInput`). A result outside the float range gives `OutOfRange` at construction.

**Method:** Exact straight outline integrated by the polygon method. No table of shapes is used.

**Sources:** algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channeltapered`. Open gap: derived in src/tapered.rs, not written out here as a full derivation; no source text was read.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**With an uncertainty:** This function is in the scope of numbers with an uncertainty, but this release has no uncertain form for it: call it with plain numbers. It gives no `near_limit` warning and has no corner or jump with an unavailable output.


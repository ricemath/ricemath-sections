# Find a guide to section properties and torsion constants

Find Rust functions for area (L²), centroid (L), moment of inertia (L⁴), section modulus (L³), principal axes (radians) and St. Venant torsion constant J (L⁴). Use one length unit L for all inputs.

## What you can compute

These guides follow the task groups in the [README](../../README.md#what-you-can-calculate).

- [Area, centroid and moment of inertia of standard shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md): Choose a shape constructor and call `section()` for centroidal properties of solid and hollow sections.
- [Elastic and plastic section modulus](section-modulus-and-plastic-section-modulus.md): Read elastic and plastic moduli from `Section`, or find a polygon's equal-area axes with `polygon_plastic`.
- [Moment of inertia of polygons and composite sections](moment-of-inertia-of-polygons-and-composite-sections.md): Use Green's theorem for an outline and `Composite` for holes or parts weighted by a modular ratio.
- [Principal axes and the parallel-axis theorem](principal-axes-and-parallel-axis-theorem.md): Use `shift`, `rotate` and `principal` to move axes, turn axes and find principal second moments.
- [St. Venant torsion constant](st-venant-torsion-constant.md): Choose a closed form, the rectangle series or Bredt's thin-wall formula for torsion constant J.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a measured value and its standard deviation, and read the standard deviation of the result. Plain calls do not change.

## Which function do I need?

All functions and types in this map are available at the crate root. Import `Shape` to call `section()` on a standard shape.

| Question or search term | Function or result | Guide |
| --- | --- | --- |
| What are the area, centroid and area moment of inertia of a rectangle, circle or ellipse? | `Rectangle`, `Circle`, `Ellipse`; `section()` | [Standard shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md) |
| How do I compute a pipe, circular tube, box section or elliptical tube? | `HollowCircle`, `HollowRectangle`, `HollowEllipse`; `section()` | [Hollow and solid shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md) |
| How do I compute an I beam, C channel, T section, L angle or Z section? | `IShape`, `Channel`, `Tee`, `Angle`, `ZShape`; `section()` | [Standard beam sections](area-centroid-and-moment-of-inertia-of-standard-shapes.md) |
| How do I compute a triangle, trapezoid, regular polygon, sector, segment or semicircle? | `Triangle`, `Trapezoid`, `RegularPolygon`, `CircularSector`, `CircularSegment`, `Semicircle` | [Standard shapes](area-centroid-and-moment-of-inertia-of-standard-shapes.md) |
| Where are the radius of gyration and polar second moment of area? | `Section.rx`, `ry`, `r1`, `r2`, `polar` | [Shape properties](area-centroid-and-moment-of-inertia-of-standard-shapes.md) |
| How do I find elastic section modulus, S, Z or W? | `Section.zx_top`, `zx_bottom`, `zy_left`, `zy_right` | [Elastic section modulus](section-modulus-and-plastic-section-modulus.md) |
| How do I find plastic section modulus or the plastic neutral axis (PNA)? | `Section.zpx`, `zpy`; `polygon_plastic` for polygon moduli and equal-area axes | [Plastic section modulus](section-modulus-and-plastic-section-modulus.md) |
| How do I compute second moments and product of inertia from vertices with Green's theorem? | `polygon` | [Polygon moments](moment-of-inertia-of-polygons-and-composite-sections.md) |
| How do I subtract a hole or combine sections with a modular ratio? | `Composite::new`, `add`, `section` | [Composite and transformed sections](moment-of-inertia-of-polygons-and-composite-sections.md) |
| How do I apply the parallel-axis theorem or move moments to a new origin? | `shift` | [Shift moments](principal-axes-and-parallel-axis-theorem.md) |
| How do I turn axes or find principal moments and their angle using Mohr's circle relations? | `rotate`, `principal`; `Section.i1`, `i2`, `theta` | [Principal axes](principal-axes-and-parallel-axis-theorem.md) |
| How do I find Saint-Venant (St. Venant) torsion constant J for a solid or hollow circle? | `torsion_circle`, `torsion_hollow_circle` | [Torsion constants](st-venant-torsion-constant.md) |
| How do I find torsion constant J for an ellipse, equilateral triangle or rectangle? | `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle` | [Closed forms and rectangle series](st-venant-torsion-constant.md) |
| How do I use Bredt's formula for a thin closed tube or approximate a thin open section? | `torsion_thin_wall_closed`, `torsion_thin_wall_open_approx` | [Thin-wall torsion](st-venant-torsion-constant.md) |
| How do I use a measured value with a standard deviation, and get a standard deviation of J, Ixx or another result? | `torsion_circle_u`, `torsion_hollow_circle_u`, `torsion_ellipse_u`, `torsion_equilateral_triangle_u`, `torsion_rectangle_u`, `shift_u`, `rotate_u`; `Measured` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

The symbols S, Z and W vary between textbooks; use the field definitions in the modulus guide. `Section.polar` is `ixx + iyy`. Use the torsion functions for J.

## Check inputs, errors and validation

Each task guide gives input units, valid ranges, error handling, a runnable example and validation limits. See the [README error table](../../README.md#handle-invalid-dimensions-and-other-errors) for error variants and the [function index](../../README.md#function-index) for signatures and inputs.

The [validation report](../validation-report.json) records fixture error-to-tolerance ratios. The [validation guide](../validation/README.md) explains the independent reference routes and property checks. These are geometry calculations; they do not include a shape database or design code checks.

# Rust root fillets and tapered flanges

The earlier X41 inventory deferred these additions. SECTIONS-FILLETS-TAPERS-RS
now implements the following new constructors; every existing constructor keeps
its original implementation and results.

```text
Channel::filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) -> Result<impl Shape<T>, Error>
Tee::filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) -> Result<impl Shape<T>, Error>
Angle::filleted(leg_x: T, leg_y: T, thickness: T, root_radius: T) -> Result<impl Shape<T>, Error>
IShape::symmetric_tapered(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, slope: T) -> Result<impl Shape<T>, Error>
Channel::tapered(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, slope: T) -> Result<impl Shape<T>, Error>
```

All five support f32 and f64, no_std, no allocation, one caller length unit.
The returned opaque value implements Shape and stores checked properties. Input
or result range errors occur during construction. Shape::section returns the
stored Section. Bindings can expose these Section fields without reproducing
geometry. No other language API changes in this task.

A root radius may be zero; that returns the existing sharp section bit for bit.
Positive roots add exact square-minus-quarter-disc areas. The channel has two
roots on its right-facing web, the tee has two roots below its top flange, and
the angle has one root. Radii must fit strictly in both adjacent clear runs;
the channel's two roots may not meet. Derivation: src/fillets.rs, source method
square-minus-quarter-disc moments, read: none, locator: missing.

Tapered flange thickness is measured at the free flange edge, in the y direction.
At inward horizontal distance x it is flange_thickness + slope*x. Slope is
finite, nonnegative and dimensionless; zero returns the sharp section bit for
bit. The root thickness must be strictly below half the depth. The I shape has
four equal overhangs (flange_width-web_thickness)/2; the channel has two of
length flange_width-web_thickness. Derivation: src/tapered.rs, linear strips and
Green boundary integrals, read: none, locator: missing.

Validation uses tools/oracle/gen_fillets.py and gen_tapered.py (mpmath, 60 digits).
Area-strip integrals and independently constructed whole-boundary integrals must
agree below 1e-40 before writing tests/data/fillets.tsv and tapered.tsv. Both
float input roundings are generated. tests/fillets.rs and tests/tapered.rs replay
references, dimensional powers, principal/elastic identities, limits and errors.
The original tests/fixtures files and their generators remain unchanged.

Left out: plastic moduli for positive roots or slope, because equal-area cuts
through curved or tapered pieces need a separate validated solver. Both fields
are None; zero keeps the sharp plastic fields. Combined taper and fillets,
unequal tapered I flanges, tapered tees, toe rounding, torsion, shear-centre and
warping models for the new shapes are outside these five constructors. Go, Ada, WebAssembly/JavaScript and the Excel add-in now expose all five
constructors in native result records. Ada omits plastic moduli even at zero
because it has no existing sharp constructors to delegate to. Other language
bindings remain for their assigned follow-on tasks. The pre-existing
IShape::symmetric_filleted and HollowRectangle::rounded remain unchanged.

Language status: all five functions are available through C, Java, Python (ctypes and pyo3), Perl, MATLAB or Octave, R, Fortran, COBOL and the Excel XLL. R uses double precision; the other bindings expose f64 and f32. Each binding replays the generated reference data in place.

## Language status, 2026-12-23

Go has the four FEM functions (`ShearAreasCowper`, `ShearAreasPilkey`, `ShearCentreTrefftz`, `WarpingConstantFem`) and both shape constructors. Ada has the four FEM functions, `Hollow_Rectangle_Rounded` and `IShape_Symmetric_Filleted`. Ada gives no plastic moduli for these two shapes.

R now has `hollow_rectangle_rounded` and `i_shape_symmetric_filleted` (r/).

Fortran and COBOL also expose HollowRectangle::rounded and IShape::symmetric_filleted (`rm_sections_hollow_rectangle_rounded`, `rm_sections_i_shape_symmetric_filleted`, double and `_f32`). Each replays tests/data/rounded_tube.tsv and tests/data/i_fillet.tsv in place.

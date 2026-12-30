# Release notes

This file lists what is new in each release, for a user of the library. Dates use the form year-month-day.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Fortran: the page has a section `## Example` with one complete program that prints three results and shows how an error is read, with its output and the command that compiles and runs it. `tools/check_fortran_example.py` compiles that program, runs it and compares its output with the page in the gate. Plain calls do not change.
- Pages: Kotlin, PHP, Swift and Visual Basic each have a page that says the package is in preparation and names the page to use now. The Languages line links to them.

- R: the uncertain example of the R page defines the `measured` number it uses, so it runs when copied into a new R session. A test runs the examples of the R page in order and checks the output that the page shows. Plain calls do not change.
- C library: the shared library names itself (`libricemath_sections_capi.so` on Linux, `@rpath/libricemath_sections_capi.dylib` on macOS), not the build folder, so a program linked with it starts on another computer.
- Package (contributors): the source package is built by `tools/python/build_sdist.sh`, in the gate and in the release workflow. It moves the licence copies out of `python/` for the build and puts them back, so `maturin sdist` no longer stops with "was already added".
- Package (contributors): the gate and the platform run test the unpacked crate package as a user gets it; tests that read repository files stay out of the package and run in the gate.
- Rust API change (for release 0.2.0): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable`, `Field` and `Fraction` in `ricemath_sections::uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value goes into any ricemath library. `Measured::new` gives the shared `UncertainError`; `From` turns it into the `UncertainError` of this library. `WarningKind` gains the variant `OutsideCalibration`. No result, warning or error text changes.
- CI: the GitHub gate runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests, not for each task branch push.
- Gate (contributors): the Ada build, uncertain checks and AUnit tests fail when `gprbuild` is missing; the AUnit tests also fail when AUnit is missing. The AUnit reporter prints its test count, and its exit status is preserved. The Ada coding rules check (`gnatcheck`) runs when its folder `$HOME/.local/opt/gnatcheck/gate-bin` exists, and a finding is an error. The rules file has four rules, with the cyclomatic limit of 20. No library result changes.
- Excel XLL: the nine plain shape functions `rectangle`, `circle`, `ellipse`, `hollow_circle`, `channel`, `i_shape_symmetric`, `z_shape`, `angle` and `triangle` (and their `_F32` forms) are in the add-in. They have no `_U` form, because the C library has none.
- Excel XLL: the functions `angle_equal`, `composite`, `hollow_ellipse`, `regular_polygon` and `trapezoid` (and their `_F32` forms) are in the add-in. They have no `_U` form, because the C library has none.
- Fortran: `rm_sections_principal_u` takes numbers with an uncertainty and gives `i1`, `i2` and `theta` with their gradients and notes. A coverage test checks that each function of the C header is in `fortran/`. The plain `rm_sections_principal` does not change.
- Go, Excel (Office.js) and JavaScript: the principal moments with an uncertainty and the angle_equal function are offered where the C library has them. Ada offers 18 shape functions in `Formed` (`Rectangle`, `Circle`, `Hollow_Circle`, `Hollow_Rectangle`, `Ellipse`, `Hollow_Ellipse`, `Triangle`, `Trapezoid`, `Regular_Polygon`, `IShape`, `IShape_Symmetric`, `Channel`, `Tee`, `Angle`, `Z_Shape`, `Circular_Sector`, `Circular_Segment`, `Semicircle`). The coverage test has no pending list. `composite` stays out of Ada.
- Python: the release workflow builds a source package (not on PyPI yet) for systems without a wheel, and wheels for free-threaded Python 3.14t.
- C library: new archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives stay baseline, and the level archives give the same result bits.
- C# and .NET: the torsion methods of solid shapes, `Shift` and `Rotate` also accept `Measured` numbers (value and standard deviation) under the same names and return the value, the standard deviation, the gradient and the warnings. `...Propagate` methods take spans and a correlation matrix. The plain methods do not change.
- Guide: new page "Use numbers with an uncertainty" with a plain call and an uncertain call side by side, warnings, linked inputs and the limits of the method. README, Java and Go pages have a section of their own, and each function in `docs/pages/functions.md` has a line on its uncertain form. Plain calls do not change.
- C# and .NET: the NuGet package `RiceMath.Sections` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64 (not win-arm64), so one package is enough.
- Ada: `Ricemath_Sections.Uncertain.Principal` takes numbers with an uncertainty (`Measured`) and gives `I1`, `I2` and `Theta` with their gradients and notes. The plain `Principal` does not change. Go (`PrincipalU`), WebAssembly/JavaScript and Excel already had this form under their own names; `angle_equal` is in Go (`NewAngleEqual`), Ada, Excel and WebAssembly.
- Ada, Fortran and COBOL: optional numbers with an uncertainty. Ada has `Ricemath_Sections.Uncertain` (overloads with `Measured`), Fortran has a generic interface with the name of each plain procedure, COBOL has the copybook `rm-uncertain.cpy` (entries end in `-U`). The plain calls do not change.
- Go: functions with the ending `U` and `Propagate` for the torsion functions, `Shift` and `Rotate` take numbers with an uncertainty (`Measured`). The plain functions do not change.
- C library: optional header `ricemath_sections_uncertain.h` with `rm_sections_<name>_u`, `_f32_u` and `_propagate` for the torsion functions, `shift` and `rotate`. The plain header does not change.
- Python and R: the torsion functions, `shift` and `rotate` also accept numbers with an uncertainty (Python: any object with `nominal` and `std_dev`; R: the S3 class `uncertain`) under the same names. Plain calls do not change. Python adds `NearLimitWarning` and `UncertainMoments`.
- JavaScript, Perl and MATLAB: the torsion functions, `shift` and `rotate` accept `{ value, stdDev }` records (Perl `{ value, std_dev }` hashes, MATLAB structs with `value` and `std_dev`) under the same name. Plain calls do not change.
- R: add `hollow_rectangle_rounded` and `i_shape_symmetric_filleted`.
- Go, Ada, WebAssembly/JavaScript and Excel: add channel, tee and angle root fillets, and symmetric I and channel tapered flanges.
- Ada: add `Hollow_Rectangle_Rounded` and `IShape_Symmetric_Filleted`. Go already has all of its functions, under their Go names.
- C library and language bindings: exports and methods for channel, tee and angle root fillets and symmetric I and channel tapered flanges (`rm_sections_channel_filleted`, `rm_sections_tee_filleted`, `rm_sections_angle_filleted`, `rm_sections_i_shape_symmetric_tapered`, `rm_sections_channel_tapered`, each with an `_f32` form).
- Rust additions: channel, tee and angle root fillets, and symmetric I and channel tapered flanges; existing constructors keep their results.

- Fortran and COBOL: add `hollow_rectangle_rounded` and `i_shape_symmetric_filleted`, in double and single precision.

- Perl: add finite-element torsion, warping, Trefftz shear centre and Pilkey/Cowper shear areas, in double and single precision.

## Rust 0.1.2 and Python 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 - 2026-12-11

- The Python package is `pyrmathsections` on PyPI. The module has the same name.
- It gives every shape, the polygon functions, the composite section and the torsion constants of the Rust library.

## JavaScript 0.1.1 - 2026-12-11

- The JavaScript and TypeScript package is `@ricemath/sections` on npm. It runs the library as a WebAssembly module.
- The results have the same bits as the Rust build on the same inputs.

## Rust 0.1.1 - 2026-12-08

- Each function now says which number type it uses for its work. Closed-form shapes compute in your type (`f32` or `f64`), not in `f64`.
- Better text in the documentation of the functions and in the README.
- No change to the names or the inputs of the functions.

## Rust 0.1.0 - 2026-12-08

First release of the crate `ricemath-sections` on crates.io.

- Types: the sealed `Float` trait (f32 and f64), `Error`, the result types `Section` and `Plastic`, and the trait `Shape`.
- Transform rules: `shift` (parallel-axis rule), `rotate` and `principal`.
- Shapes: `Rectangle`, `Circle`, `HollowCircle`, `HollowRectangle`, `Ellipse`, `HollowEllipse`, `Triangle`, `Trapezoid`, `RegularPolygon`, `CircularSector`, `Semicircle`, `CircularSegment`, `IShape`, `Channel`, `Tee`, `Angle` and `ZShape`.
- Polygon sections: `polygon` (Green's theorem) and `polygon_plastic` (plastic moduli and equal-area axes).
- Composite sections: the accumulator `Composite`.
- Thin-wall results: the shear centre of `Angle`, `ZShape`, `Channel`, `Tee` and `IShape`, and the warping constant of `ZShape`, `Channel` and `IShape`.
- Batch functions `polygon_batch` and `rectangle_batch`. The SIMD kernels need the opt-in `simd` feature. The default build forbids unsafe code and uses scalar kernels.
- Torsion constants: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle`, `torsion_thin_wall_closed` and `torsion_thin_wall_open_approx`.
- Every function is checked against high-precision reference values, and a validation report in `docs/validation-report.json` lists the results.

## Python enum compatibility

- I can pass either a `ShapeKind` member or its integer value to composite geometry in both Python bindings.

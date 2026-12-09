# MATLAB and Octave

## Status

The MATLAB/Octave functions are not published. They call the C library through one MEX
gateway and add no geometry formulas. Results describe geometry only: use one length unit
throughout; area is in L², section moduli in L³, moments and torsion constants in L⁴,
and angles in radians. There is no shape database, material data or design code check.

## Build with Octave

From the repository root, with Rust, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sections-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sections_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sections_mex.mex
```

Use absolute paths so Octave can temporarily change directory during package operations:

```matlab
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
out_dir = tempname();
tarball = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_sections_mex.mex'));
pkg('install', '-local', tarball);
pkg('load', 'ricemath-sections');
r = ricemath.sections.rectangle(3, 2);
```

`build_pkg(out_dir, mex_file)` stages the wrappers, gateway, generated INDEX, DESCRIPTION
and both licences under `out_dir`, then writes `ricemath-sections-0.1.1.tar.gz` there.
It never writes into the source tree; choose an output directory outside the checkout.
The archive contains the compiled MEX file and is specific to its Octave ABI and platform.
After installation, only the installed package is needed; use `pkg unload ricemath-sections`
and `pkg uninstall ricemath-sections` to remove it.

## Build with MATLAB

Build the C static library with the cargo command above. On Linux, in MATLAB from the root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sections_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sections_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
```

Use the corresponding static library and linker options on other platforms. MATLAB is
not run by the gate: no MATLAB licence is available to that check. MATLAB `checkcode`
is an owner step (D54). Octave package installation is separate from MATLAB's path setup.

## API

All calls use the namespace `ricemath.sections`. The table gives each double C export;
the corresponding single export ends in `_f32` (except `version`). C output and detail
pointers are managed by the gateway. See [the C API](c-api.md) for input constraints,
shape codes and diagnostics. The wrappers' `help` text also lists arguments and results.

| Function | C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|---|
| `angle` | `rm_sections_angle` | `ricemath.sections.angle(leg_x, leg_y, thickness)` | leg_x, leg_y, thickness | Section (fields below) |
| `angle_equal` | `rm_sections_angle_equal` | `ricemath.sections.angle_equal(leg, thickness)` | leg, thickness | Section (fields below) |
| `channel` | `rm_sections_channel` | `ricemath.sections.channel(depth, flange_width, flange_thickness, web_thickness)` | depth, flange_width, flange_thickness, web_thickness | Section (fields below) |
| `circle` | `rm_sections_circle` | `ricemath.sections.circle(diameter)` | diameter | Section (fields below) |
| `circular_sector` | `rm_sections_circular_sector` | `ricemath.sections.circular_sector(radius, half_angle)` | radius, half_angle | Section (fields below) |
| `circular_segment` | `rm_sections_circular_segment` | `ricemath.sections.circular_segment(radius, half_angle)` | radius, half_angle | Section (fields below) |
| `composite` | `rm_sections_composite` | `ricemath.sections.composite(parts)` | parts | Section (fields below) |
| `ellipse` | `rm_sections_ellipse` | `ricemath.sections.ellipse(width, height)` | width, height | Section (fields below) |
| `hollow_circle` | `rm_sections_hollow_circle` | `ricemath.sections.hollow_circle(diameter, thickness)` | diameter, thickness | Section (fields below) |
| `hollow_ellipse` | `rm_sections_hollow_ellipse` | `ricemath.sections.hollow_ellipse(width, height, inner_width, inner_height)` | width, height, inner_width, inner_height | Section (fields below) |
| `hollow_rectangle` | `rm_sections_hollow_rectangle` | `ricemath.sections.hollow_rectangle(width, height, thickness)` | width, height, thickness | Section (fields below) |
| `i_shape` | `rm_sections_i_shape` | `ricemath.sections.i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)` | depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness | Section (fields below) |
| `i_shape_symmetric` | `rm_sections_i_shape_symmetric` | `ricemath.sections.i_shape_symmetric(depth, flange_width, flange_thickness, web_thickness)` | depth, flange_width, flange_thickness, web_thickness | Section (fields below) |
| `polygon` | `rm_sections_polygon` | `ricemath.sections.polygon(xy)` | xy | Section (fields below) |
| `polygon_plastic` | `rm_sections_polygon_plastic` | `ricemath.sections.polygon_plastic(xy)` | xy | `zpx, zpy, x_pna, y_pna` |
| `principal` | `rm_sections_principal` | `ricemath.sections.principal(ixx, iyy, ixy)` | ixx, iyy, ixy | `i1, i2, theta` |
| `rectangle` | `rm_sections_rectangle` | `ricemath.sections.rectangle(width, height)` | width, height | Section (fields below) |
| `regular_polygon` | `rm_sections_regular_polygon` | `ricemath.sections.regular_polygon(sides, circumradius)` | sides, circumradius | Section (fields below) |
| `rotate` | `rm_sections_rotate` | `ricemath.sections.rotate(ixx, iyy, ixy, angle)` | ixx, iyy, ixy, angle | `ixx, iyy, ixy` |
| `semicircle` | `rm_sections_semicircle` | `ricemath.sections.semicircle(diameter)` | diameter | Section (fields below) |
| `shift` | `rm_sections_shift` | `ricemath.sections.shift(ixx, iyy, ixy, area, dx, dy)` | ixx, iyy, ixy, area, dx, dy | `ixx, iyy, ixy` |
| `tee` | `rm_sections_tee` | `ricemath.sections.tee(depth, flange_width, flange_thickness, web_thickness)` | depth, flange_width, flange_thickness, web_thickness | Section (fields below) |
| `torsion_circle` | `rm_sections_torsion_circle` | `ricemath.sections.torsion_circle(diameter)` | diameter | scalar torsion constant |
| `torsion_ellipse` | `rm_sections_torsion_ellipse` | `ricemath.sections.torsion_ellipse(width, height)` | width, height | scalar torsion constant |
| `torsion_equilateral_triangle` | `rm_sections_torsion_equilateral_triangle` | `ricemath.sections.torsion_equilateral_triangle(side)` | side | scalar torsion constant |
| `torsion_hollow_circle` | `rm_sections_torsion_hollow_circle` | `ricemath.sections.torsion_hollow_circle(diameter, thickness)` | diameter, thickness | scalar torsion constant |
| `torsion_rectangle` | `rm_sections_torsion_rectangle` | `ricemath.sections.torsion_rectangle(width, height)` | width, height | scalar torsion constant |
| `torsion_thin_wall_closed` | `rm_sections_torsion_thin_wall_closed` | `ricemath.sections.torsion_thin_wall_closed(enclosed_area, segments)` | enclosed_area, segments | scalar torsion constant |
| `torsion_thin_wall_open_approx` | `rm_sections_torsion_thin_wall_open_approx` | `ricemath.sections.torsion_thin_wall_open_approx(segments)` | segments | scalar torsion constant |
| `trapezoid` | `rm_sections_trapezoid` | `ricemath.sections.trapezoid(bottom_width, top_width, height)` | bottom_width, top_width, height | Section (fields below) |
| `triangle` | `rm_sections_triangle` | `ricemath.sections.triangle(base, height, apex_offset)` | base, height, apex_offset | Section (fields below) |
| `version` | `rm_sections_version` | `ricemath.sections.version()` | none | version text |
| `z_shape` | `rm_sections_z_shape` | `ricemath.sections.z_shape(depth, flange_width, flange_thickness, web_thickness)` | depth, flange_width, flange_thickness, web_thickness | Section (fields below) |

Section fields: `area`, `cx`, `cy`, `ixx`, `iyy`, `ixy`, `polar`, `i1`, `i2`,
`theta`, `rx`, `ry`, `r1`, `r2`, `c_left`, `c_right`, `c_bottom`, `c_top`,
`zx_bottom`, `zx_top`, `zy_left`, `zy_right`, `zpx`, `zpy`.
An unavailable plastic modulus is NaN. Standard shape origins are the lower-left corner
of the bounding box; polygons and composites retain the caller's frame.

Scalar functions accept real numeric arrays of the same shape, with scalar broadcasting;
each output field keeps that shape. Any single input selects f32 for all numeric arguments
and returns single fields; otherwise inputs convert to double and select f64. Sparse,
complex and mismatched arrays are rejected. `version()` returns character text.

`polygon` and `polygon_plastic` take a real row or column vector
`[x1 y1 x2 y2 ...]`; no closing duplicate vertex is needed. Thin-wall segments are
`[length1 thickness1 length2 thickness2 ...]`. These calls return scalar results.
`composite` takes a row or column vector of packed parts, 11 values per part:
`[shape params(1:6) dx dy angle weight]`. Unused parameters are zero; codes and
parameter order follow `capi/include/ricemath_sections.h`. A negative weight makes a hole.

With one output, `out = ricemath.sections.rectangle(w, h)` throws on error.
With two outputs, `[out, err] = ricemath.sections.rectangle(w, h)` returns `out = []`
on error and `err = []` on success. No partial array result escapes on failure.
Identifiers have the form `ricemath:sections:<kind_name>`, including `invalid_input`,
`too_few_vertices`, `zero_area` and `out_of_range`.

The error struct includes `status`, `code`, `kind`, `kind_name`, `set` and `message`.
`field` and `reason` appear when supplied. Optional details `expected`, `found`, `index`,
`expected_value` and `found_value` appear only when their bits in `set` are present.
`argument`, when present, is the zero-based argument index encoded by the C error code.
The C caller-owned detail struct is local to each gateway call; there is no stored error state.

## Bits

The gateway copies f64 and f32 results from the C library, which calls the Rust core.
Transcendental math uses libm through the core's Float trait. The replay checks equal
IEEE bits against results from the Rust fixture runner in both precisions, as well as
error codes and detail fields. Printed `%.12g` values in this example are decimal
presentation, not a substitute for that bit comparison.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the root. Its MATLAB steps check generated files
with `python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT `mh_style`, `mh_lint`
and `mh_metric --ci`, lint the gateway C with GCC and available clang-tidy/cppcheck,
build the MEX gateway, and run every `matlab/tests/test_*.m` through `run_tests.m`.
The fixture runner supplies the reference results used by the replay.

MATLAB lint exceptions must give a reason using
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Generated wrappers have their generated configuration.
The script name rule is set in `matlab/miss_hit.cfg`.

`test_docs.m` checks every listed function, the script text and each output line below;
a changed output line reports its line number. `test_pkg.m` builds and installs into a
temporary prefix and package list, loads the installed functions, calls a rectangle,
uninstalls the package and removes temporary files with `onCleanup`. These Octave
tests take under one minute; MATLAB `checkcode` remains the owner step above.

## Example

The checked script is `matlab/examples/example.m`:

```matlab
% EXAMPLE Typical calls of ricemath.sections, with fixed output text.
%
% Run it with the folders matlab/src, matlab/generated and the MEX file on the path.
%
% Copyright (c) 2026 Kevin J. Rice

r = ricemath.sections.rectangle(3, 2);
fprintf('rectangle area %.12g ixx %.12g\n', r.area, r.ixx);

c = ricemath.sections.circle(2);
fprintf('circle area %.12g ixx %.12g\n', c.area, c.ixx);

fprintf('torsion_circle %.12g\n', ricemath.sections.torsion_circle(2));

p = ricemath.sections.principal(4, 2, 1);
fprintf('principal i1 %.12g i2 %.12g theta %.12g\n', p.i1, p.i2, p.theta);

fprintf('version %s\n', ricemath.sections.version());

[bad, err] = ricemath.sections.rectangle(0, 2);
fprintf('error empty %d kind %s code %d field %s\n', isempty(bad), err.kind_name, err.code, ...
        err.field);
fprintf('message %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
rectangle area 6 ixx 2
circle area 3.14159265359 ixx 0.785398163397
torsion_circle 1.57079632679
principal i1 4.41421356237 i2 1.58578643763 theta -0.392699081699
version 0.1.1
error empty 1 kind invalid_input code 257 field width
message invalid input width: must be finite and greater than 0
```

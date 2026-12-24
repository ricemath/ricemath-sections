# Root fillets and tapered flanges

Use `ricemath_sections` and `iso_c_binding`. All five functions below have double and `_f32` forms.

## channel_filleted

`status = rm_sections_channel_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.25_c_double return area 16.02682523 and status zero.

## tee_filleted

`status = rm_sections_tee_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.25_c_double return area 10.52682523 and status zero.

## angle_filleted

`status = rm_sections_angle_filleted(leg_x, leg_y, thickness, root_radius, out, detail)`

Inputs: leg_x leg_y thickness root_radius. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 6.0_c_double, 10.0_c_double, 1.0_c_double, 0.25_c_double return area 15.01341261 and status zero.

## i_shape_symmetric_tapered

`status = rm_sections_i_shape_symmetric_tapered(depth, flange_width, flange_thickness, web_thickness, slope, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness slope. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.1_c_double return area 17.5125 and status zero.

## channel_tapered

`status = rm_sections_channel_tapered(depth, flange_width, flange_thickness, web_thickness, slope, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness slope. Use one length unit for all dimensions. Radius may be zero. Slope is dimensionless and may be zero. Tapered flange thickness is measured at the free edge. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians. Positive radius or slope has no plastic moduli; zero gives the sharp section.

Errors: Dimensions must be finite and positive. Radius or slope must be finite and nonnegative. Roots must fit strictly within both adjacent clear runs; channel roots must not meet. Tapered root thickness must be below half the depth. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.1_c_double return area 19.025 and status zero.

## hollow_rectangle_rounded

`status = rm_sections_hollow_rectangle_rounded(width, height, thickness, outer_radius, out, detail)`

Inputs: width height thickness outer_radius. Use one length unit for all dimensions. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

Errors: Dimensions must be finite and positive. The outer radius must be greater than the wall thickness and less than half the width and half the height. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 4.0_c_double, 6.0_c_double, 1.0_c_double, 1.5_c_double return area 14.28318531 and status zero.

## i_shape_symmetric_filleted

`status = rm_sections_i_shape_symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius, out, detail)`

Inputs: depth flange_width flange_thickness web_thickness root_radius. Use one length unit for all dimensions. `out` is `rm_sections_section`; `detail` is optional. The `_f32` form takes `real(c_float)` inputs and an `rm_sections_section_f32` output. The 24 section properties: area in L², centroid and distances in L, moments in L⁴, moduli in L³, and angles in radians.

Errors: Dimensions must be finite and positive. The radius must be finite and nonnegative, and the corners must fit within the flange and web. Results must fit the number range. Status zero means success; otherwise output is unchanged.

Example: arguments 10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, 0.75_c_double return area 16.48285413 and status zero.

## Uncertainty (optional)

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a full example.

This section is for a caller who has a measured number with a standard deviation. Plain calls do not change.

Plain call and uncertain call side by side:

```fortran
st = rm_sections_torsion_rectangle(6.0_c_double, 4.0_c_double, j)
st = rm_sections_torsion_rectangle(measured(6.0_c_double, 0.1_c_double), &
                                   measured(4.0_c_double, 0.1_c_double), out)
```

The name is the same: the plain procedure is a specific procedure of the generic. `out` is a `measured_out` with `value`, `std_dev`, `note` and `grad`. The optional argument `corr` takes the correlation matrix.

How to read the note: status 0 does not mean `out%note` is 0. `rm_note_kind(out%note)` is `RM_NOTE_NEAR_LIMIT` when an input is within 2 standard deviations of its limit; this is not an error, and `rm_note_input` gives the position of the input (from 0). `rm_note_text(out%note)` gives the text. A std_dev that is negative, infinite or NaN gives an error that names std_dev.

Plain calls do not change.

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

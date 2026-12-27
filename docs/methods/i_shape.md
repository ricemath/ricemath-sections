# Methods of the functions of `i_shape`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## IShape::new

Checks the six dimensions (depth, top width and thickness, bottom width and thickness, web thickness: finite, greater than 0, web thinner than both flanges, `top_thickness + bottom_thickness < depth`). The I is three rectangles on one vertical centreline: bottom flange, web, top flange.

## IShape::symmetric

Same as `IShape::new` with one flange width and one flange thickness for both flanges.

## IShape::symmetric_filleted

Checks the symmetric shape first, then finite `r > 0`, `2r < d - 2tf` and `2r < bf - tw` (else `InvalidInput` named `root_radius`). Four circular root fillets join the web and the inner flange faces; they change no bounding box.

## IShape accessors

`root_radius`, `depth`, `top_width`, `top_thickness`, `bottom_width`, `bottom_thickness` and `web_thickness` return the stored checked inputs.

## IShape::shear_centre_y

Thin-wall midlines: `h = d - tt/2 - tb/2`, `I1 = tt bt^3/12`, `I2 = tb bb^3/12`, `y_sc = tb/2 + h I1/(I1 + I2)`. Units: length.

Derivation: Load parallel to the flanges. The flanges bend with the same curvature, so each takes a share of the force in proportion to its own `I_j = t_j b_j^3/12`. The resultant of the two shares is at `h I1/(I1 + I2)` from flange 2 (the bottom one), where `h` is the distance between the flange midlines. The code adds `tb/2` for the position of the bottom midline.

## IShape::warping_constant

Same midline model: `Cw = h^2 I1 I2/(I1 + I2)`; for equal flanges `Cw = tf bf^3 h^2/24`. Units: length^6.

Derivation: The web has `W = 0`. Flange `j` has `W = d_j x` (x from the web), where `d_j` is the distance from the flange to the shear centre, `d_1 I1 = d_2 I2` and `d_1 + d_2 = h`. For a flange of thickness `t` and width `b`, `int W^2 t dx` over `x` in `[-b/2, b/2]` is `d_j^2 t b^3/12 = d_j^2 I_j`. Then `Cw = d_1^2 I1 + d_2^2 I2`. With `d_1 = h I2/(I1 + I2)` and `d_2 = h I1/(I1 + I2)`: `Cw = h^2 I1 I2/(I1 + I2)`. The code computes this product.

## IShape::symmetric_tapered

Flange thickness `t(x) = tf + slope x` from the free edge; the outline is a straight polygon with exact Green integrals. Slope finite and `>= 0`; the root thickness must leave room in the depth.

Derivation: The outline is a polygon with straight sides, so all integrals are the edge sums of `polygon` (exact, no quadrature). The flange thickness at the distance `x` from the free edge is `tf + slope x`; the root corner is at `tf + slope (flange projection)`, and the web joins the flange there. Limits: `slope >= 0` (the flange does not thin toward the root) and the depth must be greater than two root thicknesses, so the two flanges do not meet.

# Methods of the functions of `angle_z`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Angle::new

Checks `leg_x`, `leg_y` and `thickness` (each finite and greater than 0, in that order) and stores them. Valid range: the thickness must be smaller than both legs, else `InvalidInput`. The angle is the union of the horizontal leg `[0, leg_x] x [0, t]` and the vertical leg `[0, t] x [t, leg_y]`.

## Angle::equal

Same as `Angle::new(leg, leg, thickness)`: both legs have the length `leg`. Errors are those of `Angle::new`.

## Angle accessors

`leg_x`, `leg_y` and `thickness` return the checked value that `new` or `equal` stored. They compute nothing.

## Angle::shear_centre

Thin-wall model: the shear centre is the meeting point of the two leg midlines, `[t/2, t/2]` in the frame of the angle. The code returns that pair. This is an approximation for thin legs; it is not the exact solid-section result.

Derivation: In the thin-leg model the shear flow of each leg acts along its midline, so its resultant lies on that midline. For a load in any direction the two resultants (one for each leg) meet at the intersection of the midlines, `[t/2, t/2]`. The moment of the shear flow about that point is 0 for each load direction, so this point is the shear centre. Also the sectorial coordinate about it is 0 on both legs, so `Cw = 0` in this model.

## Angle::filleted

Checks the sharp dimensions first, then finite `r >= 0`, `r < leg_x - t` and `r < leg_y - t`. The sharp section gets one root fillet: area `(1-pi/4) r^2`, first moment `q = r - r/(6 (1-pi/4))` and the moments `J`, `K` of the fillet, moved to the centroid by the parallel-axis rule. A radius of 0 gives the sharp result bit for bit.

Derivation of the root fillet (in `src/fillets.rs`): A root fillet in a corner is the square `r` by `r` at the corner, less a quarter disc of radius `r` with its centre at `(r, r)` from the corner. Area: `r^2 - pi r^2/4 = (1 - pi/4) r^2`. First moment about a leg face: the square gives `r^3/2`; the quarter disc has the area `pi r^2/4` and its centroid is at `r - 4 r/(3 pi)` from the face, so it gives `(pi r^2/4)(r - 4 r/(3 pi)) = pi r^3/4 - r^3/3`. The difference is `r^3 (5/6 - pi/4)`, so the centroid is at `q = r^3 (5/6 - pi/4)/((1 - pi/4) r^2)`, and since `5/6 - pi/4 = (1 - pi/4) - 1/6`, `q = r - r/(6 (1 - pi/4))`. Second moments: the square gives `r^4/3` about the face. The quarter disc gives `pi r^4/16` about its own centre lines and `r^4/8` for the product about them; these move to the face lines through its centroid with the parallel-axis rule (`I = I_c + A d^2`, `Ixy = Ixy_c + A dx dy`). The fillet values are the square values less the quarter-disc values. Each fillet is then added to the sharp section by the parallel-axis rule, with the signs of the corner directions (the mirror of the corner changes the sign of the product moment and the direction of the offset). Radius 0 adds nothing, so the sharp result stays bit for bit.

## ZShape::new

Checks `depth`, `flange_width`, `flange_thickness` and `web_thickness` (finite, greater than 0; `2 flange_thickness < depth`, `web_thickness < flange_width`) and stores them. The Z is the union of three rectangles: bottom flange `[0, bf] x [0, tf]`, web `[bf-tw, bf] x [tf, d-tf]`, top flange `[bf-tw, 2bf-tw] x [d-tf, d]`.

## ZShape accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs. They compute nothing.

## ZShape::shear_centre

The thin-wall midline shape is point symmetric, so the shear centre is its centre `[xw, d/2]` with `xw = bf - tw/2`. The code returns that pair.

Derivation: The midline shape is point symmetric: a half turn about the centre `[xw, d/2]` maps the shape onto itself. The shear flow under a load and under the turned load follow the same map, so the resultant line passes through the centre for each load direction, and the centre is the shear centre.

## ZShape::warping_constant

Thin-wall model with the pole at the shear centre. The normalised sectorial coordinate omega starts at 0 at the bottom free end and is linear on each of the three midline segments. Its weighted mean `int omega t ds / int t ds` is subtracted, and `Cw = sum t L (a^2 + a b + b^2)/3` over the segments for the end values a, b. Units: length^6. It is validated against quadrature in `tests/angle_z.rs`.

Derivation: The code starts from `omega = b h/2` at the junctions (the raw values on the segments are 0, `omega`, `omega`, 0, by point symmetry with the pole at the centre). The weighted mean is `omega (flange)/(area)` with the areas `flange = tf b` and `web = tw h` (the flange part has the weight 2). The values after the mean is removed are `free = -omega (flange + web)/area` at the free ends and `junction = omega flange/area` at the web ends. The integral is the linear-part rule `t L (a^2 + a b + b^2)/3` (written with the wall area `t L`) over the two flanges (from `free` to `junction`) and the web (constant `junction`).

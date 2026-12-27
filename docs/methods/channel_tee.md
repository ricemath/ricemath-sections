# Methods of the functions of `channel_tee`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Channel::new

Checks `depth`, `flange_width`, `flange_thickness` and `web_thickness` (finite, greater than 0, with `2 flange_thickness < depth` and `web_thickness < flange_width`). The channel is the union of the bottom flange `[0, bf] x [0, tf]`, the top flange `[0, bf] x [d-tf, d]` and the web `[0, tw] x [tf, d-tf]`.

## Channel accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs.

## Channel::shear_centre_x

Thin-wall midline model with `b = bf - tw/2` and `h = d - tf`: `e = 3 b^2 tf / (6 b tf + h tw)` and `shear_centre_x = tw/2 - e`. An approximation, not the exact solid-section result. Units: length.

Derivation: Load `V` parallel to the web. The shear flow is `q = V Q/I` on the midline, with `I = h^2 (6 b tf + h tw)/12` (flanges `2 b tf (h/2)^2`, web `tw h^3/12`). In a flange, `Q` grows linearly from 0 at the free tip to `b tf (h/2)` at the web, so the flange flow goes from 0 to `V b tf (h/2)/I`; its resultant is `F = V b^2 tf h/(4 I)` (half of the peak times `b`). The two flange forces are opposite and form a couple `F h`. The web force `V` acts on the web line. The moment about the web must equal `V e`: `F h = V e`, so `e = b^2 h^2 tf/(4 I) = 3 b^2 tf/(6 b tf + h tw)`, outside the web. The code gives `tw/2 - e` as the x coordinate.

## Channel::warping_constant

Same midline model: `Cw = tf b^3 h^2 (3 b tf + 2 h tw) / (12 (6 b tf + h tw))`. Units: length^6. Checked against sectorial quadrature in `tests/channel_warping.rs`.

Derivation: `Cw = int W^2 t ds`, with `W` the sectorial coordinate about the shear centre (`dW` = the distance from the pole to the tangent times `ds`) with its weighted mean removed. For a part that is linear from `a` to `b` with the length `L` and thickness `t`, the integral is `t L (a^2 + a b + b^2)/3`. In the web, `W = e y` (y from the middle); at the flange tips `W = (h/2)(b - e)` with the opposite sign; the mean is 0 by symmetry. The sum of the web `tw h (e h/2)^2/3 = tw h^3 e^2/12` and the two flanges, with `e = 3 b^2 tf/(6 b tf + h tw)`, is `tf b^3 h^2 (3 b tf + 2 h tw)/(12 (6 b tf + h tw))`, the form the code uses.

## Channel::filleted

Sharp dimensions are checked first; then finite `r >= 0`, `r < flange_width - web_thickness` and `2r < depth - 2 flange_thickness`. Four root fillets are added to the sharp section by the parallel-axis rule (fillet area `(1-pi/4) r^2`). Radius 0 gives the sharp result bit for bit.

Derivation of the root fillet (in `src/fillets.rs`): A root fillet in a corner is the square `r` by `r` at the corner, less a quarter disc of radius `r` with its centre at `(r, r)` from the corner. Area: `r^2 - pi r^2/4 = (1 - pi/4) r^2`. First moment about a leg face: the square gives `r^3/2`; the quarter disc has the area `pi r^2/4` and its centroid is at `r - 4 r/(3 pi)` from the face, so it gives `(pi r^2/4)(r - 4 r/(3 pi)) = pi r^3/4 - r^3/3`. The difference is `r^3 (5/6 - pi/4)`, so the centroid is at `q = r^3 (5/6 - pi/4)/((1 - pi/4) r^2)`, and since `5/6 - pi/4 = (1 - pi/4) - 1/6`, `q = r - r/(6 (1 - pi/4))`. Second moments: the square gives `r^4/3` about the face. The quarter disc gives `pi r^4/16` about its own centre lines and `r^4/8` for the product about them; these move to the face lines through its centroid with the parallel-axis rule (`I = I_c + A d^2`, `Ixy = Ixy_c + A dx dy`). The fillet values are the square values less the quarter-disc values. Each fillet is then added to the sharp section by the parallel-axis rule, with the signs of the corner directions (the mirror of the corner changes the sign of the product moment and the direction of the offset). Radius 0 adds nothing, so the sharp result stays bit for bit.

## Channel::tapered

Flange thickness grows with a slope from the free edge: `t(x) = flange_thickness + slope x`. The outline is a straight polygon and its integrals are exact (Green). Limits: slope finite and `>= 0`, and the root thickness must leave room in the depth.

Derivation: The outline is a polygon with straight sides, so all integrals are the edge sums of `polygon` (exact, no quadrature). The flange thickness at the distance `x` from the free edge is `tf + slope x`; the root corner is at `tf + slope (flange projection)`, and the web joins the flange there. Limits: `slope >= 0` (the flange does not thin toward the root) and the depth must be greater than two root thicknesses, so the two flanges do not meet.

## Tee::new

Checks the four dimensions (finite, greater than 0, `flange_thickness < depth`, `web_thickness < flange_width`). The tee is the flange `[0, bf] x [d-tf, d]` plus the stem `[bf/2 - tw/2, bf/2 + tw/2] x [0, d-tf]`.

## Tee accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs.

## Tee::shear_centre_y

Thin-wall model: the shear centre is where the flange and stem midlines meet, `y = d - tf/2` (and `x = bf/2`). Units: length.

Derivation: As for the angle: the flange and the stem are thin, the shear flow of each acts along its midline, and the resultants meet at the intersection of the midlines, `x = bf/2` and `y = d - tf/2`. The moment about it is 0 for each load direction, so it is the shear centre.

## Tee::filleted

Sharp dimensions first; then finite `r >= 0`, `2r < flange_width - web_thickness` and `r < depth - flange_thickness`. Two root fillets are added by the parallel-axis rule. Radius 0 gives the sharp result bit for bit.

Derivation of the root fillet (in `src/fillets.rs`): A root fillet in a corner is the square `r` by `r` at the corner, less a quarter disc of radius `r` with its centre at `(r, r)` from the corner. Area: `r^2 - pi r^2/4 = (1 - pi/4) r^2`. First moment about a leg face: the square gives `r^3/2`; the quarter disc has the area `pi r^2/4` and its centroid is at `r - 4 r/(3 pi)` from the face, so it gives `(pi r^2/4)(r - 4 r/(3 pi)) = pi r^3/4 - r^3/3`. The difference is `r^3 (5/6 - pi/4)`, so the centroid is at `q = r^3 (5/6 - pi/4)/((1 - pi/4) r^2)`, and since `5/6 - pi/4 = (1 - pi/4) - 1/6`, `q = r - r/(6 (1 - pi/4))`. Second moments: the square gives `r^4/3` about the face. The quarter disc gives `pi r^4/16` about its own centre lines and `r^4/8` for the product about them; these move to the face lines through its centroid with the parallel-axis rule (`I = I_c + A d^2`, `Ixy = Ixy_c + A dx dy`). The fillet values are the square values less the quarter-disc values. Each fillet is then added to the sharp section by the parallel-axis rule, with the signs of the corner directions (the mirror of the corner changes the sign of the product moment and the direction of the offset). Radius 0 adds nothing, so the sharp result stays bit for bit.

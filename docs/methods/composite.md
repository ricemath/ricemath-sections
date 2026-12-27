# Methods of the functions of `composite`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Composite::new

Returns an empty accumulator: part count 0 and every sum 0. It allocates nothing.

## Composite::add

Checks `dx`, `dy`, `angle` (finite) and `weight` (finite, not 0). The part is turned by `angle` and moved by `(dx, dy)`; the first part fixes the local origin. The sums `S0 = sum w A`, `S1 = sum w A p` and `S2` (turned moments plus `w A p p^T`) grow by this part, and the bounding box grows by the turned box when `weight > 0`. Weight 1 is solid, -1 a hole, another weight a modular ratio.

Derivation: An integral over a union of disjoint parts is the sum of the integrals over the parts, so each integral is a sum with the weight `w` (a hole has `w = -1`, because it removes the area it covers). For one part with the area `A`, the centroid `p` (after the move) and the second-moment tensor `J` about its own centroid: the tensor of the turned part is `R J R^T`, with `R` the rotation by `angle`. About the common origin the tensor of the part is `R J R^T + A p p^T` (parallel-axis rule: `int x x^T dA = int (x - p)(x - p)^T dA + A p p^T`, because the cross terms hold the first moment about the centroid, which is 0). Multiplied by `w` and summed, this gives `S2`. Likewise `S0 = sum w A` and `S1 = sum w A p`.

## Composite::section

Fails with `ZeroArea` when no part was added or `S0` is not greater than 0. Otherwise the centroid is `S1/S0` and the centroidal moments are `S2 - S0 c c^T`. `zpx` and `zpy` are `None`. The result is finished through `crate::section::finish`.

Derivation: From `Composite::add`, `S0 = int dA`, `S1 = int x dA` and `S2 = int x x^T dA` over the weighted union. The centroid is `c = S1/S0`. The tensor about `c` is `int (x - c)(x - c)^T dA = S2 - c S1^T - S1 c^T + S0 c c^T`; with `S1 = S0 c` the last three terms give `-S0 c c^T`. The result is `S2 - S0 c c^T`, as the code computes. `S0 > 0` is needed for a centroid.

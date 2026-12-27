# Methods of the functions of `batch`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## rectangle_batch

Bulk form: for each rectangle it gives the width and height to the same checked arithmetic as `Rectangle::new` and its section, and stores one `Result` for each rectangle in `out`. It allocates nothing. The result of each item is the same as the scalar call.

Derivation: each item is the same arithmetic as `Rectangle`, with width `b` and height `h` about the centroid axes: `A = b h`; `I = int y^2 dA = b int_(-h/2)^(h/2) y^2 dy = b h^3/12`; the elastic modulus `S = I/(h/2) = b h^2/6`; the plastic modulus `Z = 2 (b h/2)(h/4) = b h^2/4` (two halves of area `b h/2` with the centroid at `h/4` from the neutral line). The loop only repeats this arithmetic and so gives bit-identical results to the scalar call.

## batch_kernel

Returns the name of the loop that the batch functions use. With the feature `simd` it returns the name given by `crate::simd::kernel_name()`; without it a fixed name of the scalar loop. It calculates nothing from a section.


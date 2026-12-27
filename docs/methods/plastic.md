# Methods of the functions of `plastic`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## polygon_plastic

The local origin is the first vertex. For a line, the area and first moment of the part of the polygon on one side are boundary integrals over the parts of the edges on that side. Each equal-area line (x and y) is found by bisection to the last bits; the plastic moduli follow from the first moments about it. Errors: those of `polygon`, plus no convergence.

Derivation: A fully plastic section without axial force has equal areas in tension and in compression, thus the neutral line halves the area. The plastic modulus is `Z = A_up d_up + A_dn d_dn`, the sum of the absolute first moments of the two halves about that line. Let `a(y)` be the area above the line at height `y`. It is a decreasing function of `y` (it falls from `A` to 0 and is continuous), so the equation `a(y) = A/2` has one solution band and bisection finds it. For one trial line, each edge is clipped to the half plane; the clipped edges and the cut chord form closed boundaries, and the area and first moment of the clipped part are the formulas of `polygon` (edge sums of `c_i`) applied to the clipped edges. The same is done for the lines parallel to the other axis.

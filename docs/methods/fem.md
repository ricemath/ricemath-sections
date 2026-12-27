# Methods of the functions of `fem`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## fem_work_len

Returns `nodes * 5` (saturating): the number of work values the torsion functions need for a mesh of `nodes` nodes. A count, without unit. Valid for every `nodes`.

## shear_work_len

Returns `nodes * 7` (saturating): the number of work values the shear-area functions need. A count, without unit.

## torsion_constant_fem

The warping function w satisfies `laplacian(w) = 0` in the section and `dw/dn = y nx - x ny` on every boundary. Linear 3-node triangles are used; the system is solved by conjugate gradients with a diagonal preconditioner, element by element (no matrix, no allocation). `J` is the integral of `(dw/dx - y)^2 + (dw/dy + x)^2`. Errors: bad mesh, a work slice that is too short, no convergence. Units: length^4.

Derivation: Saint-Venant torsion with the twist rate `t` per unit length: displacements `u = -t z y`, `v = t z x` and the axial `w = t W(x, y)`. Equilibrium gives `laplacian(W) = 0`. The edge has no traction, so `dW/dn = y nx - x ny`. The torque gives `J = int (x^2 + y^2 + x W_y - y W_x) dA`, which is equal to `int (W_x - y)^2 + (W_y + x)^2 dA` for the solution. Linear triangles: the weak form `int grad W . grad N_i dA = int N_i (y nx - x ny) ds`. By the divergence theorem the boundary integral is `int (y dN_i/dx - x dN_i/dy) dA`, an area integral over elements. The constant of `W` is free (the mean is set to 0), so the system is positive semi-definite, and conjugate gradients solve it.

## shear_centre_trefftz

Same warping solve. The shear centre is the pole at which the warping function has no first moment about either centroidal axis (Trefftz's definition; it does not depend on Poisson's ratio). Units: length.

Derivation: The pole is the point for which `int W x dA = int W y dA = 0` (axial bending stresses then do no work in torsion). A shift of the pole by `(a, b)` changes `W` by the linear function `a y - b x` (plus a constant), so these two conditions are a 2 by 2 linear system for `(a, b)` with `Ix`, `Iy` and `Ixy` as the matrix, solved by the code.

## warping_constant_fem

Same warping solve about the shear centre. `Cw` is the integral of the square of the warping function about that pole, with its mean removed. Units: length^6.

Derivation: `Cw = int W^2 dA` where `W` is the warping function about the shear centre (the pole of `shear_centre_trefftz`) with the mean 0. The code computes the integral over the linear elements.

## shear_areas_pilkey

For a unit force through the shear centre the stress is `grad f + nu/(1+nu) h` less its torsion part, with `laplacian(f)` equal to minus the axial stress rate, h a quadratic compatibility field and nu Poisson's ratio. The shear area is taken from the strain energy. Units: length^2.

## shear_areas_cowper

Same stress field as `shear_areas_pilkey`; the shear area is taken from Cowper's mean shear angle. The two agree at `nu = 0` for a section that is symmetric about an axis of the force. Units: length^2.


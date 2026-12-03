# tools/oracle

The Python tools that make the fixtures. They need mpmath and numpy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The formulas of every item, written once and run with three number types: mpmath at 60 digits (route O), numpy float64 and numpy float32 (the float evaluation that gives the tolerance factor k). The float form of a circular segment uses strips with a Gauss-Legendre rule (its nodes are the roots of the Legendre polynomial, computed in mpmath). Also the naive forms (a difference of powers for a hollow shape, `2a - sin 2a` as written for a sector, the closed forms of a segment, polygon sums about the origin of the frame) that the fixtures must refuse. |
| `gen_fixtures.py` | Writes `tests/fixtures/sections.tsv`, `torsion.tsv`, `plastic.tsv`, the three `_f32` files and `MANIFEST`. Route O: the closed form in mpmath at 60 digits. Route S: a second mpmath calculation that does not use the closed form (polygon sums of the outline, `mpmath.quad` of the boundary integrals, the Prandtl stress function, `mpmath.nsum` of the direct series, exact rationals, edge integrals with a bisection); the generator fails when O and S differ by more than 1e-40. Route X: numpy float64 polygon sums of the outlines with straight edges, a coarse check (1e-9). The tolerance factor k by the rule in the file header (for a sector and a segment also from 16 half angles next to the row; for the plastic file also from other start vertices and the other vertex order). It also checks that each naive form misses the tolerance of at least one row, and it leaves out (and counts) a case that is within a factor 100 of a range limit of the type. |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The option `--density K` (integer, default 1) writes K times denser grids, with today's points kept, and `--out DIR` names the folder for them; `--out` is required when K is above 1 and may not be `tests/fixtures/`. With K = 1 the output is the same as without the option, and a dense file states its density in its header; the dense run writes no MANIFEST.

A change of `formulas.py` or `gen_fixtures.py` changes its sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Rows do not run it and do not edit this directory.

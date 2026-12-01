# torsion_rectangle

Torsion constant of a solid rectangle by its exact series.

```text
pub fn torsion_rectangle<T: Float>(width: T, height: T) -> Result<T, Error>
```

Frame:

```text
-
```

Formulas:

```text
L = the longer side, S = the shorter: J = L S^3 (1/3 - (64/pi^5) (S/L) (lambda5 - sum over odd n of 2/(exp(2 x_n) + 1)/n^5)), x_n = n pi L/(2 S), lambda5 = 31 zeta(5)/32 = 1.0045237627951396 (the nearest f64; use T::from_f64); terms for n = 1, 3, 5, ...: 2/(exp(2 x_n) + 1)/n^5 (an exp that overflows gives the term 0); add terms until a term is at most 2^-60 lambda5 (a few terms; stop also after n = 4001); pi^5 as (pi pi)(pi pi) pi
```

Plastic moduli:

```text
-
```

## Where this comes from

Spec: [torsion_rectangle.yaml](../../spec/torsion_rectangle.yaml).

- source: Timoshenko, S. P. and Goodier, J. N., Theory of Elasticity (Prandtl stress function, the series for the rectangle, the thin-wall formulas of Bredt)
- locator: missing
- read: none

`read: none` means the source text was not read. `locator: missing` means
that no page, section or equation locator is claimed.

## How we know it is right

- O = high-precision oracle. mpmath at 60 digits from the closed form, tests/fixtures/torsion.tsv and the _f32 file, rows torsion_rectangle; the checks of the fixture header Test: `tests/torsion.rs`.
- S = second independent mpmath calculation; the generator compares S with O to 1e-40. a second mpmath calculation without the closed form (polygon sums of the outline, boundary quadrature, the stress function, a different series order or exact rationals); the generator fails when it differs from route O by more than 1e-40 Test: `tests/torsion.rs`.
- P = properties of the result. the replay properties of tests/common/mod.rs (internal relations of the result, the scale check with all lengths times 2, the error rows); and in the test file of the row: the result is the same when width and height are exchanged; J is less than L S^3/3 and rises with L Test: `tests/torsion.rs`.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates
and compares. The tolerance of a row is `k eps` times the field scale specified
by the fixture header rule (`eps = 2^-52` for f64 and `2^-23` for f32).
Here `k` is the per-row factor from that header; the largest error / tolerance
is the largest route O error divided by its row tolerance, not an absolute error.
Rows include expected errors; error rows count inputs that must return an error.
Property checks belong to route P and are not additional measured rows.

| item | type | rows | error rows | largest error / tolerance |
| --- | --- | --- | --- | --- |
| torsion_rectangle | f64 | 23 | 10 | 4.612e-2 |
| torsion_rectangle | f32 | 23 | 12 | 8.953e-2 |

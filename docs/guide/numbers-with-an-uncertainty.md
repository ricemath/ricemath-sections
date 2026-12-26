# Use numbers with an uncertainty

Give a measured value and its standard deviation to a function of this library. You get the result and its standard deviation. Use this guide only when you have measured numbers. You do not need it for the plain calls in the other guides.

**Languages:** [Rust](https://github.com/ricemath/ricemath-sections/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sections/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sections/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sections/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sections/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sections/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sections/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sections/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sections/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sections/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sections/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sections/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sections/blob/main/cobol/README.md)

## When to use it

Use a number with an uncertainty when a dimension comes from a measurement, for example a caliper reading of 6.0 mm with a spread of 0.1 mm. Each input is one measured number: a value and a standard deviation (`std_dev`). In Rust this type is shared by the ricemath libraries (`ricemath_core::measured::Measured`), so one measured value goes into a `_u` function of any of them.

`std_dev` is the spread of your measurement, in the unit of the value. For a temperature it is a difference. A `std_dev` of 0 means that the input is exact. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The result has the same value as the plain call, to the last bit. It also has a `std_dev`: the output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g are the partial derivatives, u are the standard deviations and r is the correlation matrix. Without a matrix, r is the identity: the inputs are independent. If all inputs are exact, the result has `std_dev` 0.

These functions have an uncertain form: `torsion_circle`, `torsion_hollow_circle`, `torsion_ellipse`, `torsion_equilateral_triangle`, `torsion_rectangle`, `shift` and `rotate`. The other functions take plain numbers only. [functions.md](../pages/functions.md) has a line for each function.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its types, its error messages and its result bits. It is not slower. It has no new argument, and you install nothing more. If you never have a standard deviation, you never read the rest of this page.

## Compare a plain call and an uncertain call

Rust. The uncertain form ends in `_u`. Give one `Measured` (value, `std_dev`) for each input, in the order of the plain function.

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sections::torsion::torsion_rectangle_u;
    use ricemath_sections::torsion_rectangle;
    use ricemath_sections::uncertain::Measured;
    let plain = torsion_rectangle(6.0_f64, 4.0)?; // width, height in mm
    let width = Measured::new(6.0_f64, 0.1)?; // value and std_dev, mm
    let height = Measured::new(4.0_f64, 0.1)?;
    let j = torsion_rectangle_u(width, height)?;
    println!("plain J={plain} mm⁴");
    println!("J={j} mm⁴");
    assert_eq!(j.value.to_bits(), plain.to_bits());
    assert!(j.warning.is_none());
    Ok(())
}
```

```text output
plain J=75.1721122082089 mm⁴
J=75.1721122082089 +/- 4.883833238042727 mm⁴
```

The other languages follow the same rule. In each pair, the first line is the plain call and the second line is the uncertain call.

| Language | Plain call | Uncertain call |
| --- | --- | --- |
| Rust | `torsion_rectangle(6.0, 4.0)?` | `torsion_rectangle_u(Measured::new(6.0, 0.1)?, Measured::new(4.0, 0.1)?)?` |
| Python | `sections.torsion_rectangle(6.0, 4.0)` | `sections.torsion_rectangle(Uncertain(6.0, 0.1), Uncertain(4.0, 0.1))` |
| R | `torsion_rectangle(6, 4)` | `torsion_rectangle(measured(6, 0.1), measured(4, 0.1))` |
| JavaScript | `m.f64.torsionRectangle(6, 4)` | `m.f64.torsionRectangle({ value: 6, stdDev: 0.1 }, { value: 4, stdDev: 0.1 })` |
| Perl | `torsion_rectangle(6, 4)` | `torsion_rectangle({ value => 6, std_dev => 0.1 }, { value => 4, std_dev => 0.1 })` |
| MATLAB | `ricemath.sections.torsion_rectangle(6, 4)` | `ricemath.sections.torsion_rectangle(struct('value', 6, 'std_dev', 0.1), struct('value', 4, 'std_dev', 0.1))` |
| Go | `sections.TorsionRectangle(6.0, 4.0)` | `sections.TorsionRectangleU(sections.Measured[float64]{Value: 6.0, StdDev: 0.1}, sections.Measured[float64]{Value: 4.0, StdDev: 0.1})` |
| Java | `Sections.torsionRectangle(6.0, 4.0)` | `Sections.torsionRectangle(new Measured(6.0, 0.1), new Measured(4.0, 0.1))` |
| C# | `SectionLibrary.TorsionRectangle(6.0, 4.0)` | `SectionLibrary.TorsionRectangle(new Measured(6.0, 0.1), new Measured(4.0, 0.1))` |
| Ada | `T.Torsion_Rectangle (6.0, 4.0)` | `U.Torsion_Rectangle ((6.0, 0.1), (4.0, 0.1))` |
| Fortran | `rm_sections_torsion_rectangle(6.0_c_double, 4.0_c_double, j)` | `rm_sections_torsion_rectangle(measured(6.0_c_double, 0.1_c_double), measured(4.0_c_double, 0.1_c_double), out)` |
| Excel | `=TORSION_RECTANGLE(6, 4)` | `=TORSION_RECTANGLE_U(6, 4, 0.1, 0.1)` |

In JavaScript, Perl and MATLAB the inputs count as independent. If your inputs are linked, take the `gradient` of the result and apply your own correlation matrix with the variance rule above. In every language the value is the same number as the plain result, and `std_dev` is 4.883833238042727 for these inputs. COBOL has `_propagate` calls: see the COBOL page.

## Read a warning

A warning is not a failure. When an input plus or minus 2 standard deviations leaves its range, you get the full result and a warning that names the input. It is never silent. A nominal value outside the range is an error, as in the plain call.

In Rust the warning is a field of the result:

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sections::torsion::torsion_hollow_circle_u;
    use ricemath_sections::uncertain::Measured;
    let diameter = Measured::new(10.0_f64, 0.1)?; // mm
    let thickness = Measured::new(4.9_f64, 0.1)?; // the limit is 5 mm
    let j = torsion_hollow_circle_u(diameter, thickness)?;
    println!("{j}");
    assert!(j.warning.is_some());
    Ok(())
}
```

```text output
981.7475471671778 +/- 39.26959401563365 (warning: near_limit: thickness)
```

Other languages show the warning in their own way: Python issues a `NearLimitWarning`, R signals a condition of class `ricemath_sections_near_limit`, JavaScript has a `warnings` array and calls `console.warn`, Perl calls `carp`, MATLAB calls `warning` with the identifier `ricemath:sections:near_limit`, Go has the `Warning` field, Java has `warnings()`, C# has `Warnings` (and `ToString` shows them), Ada and Fortran have a note, and Excel gives the note in the third cell.

Near a place where the formula changes, the result can have a corner. For `torsion_rectangle` this is a square: width equal to height. Then you get the result with the near_limit warning, and the larger `std_dev` of the two sides:

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sections::torsion::torsion_rectangle_u;
    use ricemath_sections::uncertain::Measured;
    let width = Measured::new(5.0_f64, 0.1)?; // mm
    let height = Measured::new(5.0_f64, 0.1)?; // a square
    let j = torsion_rectangle_u(width, height)?;
    println!("{j}");
    assert!(j.warning.is_some());
    Ok(())
}
```

```text output
87.86063434697105 +/- 4.970148027687592 (warning: near_limit: width)
```

## An output that is unavailable

At a jump the output has a step that is larger than its own `std_dev`. A `±` for that output would be wrong, so you do not get one. That output is unavailable, with a reason, and the other outputs of the call are normal. A function with one output, or with no output left, gives an error instead. None of the functions listed above has a jump today.

What to do: use the plain call if you only need the value. Or move the nominal value away from the jump, or reduce the `std_dev`, and call again.

## Inputs that are linked

If two measurements are linked (for example two dimensions that you read with the same gauge), their errors are not independent. Give the correlation matrix to the `_propagate` form. The value is the same. The matrix is symmetric, with 1 on the diagonal. A bad matrix gives an error.

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sections::torsion::torsion_rectangle_propagate;
    let r = [[1.0_f64, 0.8], [0.8, 1.0]]; // correlation of width and height
    let linked = torsion_rectangle_propagate([6.0_f64, 4.0], [0.1, 0.1], Some(&r))?;
    let independent = torsion_rectangle_propagate([6.0_f64, 4.0], [0.1, 0.1], None)?;
    println!("linked: {}", linked.output);
    println!("independent: {}", independent.output);
    println!("gradient: {:?}", linked.gradient);
    assert!(linked.output.std_dev > independent.output.std_dev);
    Ok(())
}
```

```text output
linked: 75.1721122082089 +/- 6.200164453174046
independent: 75.1721122082089 +/- 4.883833238042727
gradient: [20.59124019832585, 44.28525191072012]
```

## The method is first order

The `std_dev` comes from the first derivatives of the formula at your nominal values. It is exact for a formula that is a straight line over the spread of your inputs, and it is a good estimate when the spread is small. For a large spread, the true spread of the result can be different.

## Related

[Torsion constants](st-venant-torsion-constant.md) · [Principal axes and the parallel-axis theorem](principal-axes-and-parallel-axis-theorem.md) · [Function index](../pages/functions.md) · [Guide index](index.md)

## Release notes

This guide came with the uncertain forms of the functions listed above. The plain calls are the same as before.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sections/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# Worked examples

Each example solves a daily task with `ricemath-sections` in Rust and Python.

## Check a steel I-beam

An engineer checks a symmetric steel I-beam with a total depth of 200 mm, a flange width of 100 mm, a flange thickness of 10 mm, and a web thickness of 6 mm. The beam bends about its strong x-axis, so the engineer needs the cross-sectional area, the second moment of area `Ixx`, and the elastic section modulus `Zx_top`.

```rust run
use ricemath_sections::{IShape, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = IShape::symmetric(200.0_f64, 100.0, 10.0, 6.0)?.section()?;
    println!(
        "area={:.2} mm^2 ixx={:.2} mm^4 zx_top={:.2} mm^3",
        s.area, s.ixx, s.zx_top
    );
    Ok(())
}
```

```python run
import pyrmathsections as sections
s = sections.i_shape_symmetric(200.0, 100.0, 10.0, 6.0)
print(f"area={s.area:.2f} mm^2 ixx={s.ixx:.2f} mm^4 zx_top={s.zx_top:.2f} mm^3")
```

```text output
area=3080.00 mm^2 ixx=20982666.67 mm^4 zx_top=209826.67 mm^3
```

The engineer uses `ixx` to calculate bending deflection and `zx_top` to check the maximum bending stress at the top flange.

## Check a round steel pipe

A fabricator checks a round steel pipe with an outer radius of 50 mm and a wall thickness of 5 mm. The pipe carries both bending and twisting loads, so the fabricator needs the area, the second moment of area `Ixx`, the radius of gyration `rx`, and the torsion constant `J`.

```rust run
use ricemath_sections::{HollowCircle, Shape, torsion_hollow_circle};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowCircle::new(50.0_f64, 5.0)?.section()?;
    let j = torsion_hollow_circle(50.0_f64, 5.0)?;
    println!(
        "area={:.2} mm^2 ixx={:.2} mm^4 rx={:.2} mm j={:.2} mm^4",
        s.area, s.ixx, s.rx, j
    );
    Ok(())
}
```

```python run
import pyrmathsections as sections
s = sections.hollow_circle(50.0, 5.0)
j = sections.torsion_hollow_circle(50.0, 5.0)
print(f"area={s.area:.2f} mm^2 ixx={s.ixx:.2f} mm^4 rx={s.rx:.2f} mm j={j:.2f} mm^4")
```

```text output
area=706.86 mm^2 ixx=181132.45 mm^4 rx=16.01 mm j=362264.90 mm^4
```

The fabricator uses `rx` to check buckling resistance and `j` to calculate the angle of twist under torque.

## Check an L-shaped bracket

A designer models an L-shaped steel bracket as a 6-vertex polygon with legs 80 mm wide, 100 mm tall, and 10 mm thick. The designer needs the area, the centroid `(cx, cy)`, and the plastic section modulus `zpx` about the horizontal plastic neutral axis.

```rust run
use ricemath_sections::{polygon, polygon_plastic};
fn main() -> Result<(), ricemath_sections::Error> {
    let pts = [
        [0.0_f64, 0.0],
        [80.0, 0.0],
        [80.0, 10.0],
        [10.0, 10.0],
        [10.0, 100.0],
        [0.0, 100.0],
    ];
    let s = polygon(&pts)?;
    let p = polygon_plastic(&pts)?;
    println!(
        "area={:.2} mm^2 cx={:.2} mm cy={:.2} mm zpx={:.2} mm^3",
        s.area, s.cx, s.cy, p.zpx
    );
    Ok(())
}
```

```python run
import pyrmathsections as sections
pts = [
    (0.0, 0.0),
    (80.0, 0.0),
    (80.0, 10.0),
    (10.0, 10.0),
    (10.0, 100.0),
    (0.0, 100.0),
]
s = sections.polygon(pts)
p = sections.polygon_plastic(pts)
print(f"area={s.area:.2f} mm^2 cx={s.cx:.2f} mm cy={s.cy:.2f} mm zpx={p.zpx:.2f} mm^3")
```

```text output
area=1700.00 mm^2 cx=21.47 mm cy=31.47 mm zpx=44250.00 mm^3
```

The designer uses `(cx, cy)` to locate the bolt line and `zpx` to check the plastic bending capacity of the bracket.

## Add a cover plate to a beam

A builder welds a 100 mm wide and 20 mm thick cover plate onto a beam so that the plate's centroid sits 60 mm above the beam's centroid (`dx = 0 mm`, `dy = 60 mm`). The builder needs the shifted second moments of area about the beam's axes and the principal moments of the shifted plate.

```rust run
use ricemath_sections::{Moments, Rectangle, Shape, principal, shift};
fn main() -> Result<(), ricemath_sections::Error> {
    let plate = Rectangle::new(100.0_f64, 20.0)?.section()?;
    let shifted = shift(
        Moments {
            ixx: plate.ixx,
            iyy: plate.iyy,
            ixy: plate.ixy,
        },
        plate.area,
        0.0,
        60.0,
    );
    let p = principal(shifted);
    println!(
        "ixx={:.2} mm^4 iyy={:.2} mm^4 i1={:.2} mm^4 i2={:.2} mm^4",
        shifted.ixx, shifted.iyy, p.i1, p.i2
    );
    Ok(())
}
```

```python run
import pyrmathsections as sections
plate = sections.rectangle(100.0, 20.0)
shifted = sections.shift(sections.Moments(plate.ixx, plate.iyy, plate.ixy), plate.area, 0.0, 60.0)
p = sections.principal(shifted)
print(f"ixx={shifted.ixx:.2f} mm^4 iyy={shifted.iyy:.2f} mm^4 i1={p.i1:.2f} mm^4 i2={p.i2:.2f} mm^4")
```

```text output
ixx=7266666.67 mm^4 iyy=1666666.67 mm^4 i1=7266666.67 mm^4 i2=1666666.67 mm^4
```

The builder adds the shifted `ixx` and `iyy` to the beam's own second moments to get the stiffness of the combined section.

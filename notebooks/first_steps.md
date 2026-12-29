# First steps with pyrmathsections

Compute the geometry of a beam cross section. Find its area, balance point and second moments of area. The library does not check a structural design.

Use millimetres (mm) for every length below. Areas are in mm², section moduli in mm³ and second moments in mm⁴. Angles are in radians. Run the cells from top to bottom.

```python
%pip install -q pyrmathsections==0.1.2
import pyrmathsections as sections
```

## A rectangular bar

Find the area, centroid and second moments of a bar 4 mm wide and 2 mm high. The origin is the lower-left corner. The moments use axes through the centroid.

[Standard shapes guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/area-centroid-and-moment-of-inertia-of-standard-shapes.md).

```python
bar = sections.rectangle(4.0, 2.0)
print(f"Area = {bar.area:.15g} mm²")
print(f"Centroid = ({bar.cx:.15g}, {bar.cy:.15g}) mm")
print(f"Ixx = {bar.ixx:.15g} mm⁴; Iyy = {bar.iyy:.15g} mm⁴")
```

## A polygon with a square hole

Find the area and second moment of area of a 6 mm by 4 mm outline with a central 2 mm square hole. List vertices around the boundary. The closing edge is implicit. A negative weight removes a part. Do not count overlapping solid parts twice.

The Python composite takes shape parts. Here its outer rectangle matches the polygon. [Polygon and composite guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/moment-of-inertia-of-polygons-and-composite-sections.md).

```python
outline = [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)]
outer = sections.polygon(outline)
hole = sections.rectangle(2.0, 2.0)
cutout = sections.composite([
    sections.Part(sections.ShapeKind.RECTANGLE, (6.0, 4.0)),
    sections.Part(sections.ShapeKind.RECTANGLE, (2.0, 2.0), dx=2.0, dy=1.0, weight=-1.0),
])
assert outer.area - hole.area == cutout.area
print(f"Area = {cutout.area:.15g} mm²")
print(f"Centroid = ({cutout.cx:.15g}, {cutout.cy:.15g}) mm")
print(f"Ixx = {cutout.ixx:.15g} mm⁴")
```

## Elastic and plastic section moduli

Find the moduli of the 4 mm by 2 mm bar. The elastic modulus divides a second moment by the distance to an edge. The plastic neutral axis splits the area into equal halves. These are geometry results. They do not include material strength.

[Section modulus guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/section-modulus-and-plastic-section-modulus.md).

```python
vertices = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]
plastic = sections.polygon_plastic(vertices)
print(f"Elastic top = {bar.zx_top:.15g} mm³; plastic x = {bar.zpx:.15g} mm³")
print(f"Plastic neutral axes = ({plastic.x_pna:.15g}, {plastic.y_pna:.15g}) mm")
plastic.zpx
```

## One measured dimension

Find the torsion constant J for a rectangle 6 mm wide and 4 mm high. The width has a standard deviation of 0.1 mm. Treat the height as exact. J is in mm⁴; it is not the polar second moment.

The Python functions accept numbers with `nominal` and `std_dev` attributes and arithmetic. This small adapter handles one measured input and exact scalar arithmetic. Use a full uncertainty number package for several linked measurements. Propagation uses first derivatives, so use small measurement spreads.

[Uncertainty guide](https://github.com/ricemath/ricemath-sections/blob/main/docs/guide/numbers-with-an-uncertainty.md).

```python
from dataclasses import dataclass

@dataclass(frozen=True)
class Measurement:
    nominal: float
    std_dev: float

    def __sub__(self, exact):
        return Measurement(self.nominal - exact, self.std_dev)

    def __rmul__(self, exact):
        return Measurement(exact * self.nominal, abs(exact) * self.std_dev)

    def __radd__(self, exact):
        return Measurement(exact + self.nominal, self.std_dev)

measured_j = sections.torsion_rectangle(Measurement(6.0, 0.1), 4.0)
print(f"J = {measured_j.nominal:.15g} +/- {measured_j.std_dev:.15g} mm⁴")
```

## Read an input error

A width must be finite and greater than zero. The error names the input and gives the reason. Correct that value before retrying.

```python
try:
    sections.rectangle(-4.0, 2.0)
except sections.InvalidInputError as error:
    print(f"{error.status_name}: {error.name}: {error.reason}")
```

## Make a table

Compare three rectangles. All lengths are in mm. A loop makes the table.

```python
print("width (mm) | height (mm) | area (mm²) | Ixx (mm⁴) | Iyy (mm⁴)")
table = []
for width, height in ((1.0, 1.0), (2.0, 0.5), (0.3, 7.0)):
    result = sections.rectangle(width, height)
    table.append((width, height, result))
    print(f"{width:.15g} | {height:.15g} | {result.area:.15g} | {result.ixx:.15g} | {result.iyy:.15g}")
```

## Exercise and answer

Double the bar height from 2 mm to 4 mm. Keep its width at 4 mm. Predict the factor by which Ixx changes. Then run the answer: the factor is eight because Ixx depends on height cubed.

```python
taller = sections.rectangle(4.0, 4.0)
print(f"Ixx factor = {taller.ixx / bar.ixx:.15g}")
```

## Optional picture and next steps

With matplotlib installed, this cell draws the outline and hole. It produces no stored output. The numerical cells work without matplotlib.

See the [function page](https://github.com/ricemath/ricemath-sections/blob/main/docs/pages/functions.md), the [Python calls](https://github.com/ricemath/ricemath-sections/blob/main/python/README.md#functions) and the [source](https://github.com/ricemath/ricemath-sections/tree/main/python/pyrmathsections).

```python
try:
    import matplotlib
    import matplotlib.pyplot as plt
except ImportError:
    pass
else:
    figure, axes = plt.subplots()
    axes.fill([0, 6, 6, 0], [0, 0, 4, 4], color="steelblue")
    axes.fill([2, 4, 4, 2], [1, 1, 3, 3], color="white")
    axes.set(xlabel="x (mm)", ylabel="y (mm)", aspect="equal")
    plt.show()
    plt.close(figure)
```

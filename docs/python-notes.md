# pyrmathsections: notes for Python users

## Number types

Arguments and results are Python `float`. You can also give an `int` as an argument.

```python
import pyrmathsections as sections

assert sections.rectangle(100, 200).area == 20000.0
```

Each function has an `_f32` form, for example `rectangle_f32`.
This form rounds its inputs to f32 and calculates in f32.
It returns Python floats that hold the f32 results exactly.

## Sequences in and out

A polygon is a sequence of `(x, y)` pairs, for example a list or a tuple.
The boundary order can be clockwise or counterclockwise. The closing edge is implied.

```python
import pyrmathsections as sections

box = sections.polygon([(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0)])
assert box.area == 24.0
assert box.zpx is None
```

The thin-wall torsion functions take `(length, thickness)` pairs.
`composite` takes a sequence of `Part` values.
Results are immutable objects with named fields, not tuples.

## Batch functions and buffers

The pyo3 module also has `rectangle_batch`, `polygon_batch` and their `_f32` forms.
These functions read and write buffers, for example `array.array` or `memoryview`.
Each buffer must be C-contiguous. The output buffers must be writable.
A buffer with the wrong length raises `LengthMismatchError`, a subclass of `ValueError`.
The ctypes layer does not have the batch functions.

## NaN and infinity

A shape function does not accept NaN or infinity as a dimension.
It raises `InvalidInputError`.

```python
import pyrmathsections as sections

try:
    sections.rectangle(float("nan"), 6.0)
except sections.InvalidInputError as error:
    assert error.name == "width"
else:
    raise AssertionError("NaN was accepted")
```

The transforms `shift`, `rotate` and `principal` do not check their inputs.

## Exceptions

A failed calculation raises a subclass of `SectionsError`.
The attribute `status` holds the status code of the C API.

| Exception | `status` | `status_name` | Also a |
|---|---|---|---|
| `InvalidInputError` | 1 | `invalid_input` | `ValueError` |
| `TooFewVerticesError` | 2 | `too_few_vertices` | `ValueError` |
| `ZeroAreaError` | 3 | `zero_area` | `ValueError` |
| `OutOfRangeError` | 4 | `out_of_range` | `ArithmeticError` |

An error also has `name` (the argument), `reason` and `count`.

```python
import pyrmathsections as sections

try:
    sections.rectangle(0.0, 6.0)
except sections.SectionsError as error:
    print(error.status, error.status_name, error.name)
```

The program prints `1 invalid_input width`.

## Keyword arguments and defaults

The shape functions have no default arguments.
`Part` has the defaults `dx=0.0`, `dy=0.0`, `angle=0.0` and `weight=1.0`.
A negative weight makes a hole.

```python
import pyrmathsections as sections

plate = sections.Part(sections.ShapeKind.RECTANGLE, [4.0, 6.0])
hole = sections.Part(sections.ShapeKind.RECTANGLE, [2.0, 2.0], weight=-1.0)
assert sections.composite([plate, hole]).area == 20.0
```

## Threads and the GIL

The calculations keep no state, so you can call them from many threads.
The ctypes layer releases the GIL during each C call.
The pyo3 module releases the GIL during the batch functions.
Do not change an input sequence while a call reads it.

## Which layer is in use

The package uses the compiled pyo3 module when it is available, else the ctypes layer.
Both layers have the same function names and error classes.

```python
import pyrmathsections

print(pyrmathsections._impl.__name__)
```

The program prints `pyrmathsections._native_pyo3` or `pyrmathsections._ctypes`.

## Differences from the Rust API

- Python has one function for each shape, for example `rectangle(width, height)`.
- Python has no generic float type. Use the `_f32` form for f32.
- A plastic modulus without a closed form is `None`.
- An error is an exception, not a `Result`.
- The warping constant functions of Rust have no Python function.
- Angles are in radians, as in Rust. Use one length unit throughout.

`__version__` gives the version of the core library.

## Source package and free-threaded Python

The release workflow builds a source package with `maturin sdist`; it holds the Rust sources and no built C library. The pyo3 module keeps every exported C function (the list is made by `tools/gen_keep.py` from the C headers), so the ctypes layer can load the module file when no other C library is found. Free-threaded Python 3.14t cannot use the abi3 wheels, so the workflow builds a separate wheel with `--no-default-features --features free-threaded`; the module then declares that it runs without the GIL.

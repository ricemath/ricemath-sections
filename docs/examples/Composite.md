# Composite

Composite is a sum of parts. Each part is a section that you turn and move into place.
It adds the parts with a weight. A weight of 1 is solid material and a weight of -1 is a hole.
The inputs are the parts, with positions in mm and angles in radians. The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program cuts a hole of 40 mm by 60 mm from a rectangle of 100 mm by 200 mm.

```rust run
use ricemath_sections::composite::Composite;
use ricemath_sections::{Rectangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let plate = Rectangle::new(100.0_f64, 200.0)?.section()?;
    let hole = Rectangle::new(40.0_f64, 60.0)?.section()?;
    let mut c = Composite::new();
    c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
    c.add(&hole, 30.0, 70.0, 0.0, -1.0)?;
    let s = c.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```rust run
use ricemath_sections::composite::Composite;
use ricemath_sections::{Rectangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let plate = Rectangle::new(100.0_f64, 200.0)?.section()?;
    let mut c = Composite::new();
    match c.add(&plate, 0.0, 0.0, 0.0, 0.0) {
        Ok(()) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
    Ok(())
}
```

```text output
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::composite::Composite;
use ricemath_sections::{Rectangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let plate = Rectangle::new(100.0_f32, 200.0)?.section()?;
    let hole = Rectangle::new(40.0_f32, 60.0)?.section()?;
    let mut c = Composite::new();
    c.add(&plate, 0.0, 0.0, 0.0, 1.0)?;
    c.add(&hole, 30.0, 70.0, 0.0, -1.0)?;
    let s = c.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
```

## C

### Get a result

This program calls `rm_sections_composite` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_part parts[2] = {
        {RM_SECTIONS_SHAPE_RECTANGLE, {100, 200}, 0, 0, 0, 1},
        {RM_SECTIONS_SHAPE_RECTANGLE, {40, 60}, 30, 70, 0, -1},
    };
    rm_sections_section s;
    int32_t status = rm_sections_composite(parts, 2, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.17g cx=%.17g cy=%.17g\n", s.area, s.cx, s.cy);
    printf("ixx=%.17g iyy=%.17g ixy=%.17g\n", s.ixx, s.iyy, s.ixy);
    return 0;
}
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_part parts[1] = {
        {RM_SECTIONS_SHAPE_RECTANGLE, {100, 200}, 0, 0, 0, 0},
    };
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_composite(parts, 1, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
```

### Use f32

This program calls `rm_sections_composite_f32` with the same parts.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_part_f32 parts[2] = {
        {RM_SECTIONS_SHAPE_RECTANGLE, {100.0F, 200.0F}, 0, 0, 0, 1},
        {RM_SECTIONS_SHAPE_RECTANGLE, {40.0F, 60.0F}, 30, 70, 0, -1},
    };
    rm_sections_section_f32 s;
    int32_t status = rm_sections_composite_f32(parts, 2, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.9g cx=%.9g cy=%.9g\n", (double)s.area, (double)s.cx, (double)s.cy);
    printf("ixx=%.9g iyy=%.9g ixy=%.9g\n", (double)s.ixx, (double)s.iyy, (double)s.ixy);
    return 0;
}
```

```text output
```

## Python

### Get a result

This program calls `composite` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```python run
import pyrmathsections as sections

s = sections.composite(
    [
        sections.Part(sections.ShapeKind.RECTANGLE, (100.0, 200.0)),
        sections.Part(sections.ShapeKind.RECTANGLE, (40.0, 60.0), dx=30.0, dy=70.0, weight=-1.0),
    ],
)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```python run
import pyrmathsections as sections

try:
    sections.composite([sections.Part(sections.ShapeKind.RECTANGLE, (100.0, 200.0), weight=0.0)])
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
```

### Use f32

This program calls `composite_f32` with the same parts.

```python run
import pyrmathsections as sections

s = sections.composite_f32(
    [
        sections.Part(sections.ShapeKind.RECTANGLE, (100.0, 200.0)),
        sections.Part(sections.ShapeKind.RECTANGLE, (40.0, 60.0), dx=30.0, dy=70.0, weight=-1.0),
    ],
)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.composite` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.composite([
  { shape: "rectangle", params: [100, 200], dx: 0, dy: 0, angle: 0, weight: 1 },
  { shape: "rectangle", params: [40, 60], dx: 30, dy: 70, angle: 0, weight: -1 },
]);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.composite([{ shape: "rectangle", params: [100, 200], dx: 0, dy: 0, angle: 0, weight: 0 }]);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
```

### Use f32

This program calls `f32.composite` with the same parts.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.composite([
  { shape: "rectangle", params: [100, 200], dx: 0, dy: 0, angle: 0, weight: 1 },
  { shape: "rectangle", params: [40, 60], dx: 30, dy: 70, angle: 0, weight: -1 },
]);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
```

## Go

### Get a result

This program calls `NewComposite` and `Add` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	plate, _ := sections.NewRectangle(100.0, 200.0)
	hole, _ := sections.NewRectangle(40.0, 60.0)
	p, _ := plate.Section()
	h, _ := hole.Section()
	c := sections.NewComposite[float64]()
	if err := c.Add(p, 0, 0, 0, 1); err != nil {
		fmt.Println(err)
		return
	}
	if err := c.Add(h, 30, 70, 0, -1); err != nil {
		fmt.Println(err)
		return
	}
	s, err := c.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	plate, _ := sections.NewRectangle(100.0, 200.0)
	p, _ := plate.Section()
	c := sections.NewComposite[float64]()
	err := c.Add(p, 0, 0, 0, 0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
```

### Use f32

This program calls `NewComposite` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	plate, _ := sections.NewRectangle[float32](100, 200)
	hole, _ := sections.NewRectangle[float32](40, 60)
	p, _ := plate.Section()
	h, _ := hole.Section()
	c := sections.NewComposite[float32]()
	if err := c.Add(p, 0, 0, 0, 1); err != nil {
		fmt.Println(err)
		return
	}
	if err := c.Add(h, 30, 70, 0, -1); err != nil {
		fmt.Println(err)
		return
	}
	s, err := c.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
```

## Perl

### Get a result

This program calls `composite` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(composite);

my $s = composite(
    [
        { shape => 0, params => [ 100, 200 ], dx => 0,  dy => 0,  angle => 0, weight => 1 },
        { shape => 0, params => [ 40,  60 ],  dx => 30, dy => 70, angle => 0, weight => -1 },
    ]
);
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(composite);

my $ok = eval {
    composite( [ { shape => 0, params => [ 100, 200 ], dx => 0, dy => 0, angle => 0, weight => 0 } ] );
    1;
};
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
```

### Use f32

This program calls `composite_f32` with the same parts.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(composite_f32);

my $s = composite_f32(
    [
        { shape => 0, params => [ 100, 200 ], dx => 0,  dy => 0,  angle => 0, weight => 1 },
        { shape => 0, params => [ 40,  60 ],  dx => 30, dy => 70, angle => 0, weight => -1 },
    ]
);
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
```

## MATLAB

### Get a result

This program calls `ricemath.sections.composite` with a rectangle of 100 mm by 200 mm and a hole of 40 mm by 60 mm.

```matlab run
outer = [0 100 200 0 0 0 0 0 0 0 1];
hole = [0 40 60 0 0 0 0 30 70 0 -1];
s = ricemath.sections.composite([outer hole]);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
```

### Read an error

This program gives a weight of 0, which a part cannot have.

```matlab run
[s, err] = ricemath.sections.composite([0 100 200 0 0 0 0 0 0 0 0]);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
outer = single([0 100 200 0 0 0 0 0 0 0 1]);
hole = single([0 40 60 0 0 0 0 30 70 0 -1]);
s = ricemath.sections.composite([outer hole]);
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
```

## Excel

### Get a result

The add-in has no COMPOSITE function, so this formula gives the four corners of the 100 mm by 200 mm rectangle to POLYGON.

```excel run
A1: =POLYGON({0,0;100,0;100,200;0,200})
```

```text output
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```excel run
A1: =POLYGON({0,0;100,0})
```

```text output
```

## Excel XLL

### Get a result

The XLL has no COMPOSITE function, so this formula gives the four corners of the 100 mm by 200 mm rectangle to POLYGON.

```xll run
A1: =POLYGON({0,0;100,0;100,200;0,200})
```

```text output
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```xll run
A1: =POLYGON({0,0;100,0})
```

```text output
```

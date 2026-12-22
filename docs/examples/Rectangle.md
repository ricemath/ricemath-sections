# Rectangle

Rectangle is a solid rectangle section, for example a plank, a bar or a slab.
It calculates the area, the centroid and the second moments of the section.
The inputs are the width and the height, both in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a rectangle that is 100 mm wide and 200 mm high.

```rust run
use ricemath_sections::{Rectangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Rectangle::new(100.0_f64, 200.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::Rectangle;

fn main() {
    match Rectangle::new(0.0_f64, 200.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
```

### Use f32

This program calculates the same rectangle in f32.

```rust run
use ricemath_sections::{Rectangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Rectangle::new(100.0_f32, 200.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
```

## C

### Get a result

This program calls `rm_sections_rectangle` with a width of 100 mm and a height of 200 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_rectangle(100, 200, &s, NULL);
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

This program gives a width of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_rectangle(0, 200, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
```

### Use f32

This program calls `rm_sections_rectangle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_rectangle_f32(100.0F, 200.0F, &s, NULL);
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

This program calls `rectangle` with a width of 100 mm and a height of 200 mm.

```python run
import pyrmathsections as sections

s = sections.rectangle(100.0, 200.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.rectangle(0.0, 200.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
```

### Use f32

This program calls `rectangle_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.rectangle_f32(100.0, 200.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.rectangle` with a width of 100 mm and a height of 200 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.rectangle(100, 200);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.rectangle(0, 200);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
```

### Use f32

This program calls `f32.rectangle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.rectangle(100, 200);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
```

## Go

### Get a result

This program calls `NewRectangle` with a width of 100 mm and a height of 200 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	r, err := sections.NewRectangle(100.0, 200.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := r.Section()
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

This program gives a width of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewRectangle(0.0, 200.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
```

### Use f32

This program calls `NewRectangle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	r, err := sections.NewRectangle[float32](100, 200)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := r.Section()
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

This program calls `rectangle` with a width of 100 mm and a height of 200 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(rectangle);

my $s = rectangle( 100, 200 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(rectangle);

my $ok = eval { rectangle( 0, 200 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
```

### Use f32

This program calls `rectangle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(rectangle_f32);

my $s = rectangle_f32( 100, 200 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
```

## MATLAB

### Get a result

This program calls `ricemath.sections.rectangle` with a width of 100 mm and a height of 200 mm.

```matlab run
s = ricemath.sections.rectangle(100, 200);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```matlab run
[s, err] = ricemath.sections.rectangle(0, 200);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.rectangle(single(100), single(200));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
```

## Excel

### Get a result

The add-in has no RECTANGLE function, so this formula gives the four corners of the same rectangle to POLYGON.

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

The XLL has no RECTANGLE function, so this formula gives the four corners of the same rectangle to POLYGON.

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

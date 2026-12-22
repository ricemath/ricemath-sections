# Trapezoid

Trapezoid is a flat shape with two parallel sides, a bottom side and a top side.
It calculates the area, the centroid and the second moments of the section.
The inputs are the bottom width, the top width and the height, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a trapezoid with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```rust run
use ricemath_sections::{Trapezoid, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Trapezoid::new(200.0_f64, 100.0, 150.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::Trapezoid;

fn main() {
    match Trapezoid::new(200.0_f64, 0.0, 150.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
X
```

### Use f32

This program calculates the same trapezoid in f32.

```rust run
use ricemath_sections::{Trapezoid, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Trapezoid::new(200.0_f32, 100.0, 150.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
X
```

## C

### Get a result

This program calls `rm_sections_trapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_trapezoid(200, 100, 150, &s, NULL);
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
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_trapezoid(200, 0, 150, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
X
```

### Use f32

This program calls `rm_sections_trapezoid_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_trapezoid_f32(200.0F, 100.0F, 150.0F, &s, NULL);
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
X
```

## Python

### Get a result

This program calls `trapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```python run
import pyrmathsections as sections

s = sections.trapezoid(200.0, 100.0, 150.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.trapezoid(200.0, 0.0, 150.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
X
```

### Use f32

This program calls `trapezoid_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.trapezoid_f32(200.0, 100.0, 150.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
X
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.trapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.trapezoid(200, 100, 150);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.trapezoid(200, 0, 150);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
X
```

### Use f32

This program calls `f32.trapezoid` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.trapezoid(200, 100, 150);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
X
```

## Go

### Get a result

This program calls `NewTrapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewTrapezoid(200.0, 100.0, 150.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := a.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewTrapezoid(200.0, 0.0, 150.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
X
```

### Use f32

This program calls `NewTrapezoid` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewTrapezoid[float32](200, 100, 150)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := a.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
X
```

## Perl

### Get a result

This program calls `trapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(trapezoid);

my $s = trapezoid( 200, 100, 150 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(trapezoid);

my $ok = eval { trapezoid( 200, 0, 150 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
X
```

### Use f32

This program calls `trapezoid_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(trapezoid_f32);

my $s = trapezoid_f32( 200, 100, 150 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
X
```

## MATLAB

### Get a result

This program calls `ricemath.sections.trapezoid` with a bottom width of 200 mm, a top width of 100 mm and a height of 150 mm.

```matlab run
s = ricemath.sections.trapezoid(200, 100, 150);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
X
```

### Read an error

This program gives a top width of 0 mm, which is not greater than zero.

```matlab run
[s, err] = ricemath.sections.trapezoid(200, 0, 150);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
X
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.trapezoid(single(200), single(100), single(150));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
X
```

## Excel

### Get a result

The add-in has no TRAPEZOID function, so this formula gives the four corners of the same trapezoid to POLYGON.

```excel run
A1: =POLYGON({0,0;200,0;150,150;50,150})
```

```text output
X
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```excel run
A1: =POLYGON({0,0;200,0})
```

```text output
X
```

## Excel XLL

### Get a result

The XLL has no TRAPEZOID function, so this formula gives the four corners of the same trapezoid to POLYGON.

```xll run
A1: =POLYGON({0,0;200,0;150,150;50,150})
```

```text output
X
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```xll run
A1: =POLYGON({0,0;200,0})
```

```text output
X
```

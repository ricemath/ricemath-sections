# Triangle

Triangle is a flat shape with three straight sides and a horizontal base.
It calculates the area, the centroid and the second moments of the section.
The inputs are the base, the height and the apex offset, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a triangle with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```rust run
use ricemath_sections::{Triangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Triangle::new(100.0_f64, 150.0, 30.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=7500 cx=43.333333333333336 cy=50
ixx=9375000 iyy=3291666.6666666665 ixy=-1250000
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::Triangle;

fn main() {
    match Triangle::new(100.0_f64, 0.0, 30.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "height", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same triangle in f32.

```rust run
use ricemath_sections::{Triangle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Triangle::new(100.0_f32, 150.0, 30.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=7500 cx=43.333332 cy=50
ixx=9375000 iyy=3291666.8 ixy=-1250000
```

## C

### Get a result

This program calls `rm_sections_triangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_triangle(100, 150, 30, &s, NULL);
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
area=7500 cx=43.333333333333336 cy=50
ixx=9375000 iyy=3291666.6666666665 ixy=-1250000
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_triangle(100, 0, 30, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=513 invalid_input field=height reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_triangle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_triangle_f32(100.0F, 150.0F, 30.0F, &s, NULL);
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
area=7500 cx=43.3333321 cy=50
ixx=9375000 iyy=3291666.75 ixy=-1250000
```

## Python

### Get a result

This program calls `triangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```python run
import pyrmathsections as sections

s = sections.triangle(100.0, 150.0, 30.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=7500.0 cx=43.333333333333336 cy=50.0
ixx=9375000.0 iyy=3291666.6666666665 ixy=-1250000.0
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.triangle(100.0, 0.0, 30.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=height reason=must be finite and greater than 0
```

### Use f32

This program calls `triangle_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.triangle_f32(100.0, 150.0, 30.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=7500 cx=43.3333321 cy=50
ixx=9375000 iyy=3291666.75 ixy=-1250000
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.triangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.triangle(100, 150, 30);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=7500 cx=43.333333333333336 cy=50
ixx=9375000 iyy=3291666.6666666665 ixy=-1250000
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.triangle(100, 0, 30);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=height reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.triangle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.triangle(100, 150, 30);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=7500 cx=43.33333206176758 cy=50
ixx=9375000 iyy=3291666.75 ixy=-1250000
```

## Go

### Get a result

This program calls `NewTriangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewTriangle(100.0, 150.0, 30.0)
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
area=7500 cx=43.333333333333336 cy=50
ixx=9.375e+06 iyy=3.2916666666666665e+06 ixy=-1.25e+06
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewTriangle(100.0, 0.0, 30.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=height reason=must be finite and greater than 0
```

### Use f32

This program calls `NewTriangle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewTriangle[float32](100, 150, 30)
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
area=7500 cx=43.333332 cy=50
ixx=9.375e+06 iyy=3.2916668e+06 ixy=-1.25e+06
```

## Perl

### Get a result

This program calls `triangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(triangle);

my $s = triangle( 100, 150, 30 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=7500 cx=43.3333333333333 cy=50
ixx=9375000 iyy=3291666.66666667 ixy=-1250000
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(triangle);

my $ok = eval { triangle( 100, 0, 30 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=height reason=must be finite and greater than 0
```

### Use f32

This program calls `triangle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(triangle_f32);

my $s = triangle_f32( 100, 150, 30 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=7500 cx=43.3333321 cy=50
ixx=9375000 iyy=3291666.75 ixy=-1250000
```

## MATLAB

### Get a result

This program calls `ricemath.sections.triangle` with a base of 100 mm, a height of 150 mm and an apex offset of 30 mm.

```matlab run
s = ricemath.sections.triangle(100, 150, 30);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=7500 cx=43.3333333333333 cy=50
ixx=9375000 iyy=3291666.66666667 ixy=-1250000
```

### Read an error

This program gives a height of 0 mm, which is not greater than zero.

```matlab run
[s, err] = ricemath.sections.triangle(100, 0, 30);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=513 field=height
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.triangle(single(100), single(150), single(30));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=7500 cx=43.3333321 cy=50
ixx=9375000 iyy=3291666.75 ixy=-1250000
```

## Excel

### Get a result

The add-in has no TRIANGLE function, so this formula gives the three corners of the same triangle to POLYGON.

```excel run
A1: =POLYGON({0,0;100,0;30,150})
```

```text output
A1: 7500
B1: 43.3333333333333
C1: 50
D1: 9375000
E1: 3291666.66666667
F1: -1250000
G1: 12666666.6666667
H1: 9621833.92039594
I1: 3044832.74627073
J1: 0.194958931965426
K1: 35.3553390593274
L1: 20.9496751499609
M1: 35.8177496415691
N1: 20.1488882944634
O1: 43.3333333333333
P1: 56.6666666666667
Q1: 50
R1: 100
S1: 187500
T1: 93750
U1: 75961.5384615384
V1: 58088.2352941176
W1:
X1:
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```excel run
A1: =POLYGON({0,0;100,0})
```

```text output
A1: #VALUE!
```

## Excel XLL

### Get a result

The XLL has no TRIANGLE function, so this formula gives the three corners of the same triangle to POLYGON.

```xll run
A1: =POLYGON({0,0;100,0;30,150})
```

```text output
A1: 7500
B1: 43.3333333333333
C1: 50
D1: 9375000
E1: 3291666.66666667
F1: -1250000
G1: 12666666.6666667
H1: 9621833.92039594
I1: 3044832.74627073
J1: 0.194958931965426
K1: 35.3553390593274
L1: 20.9496751499609
M1: 35.8177496415691
N1: 20.1488882944634
O1: 43.3333333333333
P1: 56.6666666666667
Q1: 50
R1: 100
S1: 187500
T1: 93750
U1: 75961.5384615384
V1: 58088.2352941176
W1:
X1:
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```xll run
A1: =POLYGON({0,0;100,0})
```

```text output
A1: #NUM!
```

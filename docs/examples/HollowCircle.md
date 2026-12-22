# HollowCircle

HollowCircle is a round pipe with an outer diameter and a wall thickness.
It calculates the area, the centroid and the second moments of the section.
The inputs are the outer diameter and the wall thickness, both in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a pipe with an outer diameter of 100 mm and a wall of 5 mm.

```rust run
use ricemath_sections::{HollowCircle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowCircle::new(100.0_f64, 5.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1492.2565104551518 cx=50 cy=50
ixx=1688115.1774523905 iyy=1688115.1774523905 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```rust run
use ricemath_sections::HollowCircle;

fn main() {
    match HollowCircle::new(100.0_f64, 60.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "thickness", reason: "must be less than half of the dimension it sits in" }
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::{HollowCircle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowCircle::new(100.0_f32, 5.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1492.2566 cx=50 cy=50
ixx=1688115.3 iyy=1688115.3 ixy=0
```

## C

### Get a result

This program calls `rm_sections_hollow_circle` for a pipe with an outer diameter of 100 mm and a wall of 5 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_hollow_circle(100, 5, &s, NULL);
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
area=1492.2565104551518 cx=50 cy=50
ixx=1688115.1774523905 iyy=1688115.1774523905 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_hollow_circle(100, 60, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=513 invalid_input field=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `rm_sections_hollow_circle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_hollow_circle_f32(100.0F, 5.0F, &s, NULL);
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
area=1492.25659 cx=50 cy=50
ixx=1688115.25 iyy=1688115.25 ixy=0
```

## Python

### Get a result

This program calls `hollow_circle` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.hollow_circle(100.0, 5.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=1492.2565104551518 cx=50.0 cy=50.0
ixx=1688115.1774523905 iyy=1688115.1774523905 ixy=0.0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```python run
import pyrmathsections as sections

try:
    sections.hollow_circle(100.0, 60.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `hollow_circle_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.hollow_circle_f32(100.0, 5.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=1492.25659 cx=50 cy=50
ixx=1688115.25 iyy=1688115.25 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.hollowCircle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.hollowCircle(100, 5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1492.2565104551518 cx=50 cy=50
ixx=1688115.1774523905 iyy=1688115.1774523905 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.hollowCircle(100, 60);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `f32.hollowCircle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.hollowCircle(100, 5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1492.256591796875 cx=50 cy=50
ixx=1688115.25 iyy=1688115.25 ixy=0
```

## Go

### Get a result

This program calls `NewHollowCircle` with the same inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	h, err := sections.NewHollowCircle(100.0, 5.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := h.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=1492.2565104551518 cx=50 cy=50
ixx=1.6881151774523905e+06 iyy=1.6881151774523905e+06 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewHollowCircle(100.0, 60.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `NewHollowCircle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	h, err := sections.NewHollowCircle[float32](100, 5)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := h.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=1492.2566 cx=50 cy=50
ixx=1.6881152e+06 iyy=1.6881152e+06 ixy=0
```

## Perl

### Get a result

This program calls `hollow_circle` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_circle);

my $s = hollow_circle( 100, 5 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1492.25651045515 cx=50 cy=50
ixx=1688115.17745239 iyy=1688115.17745239 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_circle);

my $ok = eval { hollow_circle( 100, 60 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `hollow_circle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_circle_f32);

my $s = hollow_circle_f32( 100, 5 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1492.25659 cx=50 cy=50
ixx=1688115.25 iyy=1688115.25 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.hollow_circle` with the same inputs.

```matlab run
s = ricemath.sections.hollow_circle(100, 5);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=1492.25651045515 cx=50 cy=50
ixx=1688115.17745239 iyy=1688115.17745239 ixy=0
```

### Read an error

This program gives a wall of 60 mm, which is not less than half of the 100 mm diameter.

```matlab run
[s, err] = ricemath.sections.hollow_circle(100, 60);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=513 field=thickness
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.hollow_circle(single(100), single(5));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=1492.25659 cx=50 cy=50
ixx=1688115.25 iyy=1688115.25 ixy=0
```

## Excel

### Get a result

The add-in has no HOLLOW_CIRCLE function, so this formula gives to POLYGON the 16 corners of a ring that approximates the section. The outer diameter is 100 mm and the wall is 5 mm.

```excel run
A1: =POLYGON({100.000,50.000;96.194,69.134;85.355,85.355;69.134,96.194;50.000,100.000;30.866,96.194;14.645,85.355;3.806,69.134;0.000,50.000;3.806,30.866;14.645,14.645;30.866,3.806;50.000,0.000;69.134,3.806;85.355,14.645;96.194,30.866;100.000,50.000;95.000,50.000;91.575,32.779;81.820,18.180;67.221,8.425;50.000,5.000;32.779,8.425;18.180,18.180;8.425,32.779;5.000,50.000;8.425,67.221;18.180,81.820;32.779,91.575;50.000,95.000;67.221,91.575;81.820,81.820;91.575,67.221;95.000,50.000})
```

```text output
A1: 1454.06808
B1: 50.0000000000001
C1: 50
D1: 1603182.16338497
E1: 1603182.16338497
F1: 1.01560241697977e-09
G1: 3206364.32676994
H1: 1603182.16338497
I1: 1603182.16338497
J1: -0.951004597371246
K1: 33.2046621514117
L1: 33.2046621514117
M1: 33.2046621514117
N1: 33.2046621514117
O1: 50.0000000000001
P1: 49.9999999999999
Q1: 50
R1: 50
S1: 32063.6432676994
T1: 32063.6432676994
U1: 32063.6432676994
V1: 32063.6432676995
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

The XLL has no HOLLOW_CIRCLE function, so this formula gives to POLYGON the 16 corners of a ring that approximates the section. The outer diameter is 100 mm and the wall is 5 mm.

```xll run
A1: =POLYGON({100.000,50.000;96.194,69.134;85.355,85.355;69.134,96.194;50.000,100.000;30.866,96.194;14.645,85.355;3.806,69.134;0.000,50.000;3.806,30.866;14.645,14.645;30.866,3.806;50.000,0.000;69.134,3.806;85.355,14.645;96.194,30.866;100.000,50.000;95.000,50.000;91.575,32.779;81.820,18.180;67.221,8.425;50.000,5.000;32.779,8.425;18.180,18.180;8.425,32.779;5.000,50.000;8.425,67.221;18.180,81.820;32.779,91.575;50.000,95.000;67.221,91.575;81.820,81.820;91.575,67.221;95.000,50.000})
```

```text output
A1: 1454.06808
B1: 50.0000000000001
C1: 50
D1: 1603182.16338497
E1: 1603182.16338497
F1: 1.01560241697977e-09
G1: 3206364.32676994
H1: 1603182.16338497
I1: 1603182.16338497
J1: -0.951004597371246
K1: 33.2046621514117
L1: 33.2046621514117
M1: 33.2046621514117
N1: 33.2046621514117
O1: 50.0000000000001
P1: 49.9999999999999
Q1: 50
R1: 50
S1: 32063.6432676994
T1: 32063.6432676994
U1: 32063.6432676994
V1: 32063.6432676995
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

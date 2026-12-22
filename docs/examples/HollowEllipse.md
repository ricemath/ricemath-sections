# HollowEllipse

HollowEllipse is an oval tube: an ellipse with a concentric elliptical hole.
It calculates the area, the centroid and the second moments of the section.
The inputs are the outer width and height and the inner width and height, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a tube with an outer size of 200 mm by 100 mm and an inner size of 160 mm by 60 mm.

```rust run
use ricemath_sections::{HollowEllipse, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowEllipse::new(200.0_f64, 100.0, 160.0, 60.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=8168.140899333462 cx=100 cy=50
ixx=8121017.009529615 iyy=27206192.380087607 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```rust run
use ricemath_sections::HollowEllipse;

fn main() {
    match HollowEllipse::new(200.0_f64, 100.0, 240.0, 60.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "inner_width", reason: "must be less than the dimension that holds it" }
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::{HollowEllipse, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowEllipse::new(200.0_f32, 100.0, 160.0, 60.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=8168.141 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## C

### Get a result

This program calls `rm_sections_hollow_ellipse` for a tube with an outer size of 200 mm by 100 mm and an inner size of 160 mm by 60 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_hollow_ellipse(200, 100, 160, 60, &s, NULL);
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
area=8168.1408993334617 cx=100 cy=50
ixx=8121017.0095296148 iyy=27206192.380087607 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_hollow_ellipse(200, 100, 240, 60, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=769 invalid_input field=inner_width reason=must be less than the dimension that holds it
```

### Use f32

This program calls `rm_sections_hollow_ellipse_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_hollow_ellipse_f32(200.0F, 100.0F, 160.0F, 60.0F, &s, NULL);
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
area=8168.14111 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## Python

### Get a result

This program calls `hollow_ellipse` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.hollow_ellipse(200.0, 100.0, 160.0, 60.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=8168.140899333462 cx=100.0 cy=50.0
ixx=8121017.009529615 iyy=27206192.380087607 ixy=0.0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```python run
import pyrmathsections as sections

try:
    sections.hollow_ellipse(200.0, 100.0, 240.0, 60.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=inner_width reason=must be less than the dimension that holds it
```

### Use f32

This program calls `hollow_ellipse_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.hollow_ellipse_f32(200.0, 100.0, 160.0, 60.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=8168.14111 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.hollowEllipse` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.hollowEllipse(200, 100, 160, 60);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=8168.140899333462 cx=100 cy=50
ixx=8121017.009529615 iyy=27206192.380087607 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.hollowEllipse(200, 100, 240, 60);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=inner_width reason=must be less than the dimension that holds it
```

### Use f32

This program calls `f32.hollowEllipse` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.hollowEllipse(200, 100, 160, 60);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=8168.14111328125 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## Go

### Get a result

This program calls `NewHollowEllipse` with the same inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	h, err := sections.NewHollowEllipse(200.0, 100.0, 160.0, 60.0)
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
area=8168.140899333462 cx=100 cy=50
ixx=8.121017009529615e+06 iyy=2.7206192380087607e+07 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewHollowEllipse(200.0, 100.0, 240.0, 60.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=inner_width reason=must be less than the dimension that holds it
```

### Use f32

This program calls `NewHollowEllipse` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	h, err := sections.NewHollowEllipse[float32](200, 100, 160, 60)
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
area=8168.141 cx=100 cy=50
ixx=8.121017e+06 iyy=2.7206194e+07 ixy=0
```

## Perl

### Get a result

This program calls `hollow_ellipse` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_ellipse);

my $s = hollow_ellipse( 200, 100, 160, 60 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=8168.14089933346 cx=100 cy=50
ixx=8121017.00952961 iyy=27206192.3800876 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_ellipse);

my $ok = eval { hollow_ellipse( 200, 100, 240, 60 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=inner_width reason=must be less than the dimension that holds it
```

### Use f32

This program calls `hollow_ellipse_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_ellipse_f32);

my $s = hollow_ellipse_f32( 200, 100, 160, 60 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=8168.14111 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.hollow_ellipse` with the same inputs.

```matlab run
s = ricemath.sections.hollow_ellipse(200, 100, 160, 60);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=8168.14089933346 cx=100 cy=50
ixx=8121017.00952961 iyy=27206192.3800876 ixy=0
```

### Read an error

This program gives an inner width of 240 mm, which is not less than the 200 mm outer width.

```matlab run
[s, err] = ricemath.sections.hollow_ellipse(200, 100, 240, 60);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=769 field=inner_width
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.hollow_ellipse(single(200), single(100), single(160), single(60));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=8168.14111 cx=100 cy=50
ixx=8121017 iyy=27206194 ixy=0
```

## Excel

### Get a result

The add-in has no HOLLOW_ELLIPSE function, so this formula gives to POLYGON the 16 corners of a ring that approximates the section. The outer size is 200 mm by 100 mm and the inner size is 160 mm by 60 mm.

```excel run
A1: =POLYGON({200.000,50.000;192.388,69.134;170.711,85.355;138.268,96.194;100.000,100.000;61.732,96.194;29.289,85.355;7.612,69.134;0.000,50.000;7.612,30.866;29.289,14.645;61.732,3.806;100.000,0.000;138.268,3.806;170.711,14.645;192.388,30.866;200.000,50.000;180.000,50.000;173.910,38.519;156.569,28.787;130.615,22.284;100.000,20.000;69.385,22.284;43.431,28.787;26.090,38.519;20.000,50.000;26.090,61.481;43.431,71.213;69.385,77.716;100.000,80.000;130.615,77.716;156.569,71.213;173.910,61.481;180.000,50.000})
```

```text output
A1: 7959.81542
B1: 100
C1: 50
D1: 7713075.19369639
E1: 25839456.47955
F1: 1.56614987645298e-09
G1: 33552531.6732464
H1: 25839456.47955
I1: 7713075.19369639
J1: 1.5707963267949
K1: 31.1287931878501
L1: 56.9757680906635
M1: 56.9757680906635
N1: 31.1287931878501
O1: 100
P1: 100
Q1: 50
R1: 50
S1: 154261.503873928
T1: 154261.503873928
U1: 258394.5647955
V1: 258394.5647955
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

The XLL has no HOLLOW_ELLIPSE function, so this formula gives to POLYGON the 16 corners of a ring that approximates the section. The outer size is 200 mm by 100 mm and the inner size is 160 mm by 60 mm.

```xll run
A1: =POLYGON({200.000,50.000;192.388,69.134;170.711,85.355;138.268,96.194;100.000,100.000;61.732,96.194;29.289,85.355;7.612,69.134;0.000,50.000;7.612,30.866;29.289,14.645;61.732,3.806;100.000,0.000;138.268,3.806;170.711,14.645;192.388,30.866;200.000,50.000;180.000,50.000;173.910,38.519;156.569,28.787;130.615,22.284;100.000,20.000;69.385,22.284;43.431,28.787;26.090,38.519;20.000,50.000;26.090,61.481;43.431,71.213;69.385,77.716;100.000,80.000;130.615,77.716;156.569,71.213;173.910,61.481;180.000,50.000})
```

```text output
A1: 7959.81542
B1: 100
C1: 50
D1: 7713075.19369639
E1: 25839456.47955
F1: 1.56614987645298e-09
G1: 33552531.6732464
H1: 25839456.47955
I1: 7713075.19369639
J1: 1.5707963267949
K1: 31.1287931878501
L1: 56.9757680906635
M1: 56.9757680906635
N1: 31.1287931878501
O1: 100
P1: 100
Q1: 50
R1: 50
S1: 154261.503873928
T1: 154261.503873928
U1: 258394.5647955
V1: 258394.5647955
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

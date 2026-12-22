# Ellipse

Ellipse is a solid section with an elliptical outline.
It calculates the area, the centroid and the second moments of the section.
The inputs are the width along x and the height along y, both in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates an ellipse with a width of 100 mm and a height of 60 mm.

```rust run
use ricemath_sections::{Ellipse, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Ellipse::new(100.0_f64, 60.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=4712.38898038469 cx=50 cy=30
ixx=1060287.5205865554 iyy=2945243.112740431 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```rust run
use ricemath_sections::Ellipse;

fn main() {
    match Ellipse::new(0.0_f64, 60.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "width", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same ellipse in f32.

```rust run
use ricemath_sections::{Ellipse, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Ellipse::new(100.0_f32, 60.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=4712.389 cx=50 cy=30
ixx=1060287.5 iyy=2945243.3 ixy=0
```

## C

### Get a result

This program calls `rm_sections_ellipse` with a width of 100 mm and a height of 60 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_ellipse(100, 60, &s, NULL);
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
area=4712.3889803846896 cx=50 cy=30
ixx=1060287.5205865554 iyy=2945243.112740431 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_ellipse(0, 60, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=width reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_ellipse_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_ellipse_f32(100.0F, 60.0F, &s, NULL);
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
area=4712.38916 cx=50 cy=30
ixx=1060287.5 iyy=2945243.25 ixy=0
```

## Python

### Get a result

This program calls `ellipse` with a width of 100 mm and a height of 60 mm.

```python run
import pyrmathsections as sections

s = sections.ellipse(100.0, 60.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=4712.38898038469 cx=50.0 cy=30.0
ixx=1060287.5205865554 iyy=2945243.112740431 ixy=0.0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```python run
import pyrmathsections as sections

try:
    sections.ellipse(0.0, 60.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=width reason=must be finite and greater than 0
```

### Use f32

This program calls `ellipse_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.ellipse_f32(100.0, 60.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=4712.38916 cx=50 cy=30
ixx=1060287.5 iyy=2945243.25 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.ellipse` with a width of 100 mm and a height of 60 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.ellipse(100, 60);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=4712.38898038469 cx=50 cy=30
ixx=1060287.5205865554 iyy=2945243.112740431 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.ellipse(0, 60);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=width reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.ellipse` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.ellipse(100, 60);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=4712.38916015625 cx=50 cy=30
ixx=1060287.5 iyy=2945243.25 ixy=0
```

## Go

### Get a result

This program calls `NewEllipse` with a width of 100 mm and a height of 60 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	e, err := sections.NewEllipse(100.0, 60.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := e.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=4712.38898038469 cx=50 cy=30
ixx=1.0602875205865554e+06 iyy=2.945243112740431e+06 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewEllipse(0.0, 60.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=width reason=must be finite and greater than 0
```

### Use f32

This program calls `NewEllipse` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	e, err := sections.NewEllipse[float32](100, 60)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := e.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=4712.389 cx=50 cy=30
ixx=1.0602875e+06 iyy=2.9452432e+06 ixy=0
```

## Perl

### Get a result

This program calls `ellipse` with a width of 100 mm and a height of 60 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(ellipse);

my $s = ellipse( 100, 60 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=4712.38898038469 cx=50 cy=30
ixx=1060287.52058656 iyy=2945243.11274043 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(ellipse);

my $ok = eval { ellipse( 0, 60 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=width reason=must be finite and greater than 0
```

### Use f32

This program calls `ellipse_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(ellipse_f32);

my $s = ellipse_f32( 100, 60 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=4712.38916 cx=50 cy=30
ixx=1060287.5 iyy=2945243.25 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.ellipse` with a width of 100 mm and a height of 60 mm.

```matlab run
s = ricemath.sections.ellipse(100, 60);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=4712.38898038469 cx=50 cy=30
ixx=1060287.52058656 iyy=2945243.11274043 ixy=0
```

### Read an error

This program gives a width of 0 mm, which is not greater than 0.

```matlab run
[s, err] = ricemath.sections.ellipse(0, 60);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=width
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.ellipse(single(100), single(60));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=4712.38916 cx=50 cy=30
ixx=1060287.5 iyy=2945243.25 ixy=0
```

## Excel

### Get a result

The add-in has no ELLIPSE function, so this formula gives POLYGON twelve corners on the outline of the same ellipse.

```excel run
A1: =POLYGON({100,30;93.3,45;75,55.98;50,60;25,55.98;6.699,45;0,30;6.699,15;25,4.019;50,0;75,4.019;93.3,15})
```

```text output
A1: 4499.9372805
B1: 49.9997574447838
C1: 29.9997574451541
D1: 967260.33373432
E1: 2686813.57702531
F1: 0.000139253381853166
G1: 3654073.91075963
H1: 2686813.57702531
I1: 967260.33373432
J1: -1.57079632671391
K1: 14.6611642350677
L1: 24.4351796731192
M1: 24.4351796731192
N1: 14.6611642350677
O1: 49.9997574447838
P1: 50.0002425552162
Q1: 29.9997574451541
R1: 30.0002425548459
S1: 32242.271808453
T1: 32241.750444717
U1: 53736.5322220301
V1: 53736.0108615116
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

The XLL has no ELLIPSE function, so this formula gives POLYGON twelve corners on the outline of the same ellipse.

```xll run
A1: =POLYGON({100,30;93.3,45;75,55.98;50,60;25,55.98;6.699,45;0,30;6.699,15;25,4.019;50,0;75,4.019;93.3,15})
```

```text output
A1: 4499.9372805
B1: 49.9997574447838
C1: 29.9997574451541
D1: 967260.33373432
E1: 2686813.57702531
F1: 0.000139253381853166
G1: 3654073.91075963
H1: 2686813.57702531
I1: 967260.33373432
J1: -1.57079632671391
K1: 14.6611642350677
L1: 24.4351796731192
M1: 24.4351796731192
N1: 14.6611642350677
O1: 49.9997574447838
P1: 50.0002425552162
Q1: 29.9997574451541
R1: 30.0002425548459
S1: 32242.271808453
T1: 32241.750444717
U1: 53736.5322220301
V1: 53736.0108615116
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

# ZShape

ZShape is a Z section with a bottom flange on the left and a top flange on the right.
It calculates the area, the centroid and the second moments of the section.
The inputs are the depth, the flange width, the flange thickness and the web thickness, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a Z section with a depth of 200 mm, a flange width of 80 mm, a flange thickness of 10 mm and a web thickness of 8 mm.

```rust run
use ricemath_sections::{Shape, ZShape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = ZShape::new(200.0_f64, 80.0, 10.0, 8.0)?
        .section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=3040 cx=76 cy=100
ixx=18341333.333333336 iyy=2934613.3333333335 ixy=5472000
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```rust run
use ricemath_sections::{ZShape};

fn main() {
    match ZShape::new(200.0_f64, 80.0, 100.0, 8.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "flange_thickness", reason: "must be less than half of the dimension it sits in" }
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::{Shape, ZShape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = ZShape::new(200.0_f32, 80.0, 10.0, 8.0)?
        .section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.3 ixy=5472000
```

## C

### Get a result

This program calls `rm_sections_z_shape` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_z_shape(200, 80, 10, 8, &s, NULL);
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
area=3040 cx=76 cy=100
ixx=18341333.333333336 iyy=2934613.3333333335 ixy=5472000
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_z_shape(200, 80, 100, 8, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=769 invalid_input field=flange_thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `rm_sections_z_shape_f32` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_z_shape_f32(200.0F, 80.0F, 10.0F, 8.0F, &s, NULL);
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
area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.25 ixy=5472000
```

## Python

### Get a result

This program calls `z_shape` with the same input.

```python run
import pyrmathsections as sections

s = sections.z_shape(200.0, 80.0, 10.0, 8.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=3040.0 cx=76.0 cy=100.0
ixx=18341333.333333336 iyy=2934613.3333333335 ixy=5472000.0
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```python run
import pyrmathsections as sections

try:
    sections.z_shape(200.0, 80.0, 100.0, 8.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=flange_thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `z_shape_f32` with the same input.

```python run
import pyrmathsections as sections

s = sections.z_shape_f32(200.0, 80.0, 10.0, 8.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.25 ixy=5472000
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.zShape` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.zShape(200, 80, 10, 8);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=3040 cx=76 cy=100
ixx=18341333.333333336 iyy=2934613.3333333335 ixy=5472000
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.zShape(200, 80, 100, 8);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=flange_thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `f32.zShape` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.zShape(200, 80, 10, 8);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.25 ixy=5472000
```

## Go

### Get a result

This program calls `NewZShape` with the same input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	z, err := sections.NewZShape(200.0, 80.0, 10.0, 8.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := z.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=3040 cx=76 cy=100
ixx=1.8341333333333336e+07 iyy=2.9346133333333335e+06 ixy=5.472e+06
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewZShape(200.0, 80.0, 100.0, 8.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=flange_thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `NewZShape` with float32 input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	z, err := sections.NewZShape[float32](200, 80, 10, 8)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := z.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=3040 cx=76 cy=100
ixx=1.8341332e+07 iyy=2.9346132e+06 ixy=5.472e+06
```

## Perl

### Get a result

This program calls `z_shape` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(z_shape);

my $s = z_shape( 200, 80, 10, 8 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=3040 cx=76 cy=100
ixx=18341333.3333333 iyy=2934613.33333333 ixy=5472000
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(z_shape);

my $ok = eval { z_shape( 200, 80, 100, 8 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=flange_thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calls `z_shape_f32` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(z_shape_f32);

my $s = z_shape_f32( 200, 80, 10, 8 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.25 ixy=5472000
```

## MATLAB

### Get a result

This program calls `ricemath.sections.z_shape` with the same input.

```matlab run
s = ricemath.sections.z_shape(200, 80, 10, 8);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=3040 cx=76 cy=100
ixx=18341333.3333333 iyy=2934613.33333333 ixy=5472000
```

### Read an error

This program gives a flange thickness of 100 mm, which is not less than half of the 200 mm depth.

```matlab run
[s, err] = ricemath.sections.z_shape(200, 80, 100, 8);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=769 field=flange_thickness
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.z_shape(single(200), single(80), single(10), single(8));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=3040 cx=76 cy=100
ixx=18341332 iyy=2934613.25 ixy=5472000
```

## Excel

### Get a result

This formula gives the eight corners of the same Z section to POLYGON, because the add-in has no Z_SHAPE function.

```excel run
A1: =POLYGON({0,0;80,0;80,190;152,190;152,200;72,200;72,10;0,10})
```

```text output
A1: 3040
B1: 76
C1: 100
D1: 18341333.3333333
E1: 2934613.33333333
F1: 5472000
G1: 21275946.6666667
H1: 20087022.9834093
I1: 1188923.6832574
J1: -0.308815747552781
K1: 77.6745346515403
L1: 31.0698138606161
M1: 81.2869814287976
N1: 19.7760794107677
O1: 76
P1: 76
Q1: 100
R1: 100
S1: 183413.333333333
T1: 183413.333333333
U1: 38613.3333333333
V1: 38613.3333333333
W1:
X1:
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```excel run
A1: =POLYGON({0,0;80,0})
```

```text output
A1: #VALUE!
```

## Excel XLL

### Get a result

This formula gives the eight corners of the same Z section to POLYGON, because the add-in has no Z_SHAPE function.

```xll run
A1: =POLYGON({0,0;80,0;80,190;152,190;152,200;72,200;72,10;0,10})
```

```text output
A1: 3040
B1: 76
C1: 100
D1: 18341333.3333333
E1: 2934613.33333333
F1: 5472000
G1: 21275946.6666667
H1: 20087022.9834093
I1: 1188923.6832574
J1: -0.308815747552781
K1: 77.6745346515403
L1: 31.0698138606161
M1: 81.2869814287976
N1: 19.7760794107677
O1: 76
P1: 76
Q1: 100
R1: 100
S1: 183413.333333333
T1: 183413.333333333
U1: 38613.3333333333
V1: 38613.3333333333
W1:
X1:
```

### Read an error

This formula gives only two corners, so POLYGON shows an error value.

```xll run
A1: =POLYGON({0,0;80,0})
```

```text output
A1: #NUM!
```

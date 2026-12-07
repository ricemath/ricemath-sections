# Angle

Angle is an L section with a horizontal leg and a vertical leg of the same thickness.
It calculates the area, the centroid and the second moments of the section.
The inputs are the horizontal leg, the vertical leg and the thickness, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates an angle with legs of 100 mm and 150 mm and a thickness of 10 mm.

```rust run
use ricemath_sections::{Angle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Angle::new(100.0_f64, 150.0, 10.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026250.0000000002 ixy=-1968750
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```rust run
use ricemath_sections::Angle;

fn main() {
    match Angle::new(100.0_f64, 150.0, 120.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "thickness", reason: "must be less than the dimension that holds it" }
```

### Use f32

This program calculates the same angle in f32.

```rust run
use ricemath_sections::{Angle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Angle::new(100.0_f32, 150.0, 10.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.9 ixy=-1968750
```

## C

### Get a result

This program calls `rm_sections_angle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_angle(100, 150, 10, &s, NULL);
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
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026250.0000000002 ixy=-1968750
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_angle(100, 150, 120, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=769 invalid_input field=thickness reason=must be less than the dimension that holds it
```

### Use f32

This program calls `rm_sections_angle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_angle_f32(100.0F, 150.0F, 10.0F, &s, NULL);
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
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.88 ixy=-1968750
```

## Python

### Get a result

This program calls `angle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```python run
import ricemath_sections as sections

s = sections.angle(100.0, 150.0, 10.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=2400.0 cx=23.75 cy=48.75
ixx=5576250.0 iyy=2026250.0000000002 ixy=-1968750.0
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```python run
import ricemath_sections as sections

try:
    sections.angle(100.0, 150.0, 120.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=thickness reason=must be less than the dimension that holds it
```

### Use f32

This program calls `angle_f32` with the same inputs.

```python run
import ricemath_sections as sections

s = sections.angle_f32(100.0, 150.0, 10.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.88 ixy=-1968750
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.angle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.angle(100, 150, 10);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026250.0000000002 ixy=-1968750
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.angle(100, 150, 120);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=thickness reason=must be less than the dimension that holds it
```

### Use f32

This program calls `f32.angle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.angle(100, 150, 10);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.875 ixy=-1968750
```

## Go

### Get a result

This program calls `NewAngle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```go run
package main

import (
	"fmt"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

func main() {
	a, err := sections.NewAngle(100.0, 150.0, 10.0)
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
area=2400 cx=23.75 cy=48.75
ixx=5.57625e+06 iyy=2.0262500000000002e+06 ixy=-1.96875e+06
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```go run
package main

import (
	"errors"
	"fmt"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

func main() {
	_, err := sections.NewAngle(100.0, 150.0, 120.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=thickness reason=must be less than the dimension that holds it
```

### Use f32

This program calls `NewAngle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "github.com/ricemath/ricemath-sections-rust/go"
)

func main() {
	a, err := sections.NewAngle[float32](100, 150, 10)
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
area=2400 cx=23.75 cy=48.75
ixx=5.57625e+06 iyy=2.0262499e+06 ixy=-1.96875e+06
```

## Perl

### Get a result

This program calls `angle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(angle);

my $s = angle( 100, 150, 10 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026250 ixy=-1968750
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(angle);

my $ok = eval { angle( 100, 150, 120 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=thickness reason=must be less than the dimension that holds it
```

### Use f32

This program calls `angle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(angle_f32);

my $s = angle_f32( 100, 150, 10 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.88 ixy=-1968750
```

## MATLAB

### Get a result

This program calls `ricemath.sections.angle` with legs of 100 mm and 150 mm and a thickness of 10 mm.

```matlab run
s = ricemath.sections.angle(100, 150, 10);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026250 ixy=-1968750
```

### Read an error

This program gives a thickness of 120 mm, which is not less than the 100 mm leg.

```matlab run
[s, err] = ricemath.sections.angle(100, 150, 120);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=769 field=thickness
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.angle(single(100), single(150), single(10));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=2400 cx=23.75 cy=48.75
ixx=5576250 iyy=2026249.88 ixy=-1968750
```

## Excel

### Get a result

The add-in has no ANGLE function, so this formula gives the six corners of the same L section to POLYGON.

```excel run
A1: =POLYGON({0,0;100,0;100,10;10,10;10,150;0,150})
```

```text output
A1: 2400
B1: 23.75
C1: 48.75
D1: 5576250
E1: 2026250
F1: -1968750
G1: 7602500
H1: 6452023.76675189
I1: 1150476.23324811
J1: 0.418552477320156
K1: 48.2020487116471
L1: 29.0563389526852
M1: 51.8492356370527
N1: 21.8944078976051
O1: 23.75
P1: 76.25
Q1: 48.75
R1: 101.25
S1: 114384.615384615
T1: 55074.0740740741
U1: 85315.7894736842
V1: 26573.7704918033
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

The XLL has no ANGLE function, so this formula gives the six corners of the same L section to POLYGON.

```xll run
A1: =POLYGON({0,0;100,0;100,10;10,10;10,150;0,150})
```

```text output
A1: 2400
B1: 23.75
C1: 48.75
D1: 5576250
E1: 2026250
F1: -1968750
G1: 7602500
H1: 6452023.76675189
I1: 1150476.23324811
J1: 0.418552477320156
K1: 48.2020487116471
L1: 29.0563389526852
M1: 51.8492356370527
N1: 21.8944078976051
O1: 23.75
P1: 76.25
Q1: 48.75
R1: 101.25
S1: 114384.615384615
T1: 55074.0740740741
U1: 85315.7894736842
V1: 26573.7704918033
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

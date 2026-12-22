# Circle

Circle is a solid round section.
It calculates the area, the centroid and the second moments of the section.
The input is the diameter in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.
## Rust

### Get a result
This program calculates a solid circle with a diameter of 100 mm.

```rust run
use ricemath_sections::{Circle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Circle::new(100.0_f64)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=7853.981633974483 cx=50 cy=50
ixx=4908738.521234052 iyy=4908738.521234052 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```rust run
use ricemath_sections::Circle;

fn main() {
    match Circle::new(-5.0_f64) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "diameter", reason: "must be finite and greater than 0" }
```

### Use f32
This program calculates the same circle in f32.

```rust run
use ricemath_sections::{Circle, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Circle::new(100.0_f32)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=7853.982 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## C

### Get a result
This program calls `rm_sections_circle` with a diameter of 100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_circle(100, &s, NULL);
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
area=7853.981633974483 cx=50 cy=50
ixx=4908738.5212340523 iyy=4908738.5212340523 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_circle(-5, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=diameter reason=must be finite and greater than 0
```

### Use f32
This program calls `rm_sections_circle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_circle_f32(100.0F, &s, NULL);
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
area=7853.98193 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## Python

### Get a result
This program calls `circle` with a diameter of 100 mm.

```python run
import pyrmathsections as sections

s = sections.circle(100.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=7853.981633974483 cx=50.0 cy=50.0
ixx=4908738.521234052 iyy=4908738.521234052 ixy=0.0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```python run
import pyrmathsections as sections

try:
    sections.circle(-5.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=diameter reason=must be finite and greater than 0
```

### Use f32
This program calls `circle_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.circle_f32(100.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=7853.98193 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## JavaScript

### Get a result
This program loads the wasm module and calls `f64.circle` with a diameter of 100 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.circle(100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=7853.981633974483 cx=50 cy=50
ixx=4908738.521234052 iyy=4908738.521234052 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.circle(-5);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=diameter reason=must be finite and greater than 0
```

### Use f32
This program calls `f32.circle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.circle(100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=7853.98193359375 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## Go

### Get a result
This program calls `NewCircle` with a diameter of 100 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircle(100.0)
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
area=7853.981633974483 cx=50 cy=50
ixx=4.908738521234052e+06 iyy=4.908738521234052e+06 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewCircle(-5.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=diameter reason=must be finite and greater than 0
```

### Use f32
This program calls `NewCircle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircle[float32](100.0)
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
area=7853.982 cx=50 cy=50
ixx=4.9087385e+06 iyy=4.9087385e+06 ixy=0
```

## Perl

### Get a result
This program calls `circle` with a diameter of 100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circle);

my $s = circle( 100 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=7853.98163397448 cx=50 cy=50
ixx=4908738.52123405 iyy=4908738.52123405 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circle);

my $ok = eval { circle( -5 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=diameter reason=must be finite and greater than 0
```

### Use f32
This program calls `circle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circle_f32);

my $s = circle_f32( 100 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=7853.98193 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## MATLAB

### Get a result
This program calls `ricemath.sections.circle` with a diameter of 100 mm.

```matlab run
s = ricemath.sections.circle(100);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=7853.98163397448 cx=50 cy=50
ixx=4908738.52123405 iyy=4908738.52123405 ixy=0
```

### Read an error
This program gives a diameter of -5 mm, which is not greater than 0.

```matlab run
[s, err] = ricemath.sections.circle(-5);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=diameter
```

### Use f32
This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.circle(single(100));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=7853.98193 cx=50 cy=50
ixx=4908738.5 iyy=4908738.5 ixy=0
```

## Excel

### Get a result
The add-in has no CIRCLE function, so this formula gives 16 corners of a circle with a diameter of 100 mm to POLYGON.

```excel run
A1: =POLYGON({100.000000,50.000000;96.193977,69.134172;85.355339,85.355339;69.134172,96.193977;50.000000,100.000000;30.865828,96.193977;14.644661,85.355339;3.806023,69.134172;0.000000,50.000000;3.806023,30.865828;14.644661,14.644661;30.865828,3.806023;50.000000,0.000000;69.134172,3.806023;85.355339,14.644661;96.193977,30.865828})
```

```text output
A1: 7653.66871619558
B1: 50
C1: 50
D1: 4662167.81444653
E1: 4662167.81444653
F1: -6.18456397205591e-10
G1: 9324335.62889306
H1: 4662167.81444653
I1: 4662167.81444653
J1: 1.44098151209077
K1: 24.6807936411355
L1: 24.6807936411355
M1: 24.6807936411355
N1: 24.6807936411355
O1: 50
P1: 50
Q1: 50
R1: 50
S1: 93243.3562889305
T1: 93243.3562889305
U1: 93243.3562889306
V1: 93243.3562889306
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
The XLL has no CIRCLE function, so this formula gives 16 corners of a circle with a diameter of 100 mm to POLYGON.

```xll run
A1: =POLYGON({100.000000,50.000000;96.193977,69.134172;85.355339,85.355339;69.134172,96.193977;50.000000,100.000000;30.865828,96.193977;14.644661,85.355339;3.806023,69.134172;0.000000,50.000000;3.806023,30.865828;14.644661,14.644661;30.865828,3.806023;50.000000,0.000000;69.134172,3.806023;85.355339,14.644661;96.193977,30.865828})
```

```text output
A1: 7653.66871619558
B1: 50
C1: 50
D1: 4662167.81444653
E1: 4662167.81444653
F1: -6.18456397205591e-10
G1: 9324335.62889306
H1: 4662167.81444653
I1: 4662167.81444653
J1: 1.44098151209077
K1: 24.6807936411355
L1: 24.6807936411355
M1: 24.6807936411355
N1: 24.6807936411355
O1: 50
P1: 50
Q1: 50
R1: 50
S1: 93243.3562889305
T1: 93243.3562889305
U1: 93243.3562889306
V1: 93243.3562889306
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

# RegularPolygon

RegularPolygon is a polygon with equal sides and equal angles, for example a hexagon bar.
It calculates the area, the centroid and the second moments of the section.
The inputs are the number of sides (3 or more) and the circumradius, in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates a hexagon with a circumradius of 100 mm.

```rust run
use ricemath_sections::{RegularPolygon, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = RegularPolygon::new(6, 100.0_f64)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=25980.762113533157 cx=100 cy=86.60254037844388
ixx=54126587.73652741 iyy=54126587.73652741 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```rust run
use ricemath_sections::RegularPolygon;

fn main() {
    match RegularPolygon::new(2, 100.0_f64) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "sides", reason: "must be at least 3" }
```

### Use f32

This program calculates the same hexagon in f32.

```rust run
use ricemath_sections::{RegularPolygon, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = RegularPolygon::new(6, 100.0_f32)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=25980.764 cx=100 cy=86.60255
ixx=54126590 iyy=54126590 ixy=0
```

## C

### Get a result

This program calls `rm_sections_regular_polygon` with 6 sides and a circumradius of 100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_regular_polygon(6, 100, &s, NULL);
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
area=25980.762113533157 cx=100 cy=86.602540378443877
ixx=54126587.736527413 iyy=54126587.736527413 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_regular_polygon(2, 100, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=sides reason=must be at least 3
```

### Use f32

This program calls `rm_sections_regular_polygon_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_regular_polygon_f32(6, 100.0F, &s, NULL);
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
area=25980.7637 cx=100 cy=86.6025467
ixx=54126592 iyy=54126592 ixy=0
```

## Python

### Get a result

This program calls `regular_polygon` with 6 sides and a circumradius of 100 mm.

```python run
import pyrmathsections as sections

s = sections.regular_polygon(6, 100.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=25980.762113533157 cx=100.0 cy=86.60254037844388
ixx=54126587.73652741 iyy=54126587.73652741 ixy=0.0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```python run
import pyrmathsections as sections

try:
    sections.regular_polygon(2, 100.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=sides reason=must be at least 3
```

### Use f32

This program calls `regular_polygon_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.regular_polygon_f32(6, 100.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=25980.7637 cx=100 cy=86.6025467
ixx=54126592 iyy=54126592 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.regularPolygon` with 6 sides and a circumradius of 100 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.regularPolygon(6, 100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=25980.762113533157 cx=100 cy=86.60254037844388
ixx=54126587.73652741 iyy=54126587.73652741 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.regularPolygon(2, 100);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=sides reason=must be at least 3
```

### Use f32

This program calls `f32.regularPolygon` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.regularPolygon(6, 100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=25980.763671875 cx=100 cy=86.60254669189453
ixx=54126592 iyy=54126592 ixy=0
```

## Go

### Get a result

This program calls `NewRegularPolygon` with 6 sides and a circumradius of 100 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p, err := sections.NewRegularPolygon(6, 100.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := p.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=25980.762113533157 cx=100 cy=86.60254037844388
ixx=5.412658773652741e+07 iyy=5.412658773652741e+07 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewRegularPolygon(2, 100.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=sides reason=must be at least 3
```

### Use f32

This program calls `NewRegularPolygon` with a float32 circumradius.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p, err := sections.NewRegularPolygon[float32](6, 100)
	if err != nil {
		fmt.Println(err)
		return
	}
	s, err := p.Section()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=25980.764 cx=100 cy=86.60255
ixx=5.412659e+07 iyy=5.412659e+07 ixy=0
```

## Perl

### Get a result

This program calls `regular_polygon` with 6 sides and a circumradius of 100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(regular_polygon);

my $s = regular_polygon( 6, 100 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=25980.7621135332 cx=100 cy=86.6025403784439
ixx=54126587.7365274 iyy=54126587.7365274 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(regular_polygon);

my $ok = eval { regular_polygon( 2, 100 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=sides reason=must be at least 3
```

### Use f32

This program calls `regular_polygon_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(regular_polygon_f32);

my $s = regular_polygon_f32( 6, 100 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=25980.7637 cx=100 cy=86.6025467
ixx=54126592 iyy=54126592 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.regular_polygon` with 6 sides and a circumradius of 100 mm.

```matlab run
s = ricemath.sections.regular_polygon(6, 100);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=25980.7621135332 cx=100 cy=86.6025403784439
ixx=54126587.7365274 iyy=54126587.7365274 ixy=0
```

### Read an error

This program gives 2 sides, which is less than the 3 sides that a polygon needs.

```matlab run
[s, err] = ricemath.sections.regular_polygon(2, 100);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=sides
```

### Use f32

This program gives a single circumradius, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.regular_polygon(6, single(100));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=25980.7637 cx=100 cy=86.6025467
ixx=54126592 iyy=54126592 ixy=0
```

## Excel

### Get a result

The add-in has no REGULAR_POLYGON function, so this formula gives the six corners of a hexagon to POLYGON.

```excel run
A1: =POLYGON({100,0;50,86.6025403784;-50,86.6025403784;-100,0;-50,-86.6025403784;50,-86.6025403784})
```

```text output
A1: 25980.76211352
B1: 0
C1: 0
D1: 54126587.7364452
E1: 54126587.7365
F1: 4.96705373128255e-09
G1: 108253175.472945
H1: 54126587.7365
I1: 54126587.7364452
J1: -1.57070573477704
K1: 45.6435464587407
L1: 45.6435464587638
M1: 45.6435464587638
N1: 45.6435464587407
O1: 100
P1: 100
Q1: 86.6025403784
R1: 86.6025403784
S1: 624999.999999367
T1: 624999.999999367
U1: 541265.877365
V1: 541265.877365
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

The XLL has no REGULAR_POLYGON function, so this formula gives the six corners of a hexagon to POLYGON.

```xll run
A1: =POLYGON({100,0;50,86.6025403784;-50,86.6025403784;-100,0;-50,-86.6025403784;50,-86.6025403784})
```

```text output
A1: 25980.76211352
B1: 0
C1: 0
D1: 54126587.7364452
E1: 54126587.7365
F1: 4.96705373128255e-09
G1: 108253175.472945
H1: 54126587.7365
I1: 54126587.7364452
J1: -1.57070573477704
K1: 45.6435464587407
L1: 45.6435464587638
M1: 45.6435464587638
N1: 45.6435464587407
O1: 100
P1: 100
Q1: 86.6025403784
R1: 86.6025403784
S1: 624999.999999367
T1: 624999.999999367
U1: 541265.877365
V1: 541265.877365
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

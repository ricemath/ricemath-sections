# polygon

Polygon is a function that calculates the section of any simple polygon.
It uses the corner points in order along the boundary and closes the last edge by itself.
The inputs are at least three corners with x and y in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates the section of a rectangle of 100 mm by 200 mm from its four corners.

```rust run
use ricemath_sections::{polygon};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = polygon(&[[0.0_f64, 0.0], [100.0, 0.0], [100.0, 200.0], [0.0, 200.0]])?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=20000 cx=50 cy=100
ixx=66666666.66666666 iyy=16666666.666666664 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```rust run
use ricemath_sections::{polygon};

fn main() {
    match polygon(&[[0.0_f64, 0.0], [100.0, 0.0]]) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
TooFewVertices { count: 2 }
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::{polygon};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = polygon(&[[0.0_f32, 0.0], [100.0, 0.0], [100.0, 200.0], [0.0, 200.0]])?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=20000 cx=50 cy=100
ixx=66666670 iyy=16666668 ixy=0
```

## C

### Get a result

This program calls `rm_sections_polygon` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double xy[] = {0, 0, 100, 0, 100, 200, 0, 200};
    rm_sections_section s;
    int32_t status = rm_sections_polygon(xy, 4, &s, NULL);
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
area=20000 cx=50 cy=100
ixx=66666666.666666657 iyy=16666666.666666664 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double xy[] = {0, 0, 100, 0};
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_polygon(xy, 2, &s, &d);
    printf("status=%d %s found=%llu\n", (int)status, rm_sections_error_kind_name(status), (unsigned long long)d.found);
    return 0;
}
```

```text output
status=2 too_few_vertices found=2
```

### Use f32

This program calls `rm_sections_polygon_f32` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const float xy[] = {0.0F, 0.0F, 100.0F, 0.0F, 100.0F, 200.0F, 0.0F, 200.0F};
    rm_sections_section_f32 s;
    int32_t status = rm_sections_polygon_f32(xy, 4, &s, NULL);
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
area=20000 cx=50 cy=100
ixx=66666672 iyy=16666668 ixy=0
```

## Python

### Get a result

This program calls `polygon` with the same input.

```python run
import pyrmathsections as sections

s = sections.polygon([(0.0, 0.0), (100.0, 0.0), (100.0, 200.0), (0.0, 200.0)])
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=20000.0 cx=50.0 cy=100.0
ixx=66666666.66666666 iyy=16666666.666666664 ixy=0.0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```python run
import pyrmathsections as sections

try:
    sections.polygon([(0.0, 0.0), (100.0, 0.0)])
except sections.TooFewVerticesError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"count={error.count}")
```

```text output
TooFewVerticesError: status=2 too_few_vertices
count=2
```

### Use f32

This program calls `polygon_f32` with the same input.

```python run
import pyrmathsections as sections

s = sections.polygon_f32([(0.0, 0.0), (100.0, 0.0), (100.0, 200.0), (0.0, 200.0)])
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=20000 cx=50 cy=100
ixx=66666672 iyy=16666668 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.polygon` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.polygon([[0, 0], [100, 0], [100, 200], [0, 200]]);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=20000 cx=50 cy=100
ixx=66666666.66666666 iyy=16666666.666666664 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.polygon([[0, 0], [100, 0]]);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} count=${e.count}`);
}
```

```text output
SectionsError: status=2 code=too_few_vertices count=2
```

### Use f32

This program calls `f32.polygon` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.polygon([[0, 0], [100, 0], [100, 200], [0, 200]]);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=20000 cx=50 cy=100
ixx=66666672 iyy=16666668 ixy=0
```

## Go

### Get a result

This program calls `Polygon` with the same input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	s, err := sections.Polygon([][2]float64{{0, 0}, {100, 0}, {100, 200}, {0, 200}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=20000 cx=50 cy=100
ixx=6.666666666666666e+07 iyy=1.6666666666666664e+07 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.Polygon([][2]float64{{0, 0}, {100, 0}})
	var bad *sections.TooFewVerticesError
	if errors.As(err, &bad) {
		fmt.Printf("TooFewVerticesError: count=%d\n", bad.Count)
	}
}
```

```text output
TooFewVerticesError: count=2
```

### Use f32

This program calls `Polygon` with float32 input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	s, err := sections.Polygon([][2]float32{{0, 0}, {100, 0}, {100, 200}, {0, 200}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%v cx=%v cy=%v\n", s.Area, s.Cx, s.Cy)
	fmt.Printf("ixx=%v iyy=%v ixy=%v\n", s.Ixx, s.Iyy, s.Ixy)
}
```

```text output
area=20000 cx=50 cy=100
ixx=6.666667e+07 iyy=1.6666668e+07 ixy=0
```

## Perl

### Get a result

This program calls `polygon` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon);

my $s = polygon( [ [ 0, 0 ], [ 100, 0 ], [ 100, 200 ], [ 0, 200 ] ] );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=20000 cx=50 cy=100
ixx=66666666.6666667 iyy=16666666.6666667 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon);

my $ok = eval { polygon( [ [ 0, 0 ], [ 100, 0 ] ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s found=%s\n", ref $error, $error->kind_name, $error->found;
}
```

```text output
Math::RiceMath::Sections::Error::TooFewVertices: kind=too_few_vertices found=2
```

### Use f32

This program calls `polygon_f32` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon_f32);

my $s = polygon_f32( [ [ 0, 0 ], [ 100, 0 ], [ 100, 200 ], [ 0, 200 ] ] );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=20000 cx=50 cy=100
ixx=66666672 iyy=16666668 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.polygon` with the same input.

```matlab run
s = ricemath.sections.polygon([0 0 100 0 100 200 0 200]);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=20000 cx=50 cy=100
ixx=66666666.6666667 iyy=16666666.6666667 ixy=0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```matlab run
[s, err] = ricemath.sections.polygon([0 0 100 0]);
fprintf('empty=%d kind=%s code=%d\n', isempty(s), err.kind_name, err.code);
```

```text output
empty=1 kind=too_few_vertices code=2
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.polygon(single([0 0 100 0 100 200 0 200]));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=20000 cx=50 cy=100
ixx=66666672 iyy=16666668 ixy=0
```

## Excel

### Get a result

This formula gives the four corners of a 100 mm by 200 mm rectangle to POLYGON.

```excel run
A1: =POLYGON({0,0;100,0;100,200;0,200})
```

```text output
A1: 20000
B1: 50
C1: 100
D1: 66666666.6666667
E1: 16666666.6666667
F1: 0
G1: 83333333.3333333
H1: 66666666.6666667
I1: 16666666.6666667
J1: 0
K1: 57.7350269189626
L1: 28.8675134594813
M1: 57.7350269189626
N1: 28.8675134594813
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 666666.666666667
T1: 666666.666666667
U1: 333333.333333333
V1: 333333.333333333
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

This formula gives the four corners of a 100 mm by 200 mm rectangle to POLYGON.

```xll run
A1: =POLYGON({0,0;100,0;100,200;0,200})
```

```text output
A1: 20000
B1: 50
C1: 100
D1: 66666666.6666667
E1: 16666666.6666667
F1: 0
G1: 83333333.3333333
H1: 66666666.6666667
I1: 16666666.6666667
J1: 0
K1: 57.7350269189626
L1: 28.8675134594813
M1: 57.7350269189626
N1: 28.8675134594813
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 666666.666666667
T1: 666666.666666667
U1: 333333.333333333
V1: 333333.333333333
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

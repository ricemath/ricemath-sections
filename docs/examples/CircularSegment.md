# CircularSegment

CircularSegment is a solid cap of a disc that a straight chord cuts off. It calculates the area, the centroid and the second moments of the section.
The inputs are the radius in one length unit (here mm) and the half angle in radians.
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates the section with a radius of 50 mm and a half angle of 0.5 rad.

```rust run
use ricemath_sections::{CircularSegment, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = CircularSegment::new(50.0_f64, 0.5)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=198.1612689901294 cx=23.971276930210152 cy=2.4616662257325457
ixx=510.46724415875633 iyy=23115.82660970177 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```rust run
use ricemath_sections::CircularSegment;

fn main() {
    match CircularSegment::new(-50.0_f64, 0.5) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "radius", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same section in f32.

```rust run
use ricemath_sections::{CircularSegment, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = CircularSegment::new(50.0_f32, 0.5)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=198.16129 cx=23.971277 cy=2.461666
ixx=510.46716 iyy=23115.824 ixy=0
```

## C

### Get a result

This program calls `rm_sections_circular_segment` with a radius of 50 mm and a half angle of 0.5 rad.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_circular_segment(50, 0.5, &s, NULL);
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
area=198.1612689901294 cx=23.971276930210152 cy=2.4616662257325457
ixx=510.46724415875633 iyy=23115.826609701769 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_circular_segment(-50, 0.5, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_circular_segment_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_circular_segment_f32(50.0F, 0.5F, &s, NULL);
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
area=198.161285 cx=23.9712772 cy=2.46166611
ixx=510.467163 iyy=23115.8242 ixy=0
```

## Python

### Get a result

This program calls `circular_segment` with a radius of 50 mm and a half angle of 0.5 rad.

```python run
import pyrmathsections as sections

s = sections.circular_segment(50.0, 0.5)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=198.1612689901294 cx=23.971276930210152 cy=2.4616662257325457
ixx=510.46724415875633 iyy=23115.82660970177 ixy=0.0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```python run
import pyrmathsections as sections

try:
    sections.circular_segment(-50.0, 0.5)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `circular_segment_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.circular_segment_f32(50.0, 0.5)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=198.161285 cx=23.9712772 cy=2.46166611
ixx=510.467163 iyy=23115.8242 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.circularSegment` with a radius of 50 mm and a half angle of 0.5 rad.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.circularSegment(50, 0.5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=198.1612689901294 cx=23.971276930210152 cy=2.4616662257325457
ixx=510.46724415875633 iyy=23115.82660970177 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.circularSegment(-50, 0.5);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.circularSegment` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.circularSegment(50, 0.5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=198.16128540039062 cx=23.971277236938477 cy=2.4616661071777344
ixx=510.4671630859375 iyy=23115.82421875 ixy=0
```

## Go

### Get a result

This program calls `NewCircularSegment` with a radius of 50 mm and a half angle of 0.5 rad.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircularSegment(50.0, 0.5)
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
area=198.1612689901294 cx=23.971276930210152 cy=2.4616662257325457
ixx=510.46724415875633 iyy=23115.82660970177 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewCircularSegment(-50.0, 0.5)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `NewCircularSegment` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircularSegment[float32](50.0, 0.5)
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
area=198.16129 cx=23.971277 cy=2.461666
ixx=510.46716 iyy=23115.824 ixy=0
```

## Perl

### Get a result

This program calls `circular_segment` with a radius of 50 mm and a half angle of 0.5 rad.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_segment);

my $s = circular_segment( 50, 0.5 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=198.161268990129 cx=23.9712769302102 cy=2.46166622573255
ixx=510.467244158756 iyy=23115.8266097018 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_segment);

my $ok = eval { circular_segment( -50, 0.5 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `circular_segment_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_segment_f32);

my $s = circular_segment_f32( 50, 0.5 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=198.161285 cx=23.9712772 cy=2.46166611
ixx=510.467163 iyy=23115.8242 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.circular_segment` with a radius of 50 mm and a half angle of 0.5 rad.

```matlab run
s = ricemath.sections.circular_segment(50, 0.5);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=198.161268990129 cx=23.9712769302102 cy=2.46166622573255
ixx=510.467244158756 iyy=23115.8266097018 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```matlab run
[s, err] = ricemath.sections.circular_segment(-50, 0.5);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=radius
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.circular_segment(single(50), single(0.5));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=198.161285 cx=23.9712772 cy=2.46166611
ixx=510.467163 iyy=23115.8242 ixy=0
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.CIRCULAR_SEGMENT(50,0.5)
```

```text output
A1: 198.161268990129
B1: 23.9712769302102
C1: 2.46166622573255
D1: 510.467244158756
E1: 23115.8266097018
F1: 0
G1: 23626.2938538605
H1: 23115.8266097018
I1: 510.467244158756
J1: 1.5707963267949
K1: 1.6049982097212
L1: 10.8005364452415
M1: 10.8005364452415
N1: 1.6049982097212
O1: 23.9712769302102
P1: 23.9712769302102
Q1: 2.46166622573255
R1: 3.65920567974882
S1: 207.366554743566
T1: 139.502200432143
U1: 964.313527268533
V1: 964.313527268533
W1:
X1: 1796.81400681613
```

### Read an error

This formula gives a radius of -50 mm, which is not greater than 0.

```excel run
A1: =SECTIONS.CIRCULAR_SEGMENT(-50,0.5)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.CIRCULAR_SEGMENT_F32(50,0.5)
```

```text output
A1: 198.161285400391
B1: 23.9712772369385
C1: 2.46166610717773
D1: 510.467163085938
E1: 23115.82421875
F1: 0
G1: 23626.291015625
H1: 23115.82421875
I1: 510.467163085938
J1: 1.57079637050629
K1: 1.60499799251556
L1: 10.8005352020264
M1: 10.8005352020264
N1: 1.60499799251556
O1: 23.9712772369385
P1: 23.9712772369385
Q1: 2.46166610717773
R1: 3.6592059135437
S1: 207.36653137207
T1: 139.502166748047
U1: 964.313415527344
V1: 964.313415527344
W1:
X1: 1796.81408691406
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.CIRCULAR_SEGMENT(50,0.5)
```

```text output
A1: 198.161268990129
B1: 23.9712769302102
C1: 2.46166622573255
D1: 510.467244158756
E1: 23115.8266097018
F1: 0
G1: 23626.2938538605
H1: 23115.8266097018
I1: 510.467244158756
J1: 1.5707963267949
K1: 1.6049982097212
L1: 10.8005364452415
M1: 10.8005364452415
N1: 1.6049982097212
O1: 23.9712769302102
P1: 23.9712769302102
Q1: 2.46166622573255
R1: 3.65920567974882
S1: 207.366554743566
T1: 139.502200432143
U1: 964.313527268533
V1: 964.313527268533
W1:
X1: 1796.81400681613
```

### Read an error

This formula gives a radius of -50 mm, which is not greater than 0.

```xll run
A1: =SECTIONS.CIRCULAR_SEGMENT(-50,0.5)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.CIRCULAR_SEGMENT_F32(50,0.5)
```

```text output
A1: 198.161285400391
B1: 23.9712772369385
C1: 2.46166610717773
D1: 510.467163085938
E1: 23115.82421875
F1: 0
G1: 23626.291015625
H1: 23115.82421875
I1: 510.467163085938
J1: 1.57079637050629
K1: 1.60499799251556
L1: 10.8005352020264
M1: 10.8005352020264
N1: 1.60499799251556
O1: 23.9712772369385
P1: 23.9712772369385
Q1: 2.46166610717773
R1: 3.6592059135437
S1: 207.36653137207
T1: 139.502166748047
U1: 964.313415527344
V1: 964.313415527344
W1:
X1: 1796.81408691406
```

# CircularSector

CircularSector is a solid pie slice of a disc. It calculates the area, the centroid and the second moments of the section.
The inputs are the radius in one length unit (here mm) and the half angle in radians.
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.

## Rust

### Get a result

This program calculates the section with a radius of 50 mm and a half angle of 0.5 rad.

```rust run
use ricemath_sections::{CircularSector, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = CircularSector::new(50.0_f64, 0.5)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1250 cx=23.971276930210152 cy=31.961702573613536
ixx=161711.1676260014 iyy=123850.79311883086 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```rust run
use ricemath_sections::CircularSector;

fn main() {
    match CircularSector::new(-50.0_f64, 0.5) {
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
use ricemath_sections::{CircularSector, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = CircularSector::new(50.0_f32, 0.5)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1250 cx=23.971277 cy=31.961702
ixx=161711.13 iyy=123850.81 ixy=0
```

## C

### Get a result

This program calls `rm_sections_circular_sector` with a radius of 50 mm and a half angle of 0.5 rad.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_circular_sector(50, 0.5, &s, NULL);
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
area=1250 cx=23.971276930210152 cy=31.961702573613536
ixx=161711.16762600141 iyy=123850.79311883086 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_circular_sector(-50, 0.5, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_circular_sector_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_circular_sector_f32(50.0F, 0.5F, &s, NULL);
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
area=1250 cx=23.9712772 cy=31.9617023
ixx=161711.125 iyy=123850.812 ixy=0
```

## Python

### Get a result

This program calls `circular_sector` with a radius of 50 mm and a half angle of 0.5 rad.

```python run
import pyrmathsections as sections

s = sections.circular_sector(50.0, 0.5)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=1250.0 cx=23.971276930210152 cy=31.961702573613536
ixx=161711.1676260014 iyy=123850.79311883086 ixy=0.0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```python run
import pyrmathsections as sections

try:
    sections.circular_sector(-50.0, 0.5)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `circular_sector_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.circular_sector_f32(50.0, 0.5)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=1250 cx=23.9712772 cy=31.9617023
ixx=161711.125 iyy=123850.812 ixy=0
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.circularSector` with a radius of 50 mm and a half angle of 0.5 rad.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.circularSector(50, 0.5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1250 cx=23.971276930210152 cy=31.961702573613536
ixx=161711.1676260014 iyy=123850.79311883086 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.circularSector(-50, 0.5);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=radius reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.circularSector` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.circularSector(50, 0.5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1250 cx=23.971277236938477 cy=31.961702346801758
ixx=161711.125 iyy=123850.8125 ixy=0
```

## Go

### Get a result

This program calls `NewCircularSector` with a radius of 50 mm and a half angle of 0.5 rad.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircularSector(50.0, 0.5)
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
area=1250 cx=23.971276930210152 cy=31.961702573613536
ixx=161711.1676260014 iyy=123850.79311883086 ixy=0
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
	_, err := sections.NewCircularSector(-50.0, 0.5)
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

This program calls `NewCircularSector` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewCircularSector[float32](50.0, 0.5)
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
area=1250 cx=23.971277 cy=31.961702
ixx=161711.12 iyy=123850.81 ixy=0
```

## Perl

### Get a result

This program calls `circular_sector` with a radius of 50 mm and a half angle of 0.5 rad.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_sector);

my $s = circular_sector( 50, 0.5 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1250 cx=23.9712769302102 cy=31.9617025736135
ixx=161711.167626001 iyy=123850.793118831 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_sector);

my $ok = eval { circular_sector( -50, 0.5 ); 1 };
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

This program calls `circular_sector_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(circular_sector_f32);

my $s = circular_sector_f32( 50, 0.5 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1250 cx=23.9712772 cy=31.9617023
ixx=161711.125 iyy=123850.812 ixy=0
```

## MATLAB

### Get a result

This program calls `ricemath.sections.circular_sector` with a radius of 50 mm and a half angle of 0.5 rad.

```matlab run
s = ricemath.sections.circular_sector(50, 0.5);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=1250 cx=23.9712769302102 cy=31.9617025736135
ixx=161711.167626001 iyy=123850.793118831 ixy=0
```

### Read an error

This program gives a radius of -50 mm, which is not greater than 0.

```matlab run
[s, err] = ricemath.sections.circular_sector(-50, 0.5);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=radius
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.circular_sector(single(50), single(0.5));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=1250 cx=23.9712772 cy=31.9617023
ixx=161711.125 iyy=123850.812 ixy=0
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.CIRCULAR_SECTOR(50,0.5)
```

```text output
A1: 1250
B1: 23.9712769302102
C1: 31.9617025736135
D1: 161711.167626001
E1: 123850.793118831
F1: 0
G1: 285561.960744832
H1: 161711.167626001
I1: 123850.793118831
J1: 0
K1: 11.3740465139194
L1: 9.95392558215424
M1: 11.3740465139194
N1: 9.95392558215424
O1: 23.9712769302102
P1: 23.9712769302102
Q1: 31.9617025736135
R1: 18.0382974263865
S1: 5059.5292054155
T1: 8964.87976683708
U1: 5166.63311176161
V1: 5166.63311176161
W1:
X1: 10201.4531758023
```

### Read an error

This formula gives a radius of -50 mm, which is not greater than 0.

```excel run
A1: =SECTIONS.CIRCULAR_SECTOR(-50,0.5)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.CIRCULAR_SECTOR_F32(50,0.5)
```

```text output
A1: 1250
B1: 23.9712772369385
C1: 31.9617023468018
D1: 161711.125
E1: 123850.8125
F1: 0
G1: 285561.9375
H1: 161711.125
I1: 123850.8125
J1: 0
K1: 11.374044418335
L1: 9.95392608642578
M1: 11.374044418335
N1: 9.95392608642578
O1: 23.9712772369385
P1: 23.9712772369385
Q1: 31.9617023468018
R1: 18.0382976531982
S1: 5059.52783203125
T1: 8964.876953125
U1: 5166.6337890625
V1: 5166.6337890625
W1:
X1: 10201.4541015625
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.CIRCULAR_SECTOR(50,0.5)
```

```text output
A1: 1250
B1: 23.9712769302102
C1: 31.9617025736135
D1: 161711.167626001
E1: 123850.793118831
F1: 0
G1: 285561.960744832
H1: 161711.167626001
I1: 123850.793118831
J1: 0
K1: 11.3740465139194
L1: 9.95392558215424
M1: 11.3740465139194
N1: 9.95392558215424
O1: 23.9712769302102
P1: 23.9712769302102
Q1: 31.9617025736135
R1: 18.0382974263865
S1: 5059.5292054155
T1: 8964.87976683708
U1: 5166.63311176161
V1: 5166.63311176161
W1:
X1: 10201.4531758023
```

### Read an error

This formula gives a radius of -50 mm, which is not greater than 0.

```xll run
A1: =SECTIONS.CIRCULAR_SECTOR(-50,0.5)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.CIRCULAR_SECTOR_F32(50,0.5)
```

```text output
A1: 1250
B1: 23.9712772369385
C1: 31.9617023468018
D1: 161711.125
E1: 123850.8125
F1: 0
G1: 285561.9375
H1: 161711.125
I1: 123850.8125
J1: 0
K1: 11.374044418335
L1: 9.95392608642578
M1: 11.374044418335
N1: 9.95392608642578
O1: 23.9712772369385
P1: 23.9712772369385
Q1: 31.9617023468018
R1: 18.0382976531982
S1: 5059.52783203125
T1: 8964.876953125
U1: 5166.6337890625
V1: 5166.6337890625
W1:
X1: 10201.4541015625
```

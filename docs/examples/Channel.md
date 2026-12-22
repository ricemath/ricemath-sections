# Channel

Channel is a C section with a web on the left and two flanges to the right.
It calculates the area, the centroid and the second moments of the section.
The inputs are the depth, the flange width, the flange thickness and the web thickness, all in one length unit (here mm).
The result is a section record: area in mm², centroid in mm, second moments in mm⁴.
## Rust

### Get a result
This program calculates a channel with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```rust run
use ricemath_sections::{Channel, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Channel::new(100.0_f64, 50.0, 8.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1304 cx=16.496932515337424 cy=50
ixx=1993418.6666666667 iyy=317832.65439672803 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```rust run
use ricemath_sections::Channel;

fn main() {
    match Channel::new(100.0_f64, 50.0, 8.0, 60.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "web_thickness", reason: "must be less than the dimension that holds it" }
```

### Use f32
This program calculates the same channel in f32.

```rust run
use ricemath_sections::{Channel, Shape};

fn main() -> Result<(), ricemath_sections::Error> {
    let s = Channel::new(100.0_f32, 50.0, 8.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```

```text output
area=1304 cx=16.496933 cy=50
ixx=1993418.6 iyy=317832.66 ixy=0
```

## C

### Get a result
This program calls `rm_sections_channel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_channel(100, 50, 8, 6, &s, NULL);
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
area=1304 cx=16.496932515337424 cy=50
ixx=1993418.6666666667 iyy=317832.65439672803 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_channel(100, 50, 8, 60, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=1025 invalid_input field=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `rm_sections_channel_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_channel_f32(100.0F, 50.0F, 8.0F, 6.0F, &s, NULL);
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
area=1304 cx=16.496933 cy=50
ixx=1993418.62 iyy=317832.656 ixy=0
```

## Python

### Get a result
This program calls `channel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```python run
import pyrmathsections as sections

s = sections.channel(100.0, 50.0, 8.0, 6.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```

```text output
area=1304.0 cx=16.496932515337424 cy=50.0
ixx=1993418.6666666667 iyy=317832.65439672803 ixy=0.0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```python run
import pyrmathsections as sections

try:
    sections.channel(100.0, 50.0, 8.0, 60.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `channel_f32` with the same inputs.

```python run
import pyrmathsections as sections

s = sections.channel_f32(100.0, 50.0, 8.0, 6.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```

```text output
area=1304 cx=16.496933 cy=50
ixx=1993418.62 iyy=317832.656 ixy=0
```

## JavaScript

### Get a result
This program loads the wasm module and calls `f64.channel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.channel(100, 50, 8, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1304 cx=16.496932515337424 cy=50
ixx=1993418.6666666667 iyy=317832.65439672803 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.channel(100, 50, 8, 60);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `f32.channel` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.channel(100, 50, 8, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```

```text output
area=1304 cx=16.496932983398438 cy=50
ixx=1993418.625 iyy=317832.65625 ixy=0
```

## Go

### Get a result
This program calls `NewChannel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewChannel(100.0, 50.0, 8.0, 6.0)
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
area=1304 cx=16.496932515337424 cy=50
ixx=1.9934186666666667e+06 iyy=317832.65439672803 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.NewChannel(100.0, 50.0, 8.0, 60.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `NewChannel` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	a, err := sections.NewChannel[float32](100.0, 50.0, 8.0, 6.0)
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
area=1304 cx=16.496933 cy=50
ixx=1.9934186e+06 iyy=317832.66 ixy=0
```

## Perl

### Get a result
This program calls `channel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(channel);

my $s = channel( 100, 50, 8, 6 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1304 cx=16.4969325153374 cy=50
ixx=1993418.66666667 iyy=317832.654396728 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(channel);

my $ok = eval { channel( 100, 50, 8, 60 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `channel_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(channel_f32);

my $s = channel_f32( 100, 50, 8, 6 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```

```text output
area=1304 cx=16.496933 cy=50
ixx=1993418.62 iyy=317832.656 ixy=0
```

## MATLAB

### Get a result
This program calls `ricemath.sections.channel` with a depth of 100 mm, a flange width of 50 mm, a flange thickness of 8 mm and a web thickness of 6 mm.

```matlab run
s = ricemath.sections.channel(100, 50, 8, 6);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```

```text output
area=1304 cx=16.4969325153374 cy=50
ixx=1993418.66666667 iyy=317832.654396728 ixy=0
```

### Read an error
This program gives a web thickness of 60 mm, which is not less than the 50 mm flange width.

```matlab run
[s, err] = ricemath.sections.channel(100, 50, 8, 60);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=1025 field=web_thickness
```

### Use f32
This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.channel(single(100), single(50), single(8), single(6));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```

```text output
class=single area=1304 cx=16.496933 cy=50
ixx=1993418.62 iyy=317832.656 ixy=0
```

## Excel

### Get a result
The add-in has no CHANNEL function, so this formula gives the eight corners of the same channel to POLYGON.

```excel run
A1: =POLYGON({0,0;50,0;50,8;6,8;6,92;50,92;50,100;0,100})
```

```text output
A1: 1304
B1: 16.4969325153374
C1: 50
D1: 1993418.66666667
E1: 317832.654396728
F1: 0
G1: 2311251.3210634
H1: 1993418.66666667
I1: 317832.654396728
J1: 0
K1: 39.0985331761118
L1: 15.6120689902716
M1: 39.0985331761118
N1: 15.6120689902716
O1: 16.4969325153374
P1: 33.5030674846626
Q1: 50
R1: 50
S1: 39868.3733333333
T1: 39868.3733333333
U1: 19266.1668526094
V1: 9486.6732588659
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
The XLL has no CHANNEL function, so this formula gives the eight corners of the same channel to POLYGON.

```xll run
A1: =POLYGON({0,0;50,0;50,8;6,8;6,92;50,92;50,100;0,100})
```

```text output
A1: 1304
B1: 16.4969325153374
C1: 50
D1: 1993418.66666667
E1: 317832.654396728
F1: 0
G1: 2311251.3210634
H1: 1993418.66666667
I1: 317832.654396728
J1: 0
K1: 39.0985331761118
L1: 15.6120689902716
M1: 39.0985331761118
N1: 15.6120689902716
O1: 16.4969325153374
P1: 33.5030674846626
Q1: 50
R1: 50
S1: 39868.3733333333
T1: 39868.3733333333
U1: 19266.1668526094
V1: 9486.6732588659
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

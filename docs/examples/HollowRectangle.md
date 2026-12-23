# HollowRectangle

HollowRectangle calculates the properties of a rectangular tube with uniform walls and sharp corners.
The inputs are the outer width, outer height and wall thickness in millimetres.
The result gives the area in mm² and the centroid coordinates in mm.
## Rust

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```rust run
use ricemath_sections::{HollowRectangle, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowRectangle::new(100.0_f64, 200.0, 5.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    Ok(())
}
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```rust run
use ricemath_sections::HollowRectangle;
fn main() {
    match HollowRectangle::new(100.0_f64, 200.0, 50.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "thickness", reason: "must be less than half of the dimension it sits in" }
```

### Use f32
This program calculates the same tube in f32.

```rust run
use ricemath_sections::{HollowRectangle, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = HollowRectangle::new(100.0_f32, 200.0, 5.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    Ok(())
}
```

```text output
area=2900 cx=50 cy=100
```

## C

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_hollow_rectangle(100, 200, 5, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.17g cx=%.17g cy=%.17g\n", s.area, s.cx, s.cy);
    return 0;
}
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_hollow_rectangle(100, 200, 50, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=769 invalid_input field=thickness reason=must be less than half of the dimension it sits in
```

### Use f32
This program calls `rm_sections_hollow_rectangle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_hollow_rectangle_f32(100.0F, 200.0F, 5.0F, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.9g cx=%.9g cy=%.9g\n", (double)s.area, (double)s.cx, (double)s.cy);
    return 0;
}
```

```text output
area=2900 cx=50 cy=100
```

## Python

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```python run
import pyrmathsections as sections
s = sections.hollow_rectangle(100.0, 200.0, 5.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
```

```text output
area=2900.0 cx=50.0 cy=100.0
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```python run
import pyrmathsections as sections
try:
    sections.hollow_rectangle(100.0, 200.0, 50.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=thickness reason=must be less than half of the dimension it sits in
```

### Use f32
This program calls `hollow_rectangle_f32` with the same inputs.

```python run
import pyrmathsections as sections
s = sections.hollow_rectangle_f32(100.0, 200.0, 5.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
```

```text output
area=2900 cx=50 cy=100
```

## JavaScript

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.hollowRectangle(100, 200, 5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.hollowRectangle(100, 200, 50);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=thickness reason=must be less than half of the dimension it sits in
```

### Use f32
This program calls `f32.hollowRectangle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.hollowRectangle(100, 200, 5);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
```

```text output
area=2900 cx=50 cy=100
```

## Go

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewHollowRectangle(100.0, 200.0, 5.0)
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
}
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```go run
package main
import (
	"errors"
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	_, err := sections.NewHollowRectangle(100.0, 200.0, 50.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=thickness reason=must be less than half of the dimension it sits in
```

### Use f32
This program calls `NewHollowRectangle` with float32 inputs.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewHollowRectangle[float32](100.0, 200.0, 5.0)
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
}
```

```text output
area=2900 cx=50 cy=100
```

## Perl

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_rectangle);
my $s = hollow_rectangle( 100, 200, 5 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_rectangle);
my $ok = eval { hollow_rectangle( 100, 200, 50 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=thickness reason=must be less than half of the dimension it sits in
```

### Use f32
This program calls `hollow_rectangle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(hollow_rectangle_f32);
my $s = hollow_rectangle_f32( 100, 200, 5 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
```

```text output
area=2900 cx=50 cy=100
```

## MATLAB

### Get a result
This program calculates a tube with outer dimensions of 100 mm by 200 mm and a wall thickness of 5 mm.

```matlab run
s = ricemath.sections.hollow_rectangle(100, 200, 5);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
```

```text output
area=2900 cx=50 cy=100
```

### Read an error
This program gives a wall thickness of 50 mm, which equals half the outer width.

```matlab run
[s, err] = ricemath.sections.hollow_rectangle(100, 200, 50);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=769 field=thickness
```

### Use f32
This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.hollow_rectangle(single(100), single(200), single(5));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
```

```text output
class=single area=2900 cx=50 cy=100
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.HOLLOW_RECTANGLE(100,200,5)
```

```text output
A1: 2900
B1: 50
C1: 100
D1: 15224166.6666667
E1: 5124166.66666667
F1: 0
G1: 20348333.3333333
H1: 15224166.6666667
I1: 5124166.66666667
J1: 0
K1: 72.4549007568029
L1: 42.0351522298719
M1: 72.4549007568029
N1: 42.0351522298719
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 152241.666666667
T1: 152241.666666667
U1: 102483.333333333
V1: 102483.333333333
W1: 187750
X1: 115250
```

### Read an error

This formula gives a wall thickness of 50 mm, which is not less than half the width.

```excel run
A1: =SECTIONS.HOLLOW_RECTANGLE(100,200,50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.HOLLOW_RECTANGLE_F32(100,200,5)
```

```text output
A1: 2900
B1: 50
C1: 100
D1: 15224167
E1: 5124167
F1: 0
G1: 20348334
H1: 15224167
I1: 5124167
J1: 0
K1: 72.4549026489258
L1: 42.0351524353027
M1: 72.4549026489258
N1: 42.0351524353027
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 152241.671875
T1: 152241.671875
U1: 102483.34375
V1: 102483.34375
W1: 187750
X1: 115250
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.HOLLOW_RECTANGLE(100,200,5)
```

```text output
A1: 2900
B1: 50
C1: 100
D1: 15224166.6666667
E1: 5124166.66666667
F1: 0
G1: 20348333.3333333
H1: 15224166.6666667
I1: 5124166.66666667
J1: 0
K1: 72.4549007568029
L1: 42.0351522298719
M1: 72.4549007568029
N1: 42.0351522298719
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 152241.666666667
T1: 152241.666666667
U1: 102483.333333333
V1: 102483.333333333
W1: 187750
X1: 115250
```

### Read an error

This formula gives a wall thickness of 50 mm, which is not less than half the width.

```xll run
A1: =SECTIONS.HOLLOW_RECTANGLE(100,200,50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.HOLLOW_RECTANGLE_F32(100,200,5)
```

```text output
A1: 2900
B1: 50
C1: 100
D1: 15224167
E1: 5124167
F1: 0
G1: 20348334
H1: 15224167
I1: 5124167
J1: 0
K1: 72.4549026489258
L1: 42.0351524353027
M1: 72.4549026489258
N1: 42.0351524353027
O1: 50
P1: 50
Q1: 100
R1: 100
S1: 152241.671875
T1: 152241.671875
U1: 102483.34375
V1: 102483.34375
W1: 187750
X1: 115250
```

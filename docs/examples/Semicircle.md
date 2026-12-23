# Semicircle

Semicircle calculates the properties of a half disc from its diameter in mm.
The result gives area in mm², centroid in mm and second moments in mm⁴.

## Rust

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```rust run
use ricemath_sections::{Semicircle, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = Semicircle::new(100.0_f64)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```
```text output
area=3926.9908169872415 cx=50 cy=21.22065907891938
ixx=685981.0040404109 iyy=2454369.2606170257 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```rust run
use ricemath_sections::Semicircle;
fn main() {
    match Semicircle::new(-100.0_f64) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```
```text output
InvalidInput { name: "diameter", reason: "must be finite and greater than 0" }
```
### Use f32
This program calculates the same section with f32 inputs.

```rust run
use ricemath_sections::{Semicircle, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = Semicircle::new(100.0_f32)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```
```text output
area=3926.991 cx=50 cy=21.22066
ixx=685981.1 iyy=2454369.3 ixy=0
```
## C

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_semicircle(100, &s, NULL);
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
area=3926.9908169872415 cx=50 cy=21.220659078919379
ixx=685981.00404041086 iyy=2454369.2606170257 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_semicircle(-100, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```
```text output
status=257 invalid_input field=diameter reason=must be finite and greater than 0
```
### Use f32
This program calculates the same section with f32 inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_semicircle_f32(100.0F, &s, NULL);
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
area=3926.99097 cx=50 cy=21.2206593
ixx=685981.125 iyy=2454369.25 ixy=0
```
## Python

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```python run
import pyrmathsections as sections
s = sections.semicircle(100.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```
```text output
area=3926.9908169872415 cx=50.0 cy=21.22065907891938
ixx=685981.0040404109 iyy=2454369.2606170257 ixy=0.0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```python run
import pyrmathsections as sections
try:
    sections.semicircle(-100.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```
```text output
InvalidInputError: status=1 invalid_input
name=diameter reason=must be finite and greater than 0
```
### Use f32
This program calculates the same section with f32 inputs.

```python run
import pyrmathsections as sections
s = sections.semicircle_f32(100.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```
```text output
area=3926.99097 cx=50 cy=21.2206593
ixx=685981.125 iyy=2454369.25 ixy=0
```
## JavaScript

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.semicircle(100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```
```text output
area=3926.9908169872415 cx=50 cy=21.22065907891938
ixx=685981.0040404109 iyy=2454369.2606170257 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.semicircle(-100);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```
```text output
SectionsError: status=1 code=invalid_input input=diameter reason=must be finite and greater than 0
```
### Use f32
This program calculates the same section with f32 inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.semicircle(100);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```
```text output
area=3926.990966796875 cx=50 cy=21.220659255981445
ixx=685981.125 iyy=2454369.25 ixy=0
```
## Go

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewSemicircle(100.0)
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
area=3926.9908169872415 cx=50 cy=21.22065907891938
ixx=685981.0040404109 iyy=2.4543692606170257e+06 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```go run
package main
import (
	"errors"
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	_, err := sections.NewSemicircle(-100.0)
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
This program calculates the same section with f32 inputs.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewSemicircle[float32](100.0)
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
area=3926.991 cx=50 cy=21.22066
ixx=685981.1 iyy=2.4543692e+06 ixy=0
```
## Perl

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(semicircle);
my $s = semicircle( 100 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```
```text output
area=3926.99081698724 cx=50 cy=21.2206590789194
ixx=685981.004040411 iyy=2454369.26061703 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(semicircle);
my $ok = eval { semicircle( -100 ); 1 };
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
This program calculates the same section with f32 inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(semicircle_f32);
my $s = semicircle_f32( 100 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```
```text output
area=3926.99097 cx=50 cy=21.2206593
ixx=685981.125 iyy=2454369.25 ixy=0
```
## MATLAB

### Get a result
This program calculates a half disc with a diameter of 100 mm.

```matlab run
s = ricemath.sections.semicircle(100);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```
```text output
area=3926.99081698724 cx=50 cy=21.2206590789194
ixx=685981.004040411 iyy=2454369.26061703 ixy=0
```
### Read an error
This program gives an incorrect diameter of -100 mm.

```matlab run
[s, err] = ricemath.sections.semicircle(-100);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```
```text output
empty=1 kind=invalid_input code=257 field=diameter
```
### Use f32
This program calculates the same section with f32 inputs.

```matlab run
s = ricemath.sections.semicircle(single(100));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```
```text output
class=single area=3926.99097 cx=50 cy=21.2206593
ixx=685981.125 iyy=2454369.25 ixy=0
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.SEMICIRCLE(100)
```

```text output
A1: 3926.99081698724
B1: 50
C1: 21.2206590789194
D1: 685981.004040411
E1: 2454369.26061703
F1: 0
G1: 3140350.26465744
H1: 2454369.26061703
I1: 685981.004040411
J1: 1.5707963267949
K1: 13.2167934180828
L1: 25
M1: 25
N1: 13.2167934180828
O1: 50
P1: 50
Q1: 21.2206590789194
R1: 28.7793409210806
S1: 32326.0932419326
T1: 23835.8830357347
U1: 49087.3852123405
V1: 49087.3852123405
W1:
X1: 83333.3333333333
```

### Read an error

This formula gives a radius of -100 mm, which is not greater than 0.

```excel run
A1: =SECTIONS.SEMICIRCLE(-100)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.SEMICIRCLE_F32(100)
```

```text output
A1: 3926.99096679688
B1: 50
C1: 21.2206592559814
D1: 685981.125
E1: 2454369.25
F1: 0
G1: 3140350.5
H1: 2454369.25
I1: 685981.125
J1: 1.57079637050629
K1: 13.2167940139771
L1: 25
M1: 25
N1: 13.2167940139771
O1: 50
P1: 50
Q1: 21.2206592559814
R1: 28.7793407440186
S1: 32326.099609375
T1: 23835.88671875
U1: 49087.38671875
V1: 49087.38671875
W1:
X1: 83333.3359375
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.SEMICIRCLE(100)
```

```text output
A1: 3926.99081698724
B1: 50
C1: 21.2206590789194
D1: 685981.004040411
E1: 2454369.26061703
F1: 0
G1: 3140350.26465744
H1: 2454369.26061703
I1: 685981.004040411
J1: 1.5707963267949
K1: 13.2167934180828
L1: 25
M1: 25
N1: 13.2167934180828
O1: 50
P1: 50
Q1: 21.2206590789194
R1: 28.7793409210806
S1: 32326.0932419326
T1: 23835.8830357347
U1: 49087.3852123405
V1: 49087.3852123405
W1:
X1: 83333.3333333333
```

### Read an error

This formula gives a radius of -100 mm, which is not greater than 0.

```xll run
A1: =SECTIONS.SEMICIRCLE(-100)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.SEMICIRCLE_F32(100)
```

```text output
A1: 3926.99096679688
B1: 50
C1: 21.2206592559814
D1: 685981.125
E1: 2454369.25
F1: 0
G1: 3140350.5
H1: 2454369.25
I1: 685981.125
J1: 1.57079637050629
K1: 13.2167940139771
L1: 25
M1: 25
N1: 13.2167940139771
O1: 50
P1: 50
Q1: 21.2206592559814
R1: 28.7793407440186
S1: 32326.099609375
T1: 23835.88671875
U1: 49087.38671875
V1: 49087.38671875
W1:
X1: 83333.3359375
```

# Tee

Tee calculates properties of a T section from total depth, flange width, flange thickness and web thickness in mm.
The result gives area in mm², centroid in mm and second moments in mm⁴.

## Rust

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```rust run
use ricemath_sections::{Tee, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = Tee::new(100.0_f64, 50.0, 8.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```
```text output
area=952 cx=25 cy=67.00840336134453
ixx=971309.2661064425 iyy=84989.33333333333 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```rust run
use ricemath_sections::Tee;
fn main() {
    match Tee::new(100.0_f64, 50.0, 8.0, 60.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```
```text output
InvalidInput { name: "web_thickness", reason: "must be less than the dimension that holds it" }
```
### Use f32
This program calculates the same section with f32 inputs.

```rust run
use ricemath_sections::{Tee, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = Tee::new(100.0_f32, 50.0, 8.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    println!("ixx={} iyy={} ixy={}", s.ixx, s.iyy, s.ixy);
    Ok(())
}
```
```text output
area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.336 ixy=0
```
## C

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_tee(100, 50, 8, 6, &s, NULL);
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
area=952 cx=25 cy=67.008403361344534
ixx=971309.26610644255 iyy=84989.333333333328 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_tee(100, 50, 8, 60, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```
```text output
status=1025 invalid_input field=web_thickness reason=must be less than the dimension that holds it
```
### Use f32
This program calculates the same section with f32 inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_tee_f32(100.0F, 50.0F, 8.0F, 6.0F, &s, NULL);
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
area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.3359 ixy=0
```
## Python

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```python run
import pyrmathsections as sections
s = sections.tee(100.0, 50.0, 8.0, 6.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
print(f"ixx={s.ixx} iyy={s.iyy} ixy={s.ixy}")
```
```text output
area=952.0 cx=25.0 cy=67.00840336134453
ixx=971309.2661064425 iyy=84989.33333333333 ixy=0.0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```python run
import pyrmathsections as sections
try:
    sections.tee(100.0, 50.0, 8.0, 60.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```
```text output
InvalidInputError: status=1 invalid_input
name=web_thickness reason=must be less than the dimension that holds it
```
### Use f32
This program calculates the same section with f32 inputs.

```python run
import pyrmathsections as sections
s = sections.tee_f32(100.0, 50.0, 8.0, 6.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
print(f"ixx={s.ixx:.9g} iyy={s.iyy:.9g} ixy={s.ixy:.9g}")
```
```text output
area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.3359 ixy=0
```
## JavaScript

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.tee(100, 50, 8, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```
```text output
area=952 cx=25 cy=67.00840336134453
ixx=971309.2661064425 iyy=84989.33333333333 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.tee(100, 50, 8, 60);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```
```text output
SectionsError: status=1 code=invalid_input input=web_thickness reason=must be less than the dimension that holds it
```
### Use f32
This program calculates the same section with f32 inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.tee(100, 50, 8, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
console.log(`ixx=${s.ixx} iyy=${s.iyy} ixy=${s.ixy}`);
```
```text output
area=952 cx=25 cy=67.0083999633789
ixx=971309.25 iyy=84989.3359375 ixy=0
```
## Go

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewTee(100.0, 50.0, 8.0, 6.0)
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
area=952 cx=25 cy=67.00840336134453
ixx=971309.2661064425 iyy=84989.33333333333 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```go run
package main
import (
	"errors"
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	_, err := sections.NewTee(100.0, 50.0, 8.0, 60.0)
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
This program calculates the same section with f32 inputs.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewTee[float32](100.0, 50.0, 8.0, 6.0)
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
area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.336 ixy=0
```
## Perl

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(tee);
my $s = tee( 100, 50, 8, 6 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.15g iyy=%.15g ixy=%.15g\n", @{$s}{qw(ixx iyy ixy)};
```
```text output
area=952 cx=25 cy=67.0084033613445
ixx=971309.266106443 iyy=84989.3333333333 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(tee);
my $ok = eval { tee( 100, 50, 8, 60 ); 1 };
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
This program calculates the same section with f32 inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(tee_f32);
my $s = tee_f32( 100, 50, 8, 6 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
printf "ixx=%.9g iyy=%.9g ixy=%.9g\n", @{$s}{qw(ixx iyy ixy)};
```
```text output
area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.3359 ixy=0
```
## MATLAB

### Get a result
This program uses a 100 mm depth, 50 mm flange width, 8 mm flange thickness and 6 mm web thickness.

```matlab run
s = ricemath.sections.tee(100, 50, 8, 6);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
fprintf('ixx=%.15g iyy=%.15g ixy=%.15g\n', s.ixx, s.iyy, s.ixy);
```
```text output
area=952 cx=25 cy=67.0084033613445
ixx=971309.266106443 iyy=84989.3333333333 ixy=0
```
### Read an error
This program gives an incorrect web thickness of 60 mm for a flange width of 50 mm.

```matlab run
[s, err] = ricemath.sections.tee(100, 50, 8, 60);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```
```text output
empty=1 kind=invalid_input code=1025 field=web_thickness
```
### Use f32
This program calculates the same section with f32 inputs.

```matlab run
s = ricemath.sections.tee(single(100), single(50), single(8), single(6));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
fprintf('ixx=%.9g iyy=%.9g ixy=%.9g\n', s.ixx, s.iyy, s.ixy);
```
```text output
class=single area=952 cx=25 cy=67.0084
ixx=971309.25 iyy=84989.3359 ixy=0
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.TEE(100,50,8,6)
```

```text output
A1: 952
B1: 25
C1: 67.0084033613445
D1: 971309.266106443
E1: 84989.3333333333
F1: 0
G1: 1056298.59943978
H1: 971309.266106443
I1: 84989.3333333333
J1: 0
K1: 31.9418666102779
L1: 9.44851892118133
M1: 31.9418666102779
N1: 9.44851892118133
O1: 25
P1: 25
Q1: 67.0084033613445
R1: 32.9915966386555
S1: 14495.3351726444
T1: 29441.1112243165
U1: 3399.57333333333
V1: 3399.57333333333
W1: 26029.3333333333
X1: 5828
```

### Read an error

This formula gives a web thickness of 60 mm, which is not less than the flange width.

```excel run
A1: =SECTIONS.TEE(100,50,8,60)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.TEE_F32(100,50,8,6)
```

```text output
A1: 952
B1: 25
C1: 67.0083999633789
D1: 971309.25
E1: 84989.3359375
F1: 0
G1: 1056298.625
H1: 971309.25
I1: 84989.3359375
J1: 0
K1: 31.9418659210205
L1: 9.44851875305176
M1: 31.9418659210205
N1: 9.44851875305176
O1: 25
P1: 25
Q1: 67.0083999633789
R1: 32.9916000366211
S1: 14495.3359375
T1: 29441.107421875
U1: 3399.57348632812
V1: 3399.57348632812
W1: 26029.333984375
X1: 5828
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.TEE(100,50,8,6)
```

```text output
A1: 952
B1: 25
C1: 67.0084033613445
D1: 971309.266106443
E1: 84989.3333333333
F1: 0
G1: 1056298.59943978
H1: 971309.266106443
I1: 84989.3333333333
J1: 0
K1: 31.9418666102779
L1: 9.44851892118133
M1: 31.9418666102779
N1: 9.44851892118133
O1: 25
P1: 25
Q1: 67.0084033613445
R1: 32.9915966386555
S1: 14495.3351726444
T1: 29441.1112243165
U1: 3399.57333333333
V1: 3399.57333333333
W1: 26029.3333333333
X1: 5828
```

### Read an error

This formula gives a web thickness of 60 mm, which is not less than the flange width.

```xll run
A1: =SECTIONS.TEE(100,50,8,60)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.TEE_F32(100,50,8,6)
```

```text output
A1: 952
B1: 25
C1: 67.0083999633789
D1: 971309.25
E1: 84989.3359375
F1: 0
G1: 1056298.625
H1: 971309.25
I1: 84989.3359375
J1: 0
K1: 31.9418659210205
L1: 9.44851875305176
M1: 31.9418659210205
N1: 9.44851875305176
O1: 25
P1: 25
Q1: 67.0083999633789
R1: 32.9916000366211
S1: 14495.3359375
T1: 29441.107421875
U1: 3399.57348632812
V1: 3399.57348632812
W1: 26029.333984375
X1: 5828
```

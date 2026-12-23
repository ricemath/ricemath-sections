# IShape

IShape calculates the properties of an I section with two centred flanges and a web.
The inputs are the total depth, top flange width and thickness, bottom flange width and thickness, and web thickness in millimetres.
The result gives the area in mm² and the centroid coordinates in mm.
## Rust

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```rust run
use ricemath_sections::{IShape, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = IShape::new(200.0_f64, 100.0, 10.0, 80.0, 12.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    Ok(())
}
```

```text output
area=3028 cx=50 cy=101.92470277410833
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```rust run
use ricemath_sections::IShape;
fn main() {
    match IShape::new(200.0_f64, 100.0, 10.0, 80.0, 12.0, 100.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "web_thickness", reason: "must be less than the dimension that holds it" }
```

### Use f32
This program calculates the same I section in f32.

```rust run
use ricemath_sections::{IShape, Shape};
fn main() -> Result<(), ricemath_sections::Error> {
    let s = IShape::new(200.0_f32, 100.0, 10.0, 80.0, 12.0, 6.0)?.section()?;
    println!("area={} cx={} cy={}", s.area, s.cx, s.cy);
    Ok(())
}
```

```text output
area=3028 cx=50 cy=101.924706
```

## C

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    int32_t status = rm_sections_i_shape(200, 100, 10, 80, 12, 6, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.17g cx=%.17g cy=%.17g\n", s.area, s.cx, s.cy);
    return 0;
}
```

```text output
area=3028 cx=50 cy=101.92470277410833
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section s;
    rm_sections_error_detail d;
    int32_t status = rm_sections_i_shape(200, 100, 10, 80, 12, 100, &s, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=1537 invalid_input field=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `rm_sections_i_shape_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    rm_sections_section_f32 s;
    int32_t status = rm_sections_i_shape_f32(200.0F, 100.0F, 10.0F, 80.0F, 12.0F, 6.0F, &s, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("area=%.9g cx=%.9g cy=%.9g\n", (double)s.area, (double)s.cx, (double)s.cy);
    return 0;
}
```

```text output
area=3028 cx=50 cy=101.924706
```

## Python

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```python run
import pyrmathsections as sections
s = sections.i_shape(200.0, 100.0, 10.0, 80.0, 12.0, 6.0)
print(f"area={s.area} cx={s.cx} cy={s.cy}")
```

```text output
area=3028.0 cx=50.0 cy=101.92470277410833
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```python run
import pyrmathsections as sections
try:
    sections.i_shape(200.0, 100.0, 10.0, 80.0, 12.0, 100.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `i_shape_f32` with the same inputs.

```python run
import pyrmathsections as sections
s = sections.i_shape_f32(200.0, 100.0, 10.0, 80.0, 12.0, 6.0)
print(f"area={s.area:.9g} cx={s.cx:.9g} cy={s.cy:.9g}")
```

```text output
area=3028 cx=50 cy=101.924706
```

## JavaScript

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f64.iShape(200, 100, 10, 80, 12, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
```

```text output
area=3028 cx=50 cy=101.92470277410833
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.iShape(200, 100, 10, 80, 12, 100);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=web_thickness reason=must be less than the dimension that holds it
```

### Use f32
This program calls `f32.iShape` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const s = m.f32.iShape(200, 100, 10, 80, 12, 6);
console.log(`area=${s.area} cx=${s.cx} cy=${s.cy}`);
```

```text output
area=3028 cx=50 cy=101.9247055053711
```

## Go

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewIShape(200.0, 100.0, 10.0, 80.0, 12.0, 6.0)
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
area=3028 cx=50 cy=101.92470277410833
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```go run
package main
import (
	"errors"
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	_, err := sections.NewIShape(200.0, 100.0, 10.0, 80.0, 12.0, 100.0)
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
This program calls `NewIShape` with float32 inputs.

```go run
package main
import (
	"fmt"
	sections "ricemath.com/sections"
)
func main() {
	a, err := sections.NewIShape[float32](200.0, 100.0, 10.0, 80.0, 12.0, 6.0)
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
area=3028 cx=50 cy=101.924706
```

## Perl

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(i_shape);
my $s = i_shape( 200, 100, 10, 80, 12, 6 );
printf "area=%.15g cx=%.15g cy=%.15g\n", @{$s}{qw(area cx cy)};
```

```text output
area=3028 cx=50 cy=101.924702774108
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(i_shape);
my $ok = eval { i_shape( 200, 100, 10, 80, 12, 100 ); 1 };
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
This program calls `i_shape_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(i_shape_f32);
my $s = i_shape_f32( 200, 100, 10, 80, 12, 6 );
printf "area=%.9g cx=%.9g cy=%.9g\n", @{$s}{qw(area cx cy)};
```

```text output
area=3028 cx=50 cy=101.924706
```

## MATLAB

### Get a result
This program calculates a 200 mm deep I section with unequal flanges from dimensions in millimetres.

```matlab run
s = ricemath.sections.i_shape(200, 100, 10, 80, 12, 6);
fprintf('area=%.15g cx=%.15g cy=%.15g\n', s.area, s.cx, s.cy);
```

```text output
area=3028 cx=50 cy=101.924702774108
```

### Read an error
This program gives a web thickness of 100 mm, which equals the top flange width.

```matlab run
[s, err] = ricemath.sections.i_shape(200, 100, 10, 80, 12, 100);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(s), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=1537 field=web_thickness
```

### Use f32
This program gives single inputs, so the f32 function calculates the result.

```matlab run
s = ricemath.sections.i_shape(single(200), single(100), single(10), single(80), single(12), single(6));
fprintf('class=%s area=%.9g cx=%.9g cy=%.9g\n', class(s.area), s.area, s.cx, s.cy);
```

```text output
class=single area=3028 cx=50 cy=101.924706
```

## Excel

### Get a result

This formula calculates the same section.

```excel run
A1: =SECTIONS.I_SHAPE(200,100,10,80,12,6)
```

```text output
A1: 3028
B1: 50
C1: 101.924702774108
D1: 20337140.1655658
E1: 1348537.33333333
F1: 0
G1: 21685677.4988992
H1: 20337140.1655658
I1: 1348537.33333333
J1: 0
K1: 81.9534055958639
L1: 21.1034544660514
M1: 81.9534055958639
N1: 21.1034544660514
O1: 50
P1: 50
Q1: 101.924702774108
R1: 98.0752972258917
S1: 199531.02252982
T1: 207362.513709486
U1: 26970.7466666667
V1: 26970.7466666667
W1: 232659.333333333
X1: 45802
```

### Read an error

This formula gives a web thickness of 100 mm, which is not less than both flange widths.

```excel run
A1: =SECTIONS.I_SHAPE(200,100,10,80,12,100)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```excel run
A1: =SECTIONS.I_SHAPE_F32(200,100,10,80,12,6)
```

```text output
A1: 3028
B1: 50
C1: 101.924705505371
D1: 20337140
E1: 1348537.25
F1: 0
G1: 21685678
H1: 20337140
I1: 1348537.25
J1: 0
K1: 81.9534072875977
L1: 21.1034545898438
M1: 81.9534072875977
N1: 21.1034545898438
O1: 50
P1: 50
Q1: 101.924705505371
R1: 98.0752944946289
S1: 199531.015625
T1: 207362.515625
U1: 26970.744140625
V1: 26970.744140625
W1: 232659.34375
X1: 45802
```

## Excel XLL

### Get a result

This formula calculates the same section.

```xll run
A1: =SECTIONS.I_SHAPE(200,100,10,80,12,6)
```

```text output
A1: 3028
B1: 50
C1: 101.924702774108
D1: 20337140.1655658
E1: 1348537.33333333
F1: 0
G1: 21685677.4988992
H1: 20337140.1655658
I1: 1348537.33333333
J1: 0
K1: 81.9534055958639
L1: 21.1034544660514
M1: 81.9534055958639
N1: 21.1034544660514
O1: 50
P1: 50
Q1: 101.924702774108
R1: 98.0752972258917
S1: 199531.02252982
T1: 207362.513709486
U1: 26970.7466666667
V1: 26970.7466666667
W1: 232659.333333333
X1: 45802
```

### Read an error

This formula gives a web thickness of 100 mm, which is not less than both flange widths.

```xll run
A1: =SECTIONS.I_SHAPE(200,100,10,80,12,100)
```

```text output
A1: #NUM!
```

### Use f32

This formula calculates the same section in f32.

```xll run
A1: =SECTIONS.I_SHAPE_F32(200,100,10,80,12,6)
```

```text output
A1: 3028
B1: 50
C1: 101.924705505371
D1: 20337140
E1: 1348537.25
F1: 0
G1: 21685678
H1: 20337140
I1: 1348537.25
J1: 0
K1: 81.9534072875977
L1: 21.1034545898438
M1: 81.9534072875977
N1: 21.1034545898438
O1: 50
P1: 50
Q1: 101.924705505371
R1: 98.0752944946289
S1: 199531.015625
T1: 207362.515625
U1: 26970.744140625
V1: 26970.744140625
W1: 232659.34375
X1: 45802
```

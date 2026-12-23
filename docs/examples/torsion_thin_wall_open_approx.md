# torsion_thin_wall_open_approx

Torsion thin wall open approx gives an approximate torsion constant of an open section made of thin strips.
The input is a list of strips. Each strip has a length and a thickness, in one length unit (here mm).
The result is the torsion constant J in mm⁴.

## Rust

### Get a result

This program calls `torsion_thin_wall_open_approx` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```rust run
use ricemath_sections::torsion_thin_wall_open_approx;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_thin_wall_open_approx(&[[100.0_f64, 10.0], [50.0, 5.0]])?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=35416.666666666664
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::torsion_thin_wall_open_approx;

fn main() {
    match torsion_thin_wall_open_approx(&[[100.0_f64, 0.0]]) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "segments", reason: "must be finite and greater than 0" }
```

### Use f32

This program calls `torsion_thin_wall_open_approx` with f32 inputs.

```rust run
use ricemath_sections::torsion_thin_wall_open_approx;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_thin_wall_open_approx(&[[100.0_f32, 10.0], [50.0, 5.0]])?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=35416.668
```

## C

### Get a result

This program calls `rm_sections_torsion_thin_wall_open_approx` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double segments[] = {100, 10, 50, 5};
    double j;
    int32_t status = rm_sections_torsion_thin_wall_open_approx(segments, 2, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=35416.666666666664
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double segments[] = {100, 0};
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_thin_wall_open_approx(segments, 1, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=segments reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_thin_wall_open_approx_f32` with the same strips.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const float segments[] = {100.0F, 10.0F, 50.0F, 5.0F};
    float j;
    int32_t status = rm_sections_torsion_thin_wall_open_approx_f32(segments, 2, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=35416.668
```

## Python

### Get a result

This program calls `torsion_thin_wall_open_approx` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```python run
import pyrmathsections as sections

j = sections.torsion_thin_wall_open_approx([[100.0, 10.0], [50.0, 5.0]])
print(f"j={j}")
```

```text output
j=35416.666666666664
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.torsion_thin_wall_open_approx([[100.0, 0.0]])
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=segments reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_thin_wall_open_approx_f32` with the same strips.

```python run
import pyrmathsections as sections

j = sections.torsion_thin_wall_open_approx_f32([[100.0, 10.0], [50.0, 5.0]])
print(f"j={j:.9g}")
```

```text output
j=35416.668
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.torsionThinWallOpenApprox` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionThinWallOpenApprox([[100, 10], [50, 5]]);
console.log(`j=${j}`);
```

```text output
j=35416.666666666664
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionThinWallOpenApprox([[100, 0]]);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=segments reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionThinWallOpenApprox` with the same strips.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionThinWallOpenApprox([[100, 10], [50, 5]]);
console.log(`j=${j}`);
```

```text output
j=35416.66796875
```

## Go

### Get a result

This program calls `TorsionThinWallOpenApprox` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionThinWallOpenApprox([][2]float64{{100, 10}, {50, 5}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=35416.666666666664
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionThinWallOpenApprox([][2]float64{{100, 0}})
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=segments reason=must be finite and greater than 0
```

### Use f32

This program calls `TorsionThinWallOpenApprox` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionThinWallOpenApprox([][2]float32{{100, 10}, {50, 5}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=35416.668
```

## Perl

### Get a result

This program calls `torsion_thin_wall_open_approx` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_open_approx);

my $j = torsion_thin_wall_open_approx( [ [ 100, 10 ], [ 50, 5 ] ] );
printf "j=%.15g\n", $j;
```

```text output
j=35416.6666666667
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_open_approx);

my $ok = eval { torsion_thin_wall_open_approx( [ [ 100, 0 ] ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=segments reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_thin_wall_open_approx_f32` with the same strips.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_open_approx_f32);

my $j = torsion_thin_wall_open_approx_f32( [ [ 100, 10 ], [ 50, 5 ] ] );
printf "j=%.9g\n", $j;
```

```text output
j=35416.668
```

## MATLAB

### Get a result

This program calls `ricemath.sections.torsion_thin_wall_open_approx` with two strips: 100 mm by 10 mm and 50 mm by 5 mm.

```matlab run
j = ricemath.sections.torsion_thin_wall_open_approx([100 10 50 5]);
fprintf('j=%.15g\n', j);
```

```text output
j=35416.6666666667
```

### Read an error

This program gives a strip thickness of 0 mm, which is not greater than zero.

```matlab run
[j, err] = ricemath.sections.torsion_thin_wall_open_approx([100 0]);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=segments
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
j = ricemath.sections.torsion_thin_wall_open_approx(single([100 10 50 5]));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=35416.668
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX({100,10;50,5})
```

```text output
A1: 35416.6666666667
```

### Read an error

This formula gives a strip thickness of 0 mm, which is not greater than zero.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX({100,0})
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32({100,10;50,5})
```

```text output
A1: 35416.66796875
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX({100,10;50,5})
```

```text output
A1: 35416.6666666667
```

### Read an error

This formula gives a strip thickness of 0 mm, which is not greater than zero.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX({100,0})
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_OPEN_APPROX_F32({100,10;50,5})
```

```text output
A1: 35416.66796875
```

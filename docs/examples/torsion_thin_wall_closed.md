# torsion_thin_wall_closed

`torsion_thin_wall_closed` calculates the torsion constant J of a thin closed tube with the Bredt formula.
The inputs are the area inside the wall mid-line in mm² and pairs of wall length and thickness in mm.
The result is J in mm⁴.

## Rust

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```rust run
use ricemath_sections::torsion_thin_wall_closed;

fn main() -> Result<(), ricemath_sections::Error> {
    let walls = [[100.0_f64, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]];
    let j = torsion_thin_wall_closed(20000.0, &walls)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=13333333.333333334
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```rust run
use ricemath_sections::torsion_thin_wall_closed;

fn main() {
    let walls = [[100.0_f64, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]];
    match torsion_thin_wall_closed(0.0, &walls) {
        Ok(j) => println!("j={j}"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "enclosed_area", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same tube in f32.

```rust run
use ricemath_sections::torsion_thin_wall_closed;

fn main() -> Result<(), ricemath_sections::Error> {
    let walls = [[100.0_f32, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]];
    let j = torsion_thin_wall_closed(20000.0_f32, &walls)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=13333333
```

## C

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double walls[] = {100, 5, 200, 5, 100, 5, 200, 5};
    double j;
    int32_t status = rm_sections_torsion_thin_wall_closed(20000, walls, 4, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=13333333.333333334
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double walls[] = {100, 5, 200, 5, 100, 5, 200, 5};
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_thin_wall_closed(0, walls, 4, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=enclosed_area reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_thin_wall_closed_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const float walls[] = {100.0F, 5.0F, 200.0F, 5.0F, 100.0F, 5.0F, 200.0F, 5.0F};
    float j;
    int32_t status = rm_sections_torsion_thin_wall_closed_f32(20000.0F, walls, 4, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=13333333
```

## Python

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```python run
import pyrmathsections as sections

walls = [[100.0, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]]
j = sections.torsion_thin_wall_closed(20000.0, walls)
print(f"j={j}")
```

```text output
j=13333333.333333334
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```python run
import pyrmathsections as sections

walls = [[100.0, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]]
try:
    sections.torsion_thin_wall_closed(0.0, walls)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=enclosed_area reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_thin_wall_closed_f32` with the same inputs.

```python run
import pyrmathsections as sections

walls = [[100.0, 5.0], [200.0, 5.0], [100.0, 5.0], [200.0, 5.0]]
j = sections.torsion_thin_wall_closed_f32(20000.0, walls)
print(f"j={j:.9g}")
```

```text output
j=13333333
```

## JavaScript

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const walls = [[100, 5], [200, 5], [100, 5], [200, 5]];
const j = m.f64.torsionThinWallClosed(20000, walls);
console.log(`j=${j}`);
```

```text output
j=13333333.333333334
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const walls = [[100, 5], [200, 5], [100, 5], [200, 5]];
try {
  m.f64.torsionThinWallClosed(0, walls);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=enclosed_area reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionThinWallClosed` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const walls = [[100, 5], [200, 5], [100, 5], [200, 5]];
const j = m.f32.torsionThinWallClosed(20000, walls);
console.log(`j=${j}`);
```

```text output
j=13333333
```

## Go

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	walls := [][2]float64{{100, 5}, {200, 5}, {100, 5}, {200, 5}}
	j, err := sections.TorsionThinWallClosed(20000.0, walls)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=1.3333333333333334e+07
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	walls := [][2]float64{{100, 5}, {200, 5}, {100, 5}, {200, 5}}
	_, err := sections.TorsionThinWallClosed(0.0, walls)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=enclosed_area reason=must be finite and greater than 0
```

### Use f32

This program calls `TorsionThinWallClosed` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	walls := [][2]float32{{100, 5}, {200, 5}, {100, 5}, {200, 5}}
	j, err := sections.TorsionThinWallClosed[float32](20000, walls)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=1.3333333e+07
```

## Perl

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_closed);

my $walls = [ [ 100, 5 ], [ 200, 5 ], [ 100, 5 ], [ 200, 5 ] ];
my $j = torsion_thin_wall_closed( 20000, $walls );
printf "j=%.15g\n", $j;
```

```text output
j=13333333.3333333
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_closed);

my $walls = [ [ 100, 5 ], [ 200, 5 ], [ 100, 5 ], [ 200, 5 ] ];
my $ok = eval { torsion_thin_wall_closed( 0, $walls ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=enclosed_area reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_thin_wall_closed_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_thin_wall_closed_f32);

my $walls = [ [ 100, 5 ], [ 200, 5 ], [ 100, 5 ], [ 200, 5 ] ];
my $j = torsion_thin_wall_closed_f32( 20000, $walls );
printf "j=%.9g\n", $j;
```

```text output
j=13333333
```

## MATLAB

### Get a result

This program calculates J for a 100 mm by 200 mm mid-line with a wall thickness of 5 mm.

```matlab run
walls = [100 5 200 5 100 5 200 5];
j = ricemath.sections.torsion_thin_wall_closed(20000, walls);
fprintf('j=%.15g\n', j);
```

```text output
j=13333333.3333333
```

### Read an error

This program gives an enclosed area of 0 mm², which is not greater than zero.

```matlab run
walls = [100 5 200 5 100 5 200 5];
[j, err] = ricemath.sections.torsion_thin_wall_closed(0, walls);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=enclosed_area
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
walls = single([100 5 200 5 100 5 200 5]);
j = ricemath.sections.torsion_thin_wall_closed(single(20000), walls);
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=13333333
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_THIN_WALL_CLOSED` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED(20000,{100,5;200,5;100,5;200,5})
```

```text output
A1: 13333333.3333333
```

### Read an error

This formula gives an enclosed area of 0 mm², which is not greater than zero.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED(0,{100,5;200,5;100,5;200,5})
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_THIN_WALL_CLOSED_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED_F32(20000,{100,5;200,5;100,5;200,5})
```

```text output
A1: 13333333
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_THIN_WALL_CLOSED` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED(20000,{100,5;200,5;100,5;200,5})
```

```text output
A1: 13333333.3333333
```

### Read an error

This formula gives an enclosed area of 0 mm², which is not greater than zero.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED(0,{100,5;200,5;100,5;200,5})
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_THIN_WALL_CLOSED_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_THIN_WALL_CLOSED_F32(20000,{100,5;200,5;100,5;200,5})
```

```text output
A1: 13333333
```

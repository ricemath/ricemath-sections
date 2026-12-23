# torsion_rectangle

`torsion_rectangle` calculates the torsion constant J of a solid rectangular bar with an exact series.
The inputs are width and height in mm.
The result is J in mm⁴.

## Rust

### Get a result

This program calculates J for a rectangle of 100 mm by 200 mm.

```rust run
use ricemath_sections::torsion_rectangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_rectangle(100.0_f64, 200.0)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=45736335.42391415
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```rust run
use ricemath_sections::torsion_rectangle;

fn main() {
    match torsion_rectangle(-100.0_f64, 200.0) {
        Ok(j) => println!("j={j}"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "width", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same rectangle in f32.

```rust run
use ricemath_sections::torsion_rectangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_rectangle(100.0_f32, 200.0)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=45736344
```

## C

### Get a result

This program calls `rm_sections_torsion_rectangle` with a width of 100 mm and a height of 200 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    int32_t status = rm_sections_torsion_rectangle(100, 200, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=45736335.423914149
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_rectangle(-100, 200, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=width reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_rectangle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float j;
    int32_t status = rm_sections_torsion_rectangle_f32(100.0F, 200.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=45736344
```

## Python

### Get a result

This program calls `torsion_rectangle` with a width of 100 mm and a height of 200 mm.

```python run
import pyrmathsections as sections

j = sections.torsion_rectangle(100.0, 200.0)
print(f"j={j}")
```

```text output
j=45736335.42391415
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.torsion_rectangle(-100.0, 200.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=width reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_rectangle_f32` with the same inputs.

```python run
import pyrmathsections as sections

j = sections.torsion_rectangle_f32(100.0, 200.0)
print(f"j={j:.9g}")
```

```text output
j=45736344
```

## JavaScript

### Get a result

This program calculates J for a rectangle of 100 mm by 200 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionRectangle(100, 200);
console.log(`j=${j}`);
```

```text output
j=45736335.42391415
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionRectangle(-100, 200);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=width reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionRectangle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionRectangle(100, 200);
console.log(`j=${j}`);
```

```text output
j=45736344
```

## Go

### Get a result

This program calls `TorsionRectangle` with a width of 100 mm and a height of 200 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionRectangle(100.0, 200.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=4.573633542391415e+07
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionRectangle(-100.0, 200.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=width reason=must be finite and greater than 0
```

### Use f32

This program calls `TorsionRectangle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionRectangle[float32](100, 200)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=4.5736344e+07
```

## Perl

### Get a result

This program calls `torsion_rectangle` with a width of 100 mm and a height of 200 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_rectangle);

my $j = torsion_rectangle( 100, 200 );
printf "j=%.15g\n", $j;
```

```text output
j=45736335.4239141
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_rectangle);

my $ok = eval { torsion_rectangle( -100, 200 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=width reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_rectangle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_rectangle_f32);

my $j = torsion_rectangle_f32( 100, 200 );
printf "j=%.9g\n", $j;
```

```text output
j=45736344
```

## MATLAB

### Get a result

This program calls `ricemath.sections.torsion_rectangle` with a width of 100 mm and a height of 200 mm.

```matlab run
j = ricemath.sections.torsion_rectangle(100, 200);
fprintf('j=%.15g\n', j);
```

```text output
j=45736335.4239141
```

### Read an error

This program gives a width of -100 mm, which is not greater than zero.

```matlab run
[j, err] = ricemath.sections.torsion_rectangle(-100, 200);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=width
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
j = ricemath.sections.torsion_rectangle(single(100), single(200));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=45736344
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_RECTANGLE` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_RECTANGLE(100,200)
```

```text output
A1: 45736335.4239141
```

### Read an error

This formula gives a width of -100 mm, which is not greater than zero.

```excel run
A1: =SECTIONS.TORSION_RECTANGLE(-100,200)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_RECTANGLE_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_RECTANGLE_F32(100,200)
```

```text output
A1: 45736344
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_RECTANGLE` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_RECTANGLE(100,200)
```

```text output
A1: 45736335.4239141
```

### Read an error

This formula gives a width of -100 mm, which is not greater than zero.

```xll run
A1: =SECTIONS.TORSION_RECTANGLE(-100,200)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_RECTANGLE_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_RECTANGLE_F32(100,200)
```

```text output
A1: 45736344
```

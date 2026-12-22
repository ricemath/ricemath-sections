# torsion_equilateral_triangle

This function calculates the torsion constant J of a solid equilateral triangle.
The input is the side length, in one length unit (here mm).
The result is J in the fourth power of that unit (here mm⁴).

## Rust

### Get a result

This program calculates a triangle with a side of 100 mm.

```rust run
use ricemath_sections::torsion_equilateral_triangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_equilateral_triangle(100.0_f64)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=2165063.5094610965
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::torsion_equilateral_triangle;

fn main() {
    match torsion_equilateral_triangle(0.0_f64) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "side", reason: "must be finite and greater than 0" }
```

### Use f32

This program calculates the same triangle in f32.

```rust run
use ricemath_sections::torsion_equilateral_triangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_equilateral_triangle(100.0_f32)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=2165063.5
```

## C

### Get a result

This program calls `rm_sections_torsion_equilateral_triangle` with a side of 100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    int32_t status = rm_sections_torsion_equilateral_triangle(100, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=2165063.5094610965
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_equilateral_triangle(0, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=side reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_equilateral_triangle_f32` with the same side.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float j;
    int32_t status = rm_sections_torsion_equilateral_triangle_f32(100.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=2165063.5
```

## Python

### Get a result

This program calls `torsion_equilateral_triangle` with a side of 100 mm.

```python run
import pyrmathsections as sections

j = sections.torsion_equilateral_triangle(100.0)
print(f"j={j}")
```

```text output
j=2165063.5094610965
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.torsion_equilateral_triangle(0.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=side reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_equilateral_triangle_f32` with the same side.

```python run
import pyrmathsections as sections

j = sections.torsion_equilateral_triangle_f32(100.0)
print(f"j={j:.9g}")
```

```text output
j=2165063.5
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.torsionEquilateralTriangle` with a side of 100 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionEquilateralTriangle(100);
console.log(`j=${j}`);
```

```text output
j=2165063.5094610965
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionEquilateralTriangle(0);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=side reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionEquilateralTriangle` with the same side.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionEquilateralTriangle(100);
console.log(`j=${j}`);
```

```text output
j=2165063.5
```

## Go

### Get a result

This program calls `TorsionEquilateralTriangle` with a side of 100 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionEquilateralTriangle(100.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=2.1650635094610965e+06
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionEquilateralTriangle(0.0)
	var bad *sections.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("InvalidInputError: name=%s reason=%s\n", bad.Name, bad.Reason)
	}
}
```

```text output
InvalidInputError: name=side reason=must be finite and greater than 0
```

### Use f32

This program calls `TorsionEquilateralTriangle` with a float32 input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionEquilateralTriangle[float32](100)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=2.1650635e+06
```

## Perl

### Get a result

This program calls `torsion_equilateral_triangle` with a side of 100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle);

my $j = torsion_equilateral_triangle(100);
printf "j=%.15g\n", $j;
```

```text output
j=2165063.5094611
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle);

my $ok = eval { torsion_equilateral_triangle(0); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
Math::RiceMath::Sections::Error::InvalidInput: kind=invalid_input field=side reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_equilateral_triangle_f32` with the same side.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle_f32);

my $j = torsion_equilateral_triangle_f32(100);
printf "j=%.9g\n", $j;
```

```text output
j=2165063.5
```

## MATLAB

### Get a result

This program calls `ricemath.sections.torsion_equilateral_triangle` with a side of 100 mm.

```matlab run
j = ricemath.sections.torsion_equilateral_triangle(100);
fprintf('j=%.15g\n', j);
```

```text output
j=2165063.5094611
```

### Read an error

This program gives a side of 0 mm, which is not greater than zero.

```matlab run
[j, err] = ricemath.sections.torsion_equilateral_triangle(0);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=side
```

### Use f32

This program gives a single input, so the f32 function calculates the result.

```matlab run
j = ricemath.sections.torsion_equilateral_triangle(single(100));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=2165063.5
```

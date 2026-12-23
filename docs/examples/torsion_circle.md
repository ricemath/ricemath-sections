# torsion_circle

Torsion circle gives the St. Venant torsion constant of a solid circular shaft.
The input is the diameter, in one length unit (here mm).
The result is the torsion constant J in mm⁴.

## Rust

### Get a result

This program calls `torsion_circle` with a shaft with a diameter of 50 mm.

```rust run
use ricemath_sections::torsion_circle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_circle(50.0_f64)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=613592.3151542565
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```rust run
use ricemath_sections::torsion_circle;

fn main() {
    match torsion_circle(-50.0_f64) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "diameter", reason: "must be finite and greater than 0" }
```

### Use f32

This program calls `torsion_circle` with f32 inputs.

```rust run
use ricemath_sections::torsion_circle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_circle(50.0_f32)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=613592.3
```

## C

### Get a result

This program calls `rm_sections_torsion_circle` with a shaft with a diameter of 50 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    int32_t status = rm_sections_torsion_circle(50, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=613592.31515425653
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_circle(-50, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=diameter reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_circle_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float j;
    int32_t status = rm_sections_torsion_circle_f32(50.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=613592.312
```

## Python

### Get a result

This program calls `torsion_circle` with a shaft with a diameter of 50 mm.

```python run
import pyrmathsections as sections

j = sections.torsion_circle(50.0)
print(f"j={j}")
```

```text output
j=613592.3151542565
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.torsion_circle(-50.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=diameter reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_circle_f32` with the same inputs.

```python run
import pyrmathsections as sections

j = sections.torsion_circle_f32(50.0)
print(f"j={j:.9g}")
```

```text output
j=613592.312
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.torsionCircle` with a shaft with a diameter of 50 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionCircle(50);
console.log(`j=${j}`);
```

```text output
j=613592.3151542565
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionCircle(-50);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=diameter reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionCircle` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionCircle(50);
console.log(`j=${j}`);
```

```text output
j=613592.3125
```

## Go

### Get a result

This program calls `TorsionCircle` with a shaft with a diameter of 50 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionCircle(50.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=613592.3151542565
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionCircle(-50.0)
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

This program calls `TorsionCircle` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionCircle[float32](50)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=613592.3
```

## Perl

### Get a result

This program calls `torsion_circle` with a shaft with a diameter of 50 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_circle);

my $j = torsion_circle( 50 );
printf "j=%.15g\n", $j;
```

```text output
j=613592.315154257
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_circle);

my $ok = eval { torsion_circle( -50 ); 1 };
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

This program calls `torsion_circle_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_circle_f32);

my $j = torsion_circle_f32( 50 );
printf "j=%.9g\n", $j;
```

```text output
j=613592.312
```

## MATLAB

### Get a result

This program calls `ricemath.sections.torsion_circle` with a shaft with a diameter of 50 mm.

```matlab run
j = ricemath.sections.torsion_circle(50);
fprintf('j=%.15g\n', j);
```

```text output
j=613592.315154257
```

### Read an error

This program gives a diameter of -50 mm, which is not greater than zero.

```matlab run
[j, err] = ricemath.sections.torsion_circle(-50);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=diameter
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
j = ricemath.sections.torsion_circle(single(50));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=613592.312
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_CIRCLE` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_CIRCLE(50)
```

```text output
A1: 613592.315154257
```

### Read an error

This formula gives a diameter of -50 mm, which is not greater than zero.

```excel run
A1: =SECTIONS.TORSION_CIRCLE(-50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_CIRCLE_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_CIRCLE_F32(50)
```

```text output
A1: 613592.3125
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_CIRCLE` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_CIRCLE(50)
```

```text output
A1: 613592.315154257
```

### Read an error

This formula gives a diameter of -50 mm, which is not greater than zero.

```xll run
A1: =SECTIONS.TORSION_CIRCLE(-50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_CIRCLE_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_CIRCLE_F32(50)
```

```text output
A1: 613592.3125
```

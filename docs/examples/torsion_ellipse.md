# torsion_ellipse

Torsion ellipse gives the St. Venant torsion constant of a solid elliptical shaft.
The inputs are the full width and the full height of the ellipse, in one length unit (here mm).
The result is the torsion constant J in mm⁴.

## Rust

### Get a result

This program calls `torsion_ellipse` with an ellipse that is 60 mm wide and 40 mm high.

```rust run
use ricemath_sections::torsion_ellipse;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_ellipse(60.0_f64, 40.0)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=521987.70244261174
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```rust run
use ricemath_sections::torsion_ellipse;

fn main() {
    match torsion_ellipse(0.0_f64, 40.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
InvalidInput { name: "width", reason: "must be finite and greater than 0" }
```

### Use f32

This program calls `torsion_ellipse` with f32 inputs.

```rust run
use ricemath_sections::torsion_ellipse;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_ellipse(60.0_f32, 40.0)?;
    println!("j={j}");
    Ok(())
}
```

```text output
j=521987.72
```

## C

### Get a result

This program calls `rm_sections_torsion_ellipse` with an ellipse that is 60 mm wide and 40 mm high.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    int32_t status = rm_sections_torsion_ellipse(60, 40, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
j=521987.70244261174
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_ellipse(0, 40, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text output
status=257 invalid_input field=width reason=must be finite and greater than 0
```

### Use f32

This program calls `rm_sections_torsion_ellipse_f32` with the same inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float j;
    int32_t status = rm_sections_torsion_ellipse_f32(60.0F, 40.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
j=521987.719
```

## Python

### Get a result

This program calls `torsion_ellipse` with an ellipse that is 60 mm wide and 40 mm high.

```python run
import pyrmathsections as sections

j = sections.torsion_ellipse(60.0, 40.0)
print(f"j={j}")
```

```text output
j=521987.70244261174
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```python run
import pyrmathsections as sections

try:
    sections.torsion_ellipse(0.0, 40.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
InvalidInputError: status=1 invalid_input
name=width reason=must be finite and greater than 0
```

### Use f32

This program calls `torsion_ellipse_f32` with the same inputs.

```python run
import pyrmathsections as sections

j = sections.torsion_ellipse_f32(60.0, 40.0)
print(f"j={j:.9g}")
```

```text output
j=521987.719
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.torsionEllipse` with an ellipse that is 60 mm wide and 40 mm high.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionEllipse(60, 40);
console.log(`j=${j}`);
```

```text output
j=521987.70244261174
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionEllipse(0, 40);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```

```text output
SectionsError: status=1 code=invalid_input input=width reason=must be finite and greater than 0
```

### Use f32

This program calls `f32.torsionEllipse` with the same inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionEllipse(60, 40);
console.log(`j=${j}`);
```

```text output
j=521987.71875
```

## Go

### Get a result

This program calls `TorsionEllipse` with an ellipse that is 60 mm wide and 40 mm high.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionEllipse(60.0, 40.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=521987.70244261174
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionEllipse(0.0, 40.0)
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

This program calls `TorsionEllipse` with float32 inputs.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionEllipse[float32](60, 40)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
j=521987.72
```

## Perl

### Get a result

This program calls `torsion_ellipse` with an ellipse that is 60 mm wide and 40 mm high.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_ellipse);

my $j = torsion_ellipse( 60, 40 );
printf "j=%.15g\n", $j;
```

```text output
j=521987.702442612
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_ellipse);

my $ok = eval { torsion_ellipse( 0, 40 ); 1 };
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

This program calls `torsion_ellipse_f32` with the same inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_ellipse_f32);

my $j = torsion_ellipse_f32( 60, 40 );
printf "j=%.9g\n", $j;
```

```text output
j=521987.719
```

## MATLAB

### Get a result

This program calls `ricemath.sections.torsion_ellipse` with an ellipse that is 60 mm wide and 40 mm high.

```matlab run
j = ricemath.sections.torsion_ellipse(60, 40);
fprintf('j=%.15g\n', j);
```

```text output
j=521987.702442612
```

### Read an error

This program gives a width of 0 mm, which is not greater than zero.

```matlab run
[j, err] = ricemath.sections.torsion_ellipse(0, 40);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
empty=1 kind=invalid_input code=257 field=width
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
j = ricemath.sections.torsion_ellipse(single(60), single(40));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
class=single j=521987.719
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_ELLIPSE` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_ELLIPSE(60,40)
```

```text output
A1: 521987.702442612
```

### Read an error

This formula gives a width of 0 mm, which is not greater than zero.

```excel run
A1: =SECTIONS.TORSION_ELLIPSE(0,40)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_ELLIPSE_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_ELLIPSE_F32(60,40)
```

```text output
A1: 521987.71875
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_ELLIPSE` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_ELLIPSE(60,40)
```

```text output
A1: 521987.702442612
```

### Read an error

This formula gives a width of 0 mm, which is not greater than zero.

```xll run
A1: =SECTIONS.TORSION_ELLIPSE(0,40)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_ELLIPSE_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_ELLIPSE_F32(60,40)
```

```text output
A1: 521987.71875
```

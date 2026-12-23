# torsion_hollow_circle

This function gives the St. Venant torsion constant of a circular tube.
The inputs are the outer diameter and wall thickness in mm, and the result is J in mm⁴.

## Rust

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```rust run
use ricemath_sections::torsion_hollow_circle;
fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_hollow_circle(100.0_f64, 5.0)?;
    println!("j={j}");
    Ok(())
}
```
```text output
j=3376230.354904781
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```rust run
use ricemath_sections::torsion_hollow_circle;
fn main() {
    match torsion_hollow_circle(100.0_f64, 50.0) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```
```text output
InvalidInput { name: "thickness", reason: "must be less than half of the dimension it sits in" }
```

### Use f32

This program calculates J with single precision inputs.
```rust run
use ricemath_sections::torsion_hollow_circle;
fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_hollow_circle(100.0_f32, 5.0)?;
    println!("j={j}");
    Ok(())
}
```
```text output
j=3376230.5
```

## C

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double j;
    int32_t status = rm_sections_torsion_hollow_circle(100, 5, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```
```text output
j=3376230.3549047811
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    double j;
    rm_sections_error_detail d;
    int32_t status = rm_sections_torsion_hollow_circle(100, 50, &j, &d);
    printf("status=%d %s field=%s reason=%s\n", (int)status, rm_sections_error_kind_name(status), d.field, d.reason);
    return 0;
}
```
```text output
status=513 invalid_input field=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calculates J with single precision inputs.
```c run
#include "ricemath_sections.h"
#include <stdio.h>
int main(void) {
    float j;
    int32_t status = rm_sections_torsion_hollow_circle_f32(100.0F, 5.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```
```text output
j=3376230.5
```

## Python

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```python run
import pyrmathsections as sections
j = sections.torsion_hollow_circle(100.0, 5.0)
print(f"j={j}")
```
```text output
j=3376230.354904781
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```python run
import pyrmathsections as sections
try:
    sections.torsion_hollow_circle(100.0, 50.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```
```text output
InvalidInputError: status=1 invalid_input
name=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calculates J with single precision inputs.
```python run
import pyrmathsections as sections
j = sections.torsion_hollow_circle_f32(100.0, 5.0)
print(f"j={j:.9g}")
```
```text output
j=3376230.5
```

## JavaScript

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionHollowCircle(100, 5);
console.log(`j=${j}`);
```
```text output
j=3376230.354904781
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.torsionHollowCircle(100, 50);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
```
```text output
SectionsError: status=1 code=invalid_input input=thickness reason=must be less than half of the dimension it sits in
```

### Use f32

This program calculates J with single precision inputs.
```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";
const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionHollowCircle(100, 5);
console.log(`j=${j}`);
```
```text output
j=3376230.5
```

## Go

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionHollowCircle(100.0, 5.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```
```text output
j=3.376230354904781e+06
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.TorsionHollowCircle(100.0, 50.0)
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

This program calculates J with single precision inputs.
```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionHollowCircle[float32](100, 5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```
```text output
j=3.3762305e+06
```

## Perl

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_hollow_circle);
my $j = torsion_hollow_circle( 100, 5 );
printf "j=%.15g\n", $j;
```
```text output
j=3376230.35490478
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_hollow_circle);
my $ok = eval { torsion_hollow_circle( 100, 50 ); 1 };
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

This program calculates J with single precision inputs.
```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_hollow_circle_f32);
my $j = torsion_hollow_circle_f32( 100, 5 );
printf "j=%.9g\n", $j;
```
```text output
j=3376230.5
```

## MATLAB

### Get a result

This program calculates J for a tube with an outer diameter of 100 mm and a wall thickness of 5 mm.

```matlab run
j = ricemath.sections.torsion_hollow_circle(100, 5);
fprintf('j=%.15g\n', j);
```
```text output
j=3376230.35490478
```

### Read an error

This program gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```matlab run
[j, err] = ricemath.sections.torsion_hollow_circle(100, 50);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```
```text output
empty=1 kind=invalid_input code=513 field=thickness
```

### Use f32

This program calculates J with single precision inputs.
```matlab run
j = ricemath.sections.torsion_hollow_circle(single(100), single(5));
fprintf('class=%s j=%.9g\n', class(j), j);
```
```text output
class=single j=3376230.5
```

## Excel

### Get a result

This formula calls `SECTIONS.TORSION_HOLLOW_CIRCLE` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE(100,5)
```

```text output
A1: 3376230.35490478
```

### Read an error

This formula gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```excel run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE(100,50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_HOLLOW_CIRCLE_F32` with the same inputs.

```excel run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE_F32(100,5)
```

```text output
A1: 3376230.5
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.TORSION_HOLLOW_CIRCLE` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE(100,5)
```

```text output
A1: 3376230.35490478
```

### Read an error

This formula gives an incorrect wall thickness of 50 mm for an outer diameter of 100 mm.

```xll run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE(100,50)
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.TORSION_HOLLOW_CIRCLE_F32` with the same inputs.

```xll run
A1: =SECTIONS.TORSION_HOLLOW_CIRCLE_F32(100,5)
```

```text output
A1: 3376230.5
```

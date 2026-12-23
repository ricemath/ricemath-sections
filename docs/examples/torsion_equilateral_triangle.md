# torsion_equilateral_triangle

This function gives the St. Venant torsion constant of a solid equilateral triangle.
The input is the side length in mm, and the result is J in mm⁴.
This page has no Excel example yet.
New rows add the checker support and the Excel sections later.

## Rust

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```rust run
use ricemath_sections::torsion_equilateral_triangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_equilateral_triangle(60.0_f64)?;
    println!("j={j}");
    Ok(())
}
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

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
```

### Use f32

This program calculates J with single precision inputs.

```rust run
use ricemath_sections::torsion_equilateral_triangle;

fn main() -> Result<(), ricemath_sections::Error> {
    let j = torsion_equilateral_triangle(60.0_f32)?;
    println!("j={j}");
    Ok(())
}
```

```text output
```

## C

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double j;
    int32_t status = rm_sections_torsion_equilateral_triangle(60, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.17g\n", j);
    return 0;
}
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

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
```

### Use f32

This program calculates J with single precision inputs.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float j;
    int32_t status = rm_sections_torsion_equilateral_triangle_f32(60.0F, &j, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("j=%.9g\n", (double)j);
    return 0;
}
```

```text output
```

## Python

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```python run
import pyrmathsections as sections

j = sections.torsion_equilateral_triangle(60.0)
print(f"j={j}")
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

```python run
import pyrmathsections as sections

try:
    sections.torsion_equilateral_triangle(0.0)
except sections.InvalidInputError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"name={error.name} reason={error.reason}")
```

```text output
```

### Use f32

This program calculates J with single precision inputs.

```python run
import pyrmathsections as sections

j = sections.torsion_equilateral_triangle_f32(60.0)
print(f"j={j:.9g}")
```

```text output
```

## JavaScript

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f64.torsionEquilateralTriangle(60);
console.log(`j=${j}`);
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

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
```

### Use f32

This program calculates J with single precision inputs.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const j = m.f32.torsionEquilateralTriangle(60);
console.log(`j=${j}`);
```

```text output
```

## Go

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	j, err := sections.TorsionEquilateralTriangle(60.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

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
	j, err := sections.TorsionEquilateralTriangle[float32](60)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("j=%v\n", j)
}
```

```text output
```

## Perl

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle);

my $j = torsion_equilateral_triangle( 60 );
printf "j=%.15g\n", $j;
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle);

my $ok = eval { torsion_equilateral_triangle( 0 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s field=%s reason=%s\n", ref $error, $error->kind_name,
        $error->field, $error->reason;
}
```

```text output
```

### Use f32

This program calculates J with single precision inputs.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(torsion_equilateral_triangle_f32);

my $j = torsion_equilateral_triangle_f32( 60 );
printf "j=%.9g\n", $j;
```

```text output
```

## MATLAB

### Get a result

This program calculates J for a triangle with a side length of 60 mm.

```matlab run
j = ricemath.sections.torsion_equilateral_triangle(60);
fprintf('j=%.15g\n', j);
```

```text output
```

### Read an error

This program gives an incorrect side length of 0 mm.

```matlab run
[j, err] = ricemath.sections.torsion_equilateral_triangle(0);
fprintf('empty=%d kind=%s code=%d field=%s\n', isempty(j), err.kind_name, err.code, err.field);
```

```text output
```

### Use f32

This program calculates J with single precision inputs.

```matlab run
j = ricemath.sections.torsion_equilateral_triangle(single(60));
fprintf('class=%s j=%.9g\n', class(j), j);
```

```text output
```

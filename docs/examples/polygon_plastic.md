# polygon_plastic

Polygon_plastic is a function that calculates the plastic moduli of any simple polygon. It also finds the two lines that cut the area into equal halves.
The inputs are at least three corners with x and y in one length unit (here mm).
The result has zpx and zpy in mm³, and x_pna and y_pna in mm.

## Rust

### Get a result

This program calculates the plastic moduli of a rectangle of 100 mm by 200 mm from its four corners.

```rust run
use ricemath_sections::polygon_plastic;

fn main() -> Result<(), ricemath_sections::Error> {
    let p = polygon_plastic(&[[0.0_f64, 0.0], [100.0, 0.0], [100.0, 200.0], [0.0, 200.0]])?;
    println!("zpx={} zpy={}", p.zpx, p.zpy);
    println!("x_pna={} y_pna={}", p.x_pna, p.y_pna);
    Ok(())
}
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```rust run
use ricemath_sections::polygon_plastic;

fn main() {
    match polygon_plastic(&[[0.0_f64, 0.0], [100.0, 0.0]]) {
        Ok(_) => println!("no error"),
        Err(e) => println!("{e:?}"),
    }
}
```

```text output
TooFewVertices { count: 2 }
```

### Use f32

This program calculates the same plastic moduli in f32.

```rust run
use ricemath_sections::polygon_plastic;

fn main() -> Result<(), ricemath_sections::Error> {
    let p = polygon_plastic(&[[0.0_f32, 0.0], [100.0, 0.0], [100.0, 200.0], [0.0, 200.0]])?;
    println!("zpx={} zpy={}", p.zpx, p.zpy);
    println!("x_pna={} y_pna={}", p.x_pna, p.y_pna);
    Ok(())
}
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

## C

### Get a result

This program calls `rm_sections_polygon_plastic` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double xy[] = {0, 0, 100, 0, 100, 200, 0, 200};
    rm_sections_plastic p;
    int32_t status = rm_sections_polygon_plastic(xy, 4, &p, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("zpx=%.17g zpy=%.17g\n", p.zpx, p.zpy);
    printf("x_pna=%.17g y_pna=%.17g\n", p.x_pna, p.y_pna);
    return 0;
}
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const double xy[] = {0, 0, 100, 0};
    rm_sections_plastic p;
    rm_sections_error_detail d;
    int32_t status = rm_sections_polygon_plastic(xy, 2, &p, &d);
    printf("status=%d %s found=%llu\n", (int)status, rm_sections_error_kind_name(status), (unsigned long long)d.found);
    return 0;
}
```

```text output
status=2 too_few_vertices found=2
```

### Use f32

This program calls `rm_sections_polygon_plastic_f32` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    const float xy[] = {0.0F, 0.0F, 100.0F, 0.0F, 100.0F, 200.0F, 0.0F, 200.0F};
    rm_sections_plastic_f32 p;
    int32_t status = rm_sections_polygon_plastic_f32(xy, 4, &p, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("zpx=%.9g zpy=%.9g\n", (double)p.zpx, (double)p.zpy);
    printf("x_pna=%.9g y_pna=%.9g\n", (double)p.x_pna, (double)p.y_pna);
    return 0;
}
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

## Python

### Get a result

This program calls `polygon_plastic` with the same input.

```python run
import pyrmathsections as sections

p = sections.polygon_plastic([(0.0, 0.0), (100.0, 0.0), (100.0, 200.0), (0.0, 200.0)])
print(f"zpx={p.zpx} zpy={p.zpy}")
print(f"x_pna={p.x_pna} y_pna={p.y_pna}")
```

```text output
zpx=1000000.0 zpy=500000.0
x_pna=50.0 y_pna=100.0
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```python run
import pyrmathsections as sections

try:
    sections.polygon_plastic([(0.0, 0.0), (100.0, 0.0)])
except sections.TooFewVerticesError as error:
    print(f"{type(error).__name__}: status={error.status} {error.status_name}")
    print(f"count={error.count}")
```

```text output
TooFewVerticesError: status=2 too_few_vertices
count=2
```

### Use f32

This program calls `polygon_plastic_f32` with the same input.

```python run
import pyrmathsections as sections

p = sections.polygon_plastic_f32([(0.0, 0.0), (100.0, 0.0), (100.0, 200.0), (0.0, 200.0)])
print(f"zpx={p.zpx:.9g} zpy={p.zpy:.9g}")
print(f"x_pna={p.x_pna:.9g} y_pna={p.y_pna:.9g}")
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.polygonPlastic` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const p = m.f64.polygonPlastic([[0, 0], [100, 0], [100, 200], [0, 200]]);
console.log(`zpx=${p.zpx} zpy=${p.zpy}`);
console.log(`xPna=${p.xPna} yPna=${p.yPna}`);
```

```text output
zpx=1000000 zpy=500000
xPna=50 yPna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```js run
import { readFileSync } from "node:fs";
import { load, SectionsError } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
try {
  m.f64.polygonPlastic([[0, 0], [100, 0]]);
} catch (e) {
  if (!(e instanceof SectionsError)) throw e;
  console.log(`${e.name}: status=${e.status} code=${e.code} count=${e.count}`);
}
```

```text output
SectionsError: status=2 code=too_few_vertices count=2
```

### Use f32

This program calls `f32.polygonPlastic` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const p = m.f32.polygonPlastic([[0, 0], [100, 0], [100, 200], [0, 200]]);
console.log(`zpx=${p.zpx} zpy=${p.zpy}`);
console.log(`xPna=${p.xPna} yPna=${p.yPna}`);
```

```text output
zpx=1000000 zpy=500000
xPna=50 yPna=100
```

## Go

### Get a result

This program calls `PolygonPlastic` with the same input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p, err := sections.PolygonPlastic([][2]float64{{0, 0}, {100, 0}, {100, 200}, {0, 200}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("zpx=%v zpy=%v\n", p.Zpx, p.Zpy)
	fmt.Printf("x_pna=%v y_pna=%v\n", p.XPna, p.YPna)
}
```

```text output
zpx=1e+06 zpy=500000
x_pna=50 y_pna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```go run
package main

import (
	"errors"
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	_, err := sections.PolygonPlastic([][2]float64{{0, 0}, {100, 0}})
	var bad *sections.TooFewVerticesError
	if errors.As(err, &bad) {
		fmt.Printf("TooFewVerticesError: count=%d\n", bad.Count)
	}
}
```

```text output
TooFewVerticesError: count=2
```

### Use f32

This program calls `PolygonPlastic` with float32 input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p, err := sections.PolygonPlastic([][2]float32{{0, 0}, {100, 0}, {100, 200}, {0, 200}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("zpx=%v zpy=%v\n", p.Zpx, p.Zpy)
	fmt.Printf("x_pna=%v y_pna=%v\n", p.XPna, p.YPna)
}
```

```text output
zpx=1e+06 zpy=500000
x_pna=50 y_pna=100
```

## Perl

### Get a result

This program calls `polygon_plastic` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon_plastic);

my $p = polygon_plastic( [ [ 0, 0 ], [ 100, 0 ], [ 100, 200 ], [ 0, 200 ] ] );
printf "zpx=%.15g zpy=%.15g\n", @{$p}{qw(zpx zpy)};
printf "x_pna=%.15g y_pna=%.15g\n", @{$p}{qw(x_pna y_pna)};
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon_plastic);

my $ok = eval { polygon_plastic( [ [ 0, 0 ], [ 100, 0 ] ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: kind=%s found=%s\n", ref $error, $error->kind_name, $error->found;
}
```

```text output
Math::RiceMath::Sections::Error::TooFewVertices: kind=too_few_vertices found=2
```

### Use f32

This program calls `polygon_plastic_f32` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(polygon_plastic_f32);

my $p = polygon_plastic_f32( [ [ 0, 0 ], [ 100, 0 ], [ 100, 200 ], [ 0, 200 ] ] );
printf "zpx=%.9g zpy=%.9g\n", @{$p}{qw(zpx zpy)};
printf "x_pna=%.9g y_pna=%.9g\n", @{$p}{qw(x_pna y_pna)};
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

## MATLAB

### Get a result

This program calls `ricemath.sections.polygon_plastic` with the same input.

```matlab run
p = ricemath.sections.polygon_plastic([0 0 100 0 100 200 0 200]);
fprintf('zpx=%.15g zpy=%.15g\n', p.zpx, p.zpy);
fprintf('x_pna=%.15g y_pna=%.15g\n', p.x_pna, p.y_pna);
```

```text output
zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

### Read an error

This program gives only two vertices, so the polygon has too few vertices.

```matlab run
[p, err] = ricemath.sections.polygon_plastic([0 0 100 0]);
fprintf('empty=%d kind=%s code=%d\n', isempty(p), err.kind_name, err.code);
```

```text output
empty=1 kind=too_few_vertices code=2
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
p = ricemath.sections.polygon_plastic(single([0 0 100 0 100 200 0 200]));
fprintf('class=%s zpx=%.9g zpy=%.9g\n', class(p.zpx), p.zpx, p.zpy);
fprintf('x_pna=%.9g y_pna=%.9g\n', p.x_pna, p.y_pna);
```

```text output
class=single zpx=1000000 zpy=500000
x_pna=50 y_pna=100
```

## Excel

### Get a result

This formula calls `SECTIONS.POLYGON_PLASTIC` with the same inputs.

```excel run
A1: =SECTIONS.POLYGON_PLASTIC({0,0;100,0;100,200;0,200})
```

```text output
A1: 1000000
B1: 500000
C1: 50
D1: 100
```

### Read an error

This formula gives only two vertices, so the polygon has too few vertices.

```excel run
A1: =SECTIONS.POLYGON_PLASTIC({0,0;100,0})
```

```text output
A1: #VALUE!
```

### Use f32

This formula calls `SECTIONS.POLYGON_PLASTIC_F32` with the same inputs.

```excel run
A1: =SECTIONS.POLYGON_PLASTIC_F32({0,0;100,0;100,200;0,200})
```

```text output
A1: 1000000
B1: 500000
C1: 50
D1: 100
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.POLYGON_PLASTIC` with the same inputs.

```xll run
A1: =SECTIONS.POLYGON_PLASTIC({0,0;100,0;100,200;0,200})
```

```text output
A1: 1000000
B1: 500000
C1: 50
D1: 100
```

### Read an error

This formula gives only two vertices, so the polygon has too few vertices.

```xll run
A1: =SECTIONS.POLYGON_PLASTIC({0,0;100,0})
```

```text output
A1: #NUM!
```

### Use f32

This formula calls `SECTIONS.POLYGON_PLASTIC_F32` with the same inputs.

```xll run
A1: =SECTIONS.POLYGON_PLASTIC_F32({0,0;100,0;100,200;0,200})
```

```text output
A1: 1000000
B1: 500000
C1: 50
D1: 100
```

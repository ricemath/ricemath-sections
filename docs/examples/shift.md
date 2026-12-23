# shift

This function has no error result.
`shift` moves centroidal moments in mm⁴ to parallel axes and returns moments in mm⁴.
For this 100 mm by 200 mm rectangle, inputs include area in mm² and centroid offsets in mm.

## Rust

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```rust run
use ricemath_sections::{shift, Moments};

fn main() {
    let m = Moments::<f64> {
        ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        ixy: 0.0,
    };
    let out = shift(m, 20000.0, 25.0, -30.0);
    println!("ixx={:.3} iyy={:.3} ixy={:.3} mm^4", out.ixx, out.iyy, out.ixy);
}
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```rust run
use ricemath_sections::{shift, Moments};

fn main() {
    let m = Moments::<f32> {
        ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        ixy: 0.0,
    };
    let out = shift(m, 20000.0, 25.0, -30.0);
    println!("ixx={:.3} iyy={:.3} ixy={:.3} mm^4", out.ixx, out.iyy, out.ixy);
}
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## C

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double ixx = 100.0 * 200.0 * 200.0 * 200.0 / 12.0;
    double iyy = 200.0 * 100.0 * 100.0 * 100.0 / 12.0;
    rm_sections_moments out;
    int32_t status = rm_sections_shift(ixx, iyy, 0.0, 20000.0, 25.0, -30.0, &out, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("status=%d\n", (int)status);
        return 1;
    }
    printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", (double)out.ixx, (double)out.iyy, (double)out.ixy);
    return 0;
}
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    float ixx = 100.0F * 200.0F * 200.0F * 200.0F / 12.0F;
    float iyy = 200.0F * 100.0F * 100.0F * 100.0F / 12.0F;
    rm_sections_moments_f32 out;
    int32_t status = rm_sections_shift_f32(ixx, iyy, 0.0F, 20000.0F, 25.0F, -30.0F, &out, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("status=%d\n", (int)status);
        return 1;
    }
    printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", (double)out.ixx, (double)out.iyy, (double)out.ixy);
    return 0;
}
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## Python

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```python run
import pyrmathsections as sections

m = sections.Moments(
    ixx=100.0 * 200.0 * 200.0 * 200.0 / 12.0,
    iyy=200.0 * 100.0 * 100.0 * 100.0 / 12.0,
    ixy=0.0,
)
out = sections.shift(m, 20000.0, 25.0, -30.0)
print(f"ixx={out.ixx:.3f} iyy={out.iyy:.3f} ixy={out.ixy:.3f} mm^4")
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```python run
import pyrmathsections as sections

m = sections.Moments(
    ixx=100.0 * 200.0 * 200.0 * 200.0 / 12.0,
    iyy=200.0 * 100.0 * 100.0 * 100.0 / 12.0,
    ixy=0.0,
)
out = sections.shift_f32(m, 20000.0, 25.0, -30.0)
print(f"ixx={out.ixx:.3f} iyy={out.iyy:.3f} ixy={out.ixy:.3f} mm^4")
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## JavaScript

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const sections = await load(readFileSync("ricemath_sections_wasm.wasm"));
const m = {
  ixx: 100 * 200 * 200 * 200 / 12,
  iyy: 200 * 100 * 100 * 100 / 12,
  ixy: 0,
};
const out = sections.f64.shift(m, 20000.0, 25.0, -30.0);
console.log(`ixx=${out.ixx.toFixed(3)} iyy=${out.iyy.toFixed(3)} ixy=${out.ixy.toFixed(3)} mm^4`);
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const sections = await load(readFileSync("ricemath_sections_wasm.wasm"));
const m = {
  ixx: 100 * 200 * 200 * 200 / 12,
  iyy: 200 * 100 * 100 * 100 / 12,
  ixy: 0,
};
const out = sections.f32.shift(m, 20000.0, 25.0, -30.0);
console.log(`ixx=${out.ixx.toFixed(3)} iyy=${out.iyy.toFixed(3)} ixy=${out.ixy.toFixed(3)} mm^4`);
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## Go

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```go run
package main

import (
    "fmt"

    sections "ricemath.com/sections"
)

func main() {
    m := sections.Moments[float64]{
        Ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        Iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        Ixy: 0,
    }
    out := sections.Shift(m, 20000.0, 25.0, -30.0)
    fmt.Printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", out.Ixx, out.Iyy, out.Ixy)
}
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```go run
package main

import (
    "fmt"

    sections "ricemath.com/sections"
)

func main() {
    m := sections.Moments[float32]{
        Ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        Iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        Ixy: 0,
    }
    out := sections.Shift(m, 20000.0, 25.0, -30.0)
    fmt.Printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", out.Ixx, out.Iyy, out.Ixy)
}
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## Perl

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(shift);

my $m = {
    ixx => 100 * 200 * 200 * 200 / 12,
    iyy => 200 * 100 * 100 * 100 / 12,
    ixy => 0,
};
my $out = shift($m, 20000.0, 25.0, -30.0);
printf "ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", $out->{ixx}, $out->{iyy}, $out->{ixy};
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(shift_f32);

my $m = {
    ixx => 100 * 200 * 200 * 200 / 12,
    iyy => 200 * 100 * 100 * 100 / 12,
    ixy => 0,
};
my $out = shift_f32($m, 20000.0, 25.0, -30.0);
printf "ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", $out->{ixx}, $out->{iyy}, $out->{ixy};
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## MATLAB

### Get a result

This program places the rectangle centroid 25 mm right and 30 mm below the new axes.

```matlab run
ixx = 100 * 200 * 200 * 200 / 12;
iyy = 200 * 100 * 100 * 100 / 12;
out = ricemath.sections.shift(ixx, iyy, 0, 20000.0, 25.0, -30.0);
fprintf('ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n', out.ixx, out.iyy, out.ixy);
```

```text output
ixx=84666666.667 iyy=29166666.667 ixy=-15000000.000 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```matlab run
ixx = single(100 * 200 * 200 * 200 / 12);
iyy = single(200 * 100 * 100 * 100 / 12);
out = ricemath.sections.shift(ixx, iyy, single(0), single(20000.0), single(25.0), single(-30.0));
fprintf('ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n', out.ixx, out.iyy, out.ixy);
```

```text output
ixx=84666672.000 iyy=29166668.000 ixy=-15000000.000 mm^4
```

## Excel

### Get a result

This formula calls `SECTIONS.SHIFT` with the same inputs.

```excel run
A1: =SECTIONS.SHIFT({66666666.666666664,16666666.666666666,0},20000,25,-30)
```

```text output
A1: 84666666.6666667
B1: 29166666.6666667
C1: -15000000
```

### Use f32

This formula calls `SECTIONS.SHIFT_F32` with the same inputs.

```excel run
A1: =SECTIONS.SHIFT_F32({66666666.666666664,16666666.666666666,0},20000,25,-30)
```

```text output
A1: 84666672
B1: 29166668
C1: -15000000
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.SHIFT` with the same inputs.

```xll run
A1: =SECTIONS.SHIFT({66666666.666666664,16666666.666666666,0},20000,25,-30)
```

```text output
A1: 84666666.6666667
B1: 29166666.6666667
C1: -15000000
```

### Use f32

This formula calls `SECTIONS.SHIFT_F32` with the same inputs.

```xll run
A1: =SECTIONS.SHIFT_F32({66666666.666666664,16666666.666666666,0},20000,25,-30)
```

```text output
A1: 84666672
B1: 29166668
C1: -15000000
```

# rotate

This function has no error result.
`rotate` gives second moments about axes turned counterclockwise by an angle in radians.
The input and output moments use mm⁴ in these 100 mm by 200 mm rectangle examples.

## Rust

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```rust run
use ricemath_sections::{rotate, Moments};

fn main() {
    let m = Moments::<f64> {
        ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        ixy: 0.0,
    };
    let out = rotate(m, 0.5);
    println!("ixx={:.3} iyy={:.3} ixy={:.3} mm^4", out.ixx, out.iyy, out.ixy);
}
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```rust run
use ricemath_sections::{rotate, Moments};

fn main() {
    let m = Moments::<f32> {
        ixx: 100.0 * 200.0 * 200.0 * 200.0 / 12.0,
        iyy: 200.0 * 100.0 * 100.0 * 100.0 / 12.0,
        ixy: 0.0,
    };
    let out = rotate(m, 0.5);
    println!("ixx={:.3} iyy={:.3} ixy={:.3} mm^4", out.ixx, out.iyy, out.ixy);
}
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## C

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    double ixx = 100.0 * 200.0 * 200.0 * 200.0 / 12.0;
    double iyy = 200.0 * 100.0 * 100.0 * 100.0 / 12.0;
    rm_sections_moments out;
    int32_t status = rm_sections_rotate(ixx, iyy, 0.0, 0.5, &out, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("status=%d\n", (int)status);
        return 1;
    }
    printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", (double)out.ixx, (double)out.iyy, (double)out.ixy);
    return 0;
}
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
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
    int32_t status = rm_sections_rotate_f32(ixx, iyy, 0.0F, 0.5F, &out, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("status=%d\n", (int)status);
        return 1;
    }
    printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", (double)out.ixx, (double)out.iyy, (double)out.ixy);
    return 0;
}
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## Python

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```python run
import pyrmathsections as sections

m = sections.Moments(
    ixx=100.0 * 200.0 * 200.0 * 200.0 / 12.0,
    iyy=200.0 * 100.0 * 100.0 * 100.0 / 12.0,
    ixy=0.0,
)
out = sections.rotate(m, 0.5)
print(f"ixx={out.ixx:.3f} iyy={out.iyy:.3f} ixy={out.ixy:.3f} mm^4")
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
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
out = sections.rotate_f32(m, 0.5)
print(f"ixx={out.ixx:.3f} iyy={out.iyy:.3f} ixy={out.ixy:.3f} mm^4")
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## JavaScript

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const sections = await load(readFileSync("ricemath_sections_wasm.wasm"));
const m = {
  ixx: 100 * 200 * 200 * 200 / 12,
  iyy: 200 * 100 * 100 * 100 / 12,
  ixy: 0,
};
const out = sections.f64.rotate(m, 0.5);
console.log(`ixx=${out.ixx.toFixed(3)} iyy=${out.iyy.toFixed(3)} ixy=${out.ixy.toFixed(3)} mm^4`);
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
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
const out = sections.f32.rotate(m, 0.5);
console.log(`ixx=${out.ixx.toFixed(3)} iyy=${out.iyy.toFixed(3)} ixy=${out.ixy.toFixed(3)} mm^4`);
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## Go

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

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
    out := sections.Rotate(m, 0.5)
    fmt.Printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", out.Ixx, out.Iyy, out.Ixy)
}
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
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
    out := sections.Rotate(m, 0.5)
    fmt.Printf("ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", out.Ixx, out.Iyy, out.Ixy)
}
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## Perl

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(rotate);

my $m = {
    ixx => 100 * 200 * 200 * 200 / 12,
    iyy => 200 * 100 * 100 * 100 / 12,
    ixy => 0,
};
my $out = rotate($m, 0.5);
printf "ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", $out->{ixx}, $out->{iyy}, $out->{ixy};
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(rotate_f32);

my $m = {
    ixx => 100 * 200 * 200 * 200 / 12,
    iyy => 200 * 100 * 100 * 100 / 12,
    ixy => 0,
};
my $out = rotate_f32($m, 0.5);
printf "ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n", $out->{ixx}, $out->{iyy}, $out->{ixy};
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## MATLAB

### Get a result

This program turns the axes of a 100 mm by 200 mm rectangle by 0.5 radians.

```matlab run
ixx = 100 * 200 * 200 * 200 / 12;
iyy = 200 * 100 * 100 * 100 / 12;
out = ricemath.sections.rotate(ixx, iyy, 0, 0.5);
fprintf('ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n', out.ixx, out.iyy, out.ixy);
```

```text output
ixx=55174224.313 iyy=28159109.020 ixy=21036774.620 mm^4
```

### Use f32

This program uses f32 inputs for the same rectangle.

```matlab run
ixx = single(100 * 200 * 200 * 200 / 12);
iyy = single(200 * 100 * 100 * 100 / 12);
out = ricemath.sections.rotate(ixx, iyy, single(0), single(0.5));
fprintf('ixx=%.3f iyy=%.3f ixy=%.3f mm^4\n', out.ixx, out.iyy, out.ixy);
```

```text output
ixx=55174224.000 iyy=28159112.000 ixy=21036774.000 mm^4
```

## Excel

### Get a result

This formula calls `SECTIONS.ROTATE` with the same inputs.

```excel run
A1: =SECTIONS.ROTATE({66666666.666666664,16666666.666666666,0},0.5)
```

```text output
A1: 55174224.3133702
B1: 28159109.0199632
C1: 21036774.6201974
```

### Use f32

This formula calls `SECTIONS.ROTATE_F32` with the same inputs.

```excel run
A1: =SECTIONS.ROTATE_F32({66666666.666666664,16666666.666666666,0},0.5)
```

```text output
A1: 55174224
B1: 28159112
C1: 21036774
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.ROTATE` with the same inputs.

```xll run
A1: =SECTIONS.ROTATE({66666666.666666664,16666666.666666666,0},0.5)
```

```text output
A1: 55174224.3133702
B1: 28159109.0199632
C1: 21036774.6201974
```

### Use f32

This formula calls `SECTIONS.ROTATE_F32` with the same inputs.

```xll run
A1: =SECTIONS.ROTATE_F32({66666666.666666664,16666666.666666666,0},0.5)
```

```text output
A1: 55174224
B1: 28159112
C1: 21036774
```

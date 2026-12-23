# principal

Principal is a function that finds the principal second moments of a section. It also finds the angle from the x axis to the axis of the larger moment.
The inputs are ixx, iyy and ixy in mm⁴. The result has i1 and i2 in mm⁴, and theta in radians.
This function has no error result.

## Rust

### Get a result

This program finds the principal moments of a section with ixx 80000000, iyy 20000000 and ixy 10000000.

```rust run
use ricemath_sections::{Moments, principal};

fn main() {
    let p = principal(Moments { ixx: 80_000_000.0_f64, iyy: 20_000_000.0, ixy: 10_000_000.0 });
    println!("i1={} i2={} theta={}", p.i1, p.i2, p.theta);
}
```

```text output
i1=81622776.6016838 i2=18377223.39831621 theta=-0.1608752771983211
```

### Use f32

This program finds the same principal moments in f32.

```rust run
use ricemath_sections::{Moments, principal};

fn main() {
    let p = principal(Moments { ixx: 80_000_000.0_f32, iyy: 20_000_000.0, ixy: 10_000_000.0 });
    println!("i1={} i2={} theta={}", p.i1, p.i2, p.theta);
}
```

```text output
i1=81622776 i2=18377224 theta=-0.16087528
```

## C

### Get a result

This program calls `rm_sections_principal` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    struct rm_sections_principal p;
    int32_t status = rm_sections_principal(80000000.0, 20000000.0, 10000000.0, &p, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("i1=%.17g i2=%.17g theta=%.17g\n", p.i1, p.i2, p.theta);
    return 0;
}
```

```text output
i1=81622776.601683795 i2=18377223.398316208 theta=-0.16087527719832109
```

### Use f32

This program calls `rm_sections_principal_f32` with the same input.

```c run
#include "ricemath_sections.h"
#include <stdio.h>

int main(void) {
    struct rm_sections_principal_f32 p;
    int32_t status = rm_sections_principal_f32(80000000.0F, 20000000.0F, 10000000.0F, &p, NULL);
    if (status != RM_SECTIONS_OK) {
        printf("error: %s\n", rm_sections_error_kind_name(status));
        return 1;
    }
    printf("i1=%.9g i2=%.9g theta=%.9g\n", (double)p.i1, (double)p.i2, (double)p.theta);
    return 0;
}
```

```text output
i1=81622776 i2=18377224 theta=-0.160875276
```

## Python

### Get a result

This program calls `principal` with the same input.

```python run
import pyrmathsections as sections

p = sections.principal(sections.Moments(ixx=80000000.0, iyy=20000000.0, ixy=10000000.0))
print(f"i1={p.i1} i2={p.i2} theta={p.theta}")
```

```text output
i1=81622776.6016838 i2=18377223.39831621 theta=-0.1608752771983211
```

### Use f32

This program calls `principal_f32` with the same input.

```python run
import pyrmathsections as sections

p = sections.principal_f32(sections.Moments(ixx=80000000.0, iyy=20000000.0, ixy=10000000.0))
print(f"i1={p.i1:.9g} i2={p.i2:.9g} theta={p.theta:.9g}")
```

```text output
i1=81622776 i2=18377224 theta=-0.160875276
```

## JavaScript

### Get a result

This program loads the wasm module and calls `f64.principal` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const p = m.f64.principal({ ixx: 80000000, iyy: 20000000, ixy: 10000000 });
console.log(`i1=${p.i1} i2=${p.i2} theta=${p.theta}`);
```

```text output
i1=81622776.6016838 i2=18377223.39831621 theta=-0.1608752771983211
```

### Use f32

This program calls `f32.principal` with the same input.

```js run
import { readFileSync } from "node:fs";
import { load } from "./sections.js";

const m = await load(readFileSync("ricemath_sections_wasm.wasm"));
const p = m.f32.principal({ ixx: 80000000, iyy: 20000000, ixy: 10000000 });
console.log(`i1=${p.i1} i2=${p.i2} theta=${p.theta}`);
```

```text output
i1=81622776 i2=18377224 theta=-0.16087527573108673
```

## Go

### Get a result

This program calls `PrincipalOf` with the same input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p := sections.PrincipalOf(sections.Moments[float64]{Ixx: 80000000, Iyy: 20000000, Ixy: 10000000})
	fmt.Printf("i1=%v i2=%v theta=%v\n", p.I1, p.I2, p.Theta)
}
```

```text output
i1=8.16227766016838e+07 i2=1.8377223398316205e+07 theta=-0.1608752771983211
```

### Use f32

This program calls `PrincipalOf` with float32 input.

```go run
package main

import (
	"fmt"

	sections "ricemath.com/sections"
)

func main() {
	p := sections.PrincipalOf(sections.Moments[float32]{Ixx: 80000000, Iyy: 20000000, Ixy: 10000000})
	fmt.Printf("i1=%v i2=%v theta=%v\n", p.I1, p.I2, p.Theta)
}
```

```text output
i1=8.1622776e+07 i2=1.8377224e+07 theta=-0.16087528
```

## Perl

### Get a result

This program calls `principal` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(principal);

my $p = principal( { ixx => 80000000, iyy => 20000000, ixy => 10000000 } );
printf "i1=%.15g i2=%.15g theta=%.15g\n", @{$p}{qw(i1 i2 theta)};
```

```text output
i1=81622776.6016838 i2=18377223.3983162 theta=-0.160875277198321
```

### Use f32

This program calls `principal_f32` with the same input.

```perl run
use strict;
use warnings;
use Math::RiceMath::Sections qw(principal_f32);

my $p = principal_f32( { ixx => 80000000, iyy => 20000000, ixy => 10000000 } );
printf "i1=%.9g i2=%.9g theta=%.9g\n", @{$p}{qw(i1 i2 theta)};
```

```text output
i1=81622776 i2=18377224 theta=-0.160875276
```

## MATLAB

### Get a result

This program calls `ricemath.sections.principal` with the same input.

```matlab run
p = ricemath.sections.principal(80000000, 20000000, 10000000);
fprintf('i1=%.15g i2=%.15g theta=%.15g\n', p.i1, p.i2, p.theta);
```

```text output
i1=81622776.6016838 i2=18377223.3983162 theta=-0.160875277198321
```

### Use f32

This program gives single inputs, so the f32 function calculates the result.

```matlab run
p = ricemath.sections.principal(single(80000000), single(20000000), single(10000000));
fprintf('class=%s i1=%.9g i2=%.9g theta=%.9g\n', class(p.i1), p.i1, p.i2, p.theta);
```

```text output
class=single i1=81622776 i2=18377224 theta=-0.160875276
```

## Excel

### Get a result

This formula calls `SECTIONS.PRINCIPAL` with the same inputs.

```excel run
A1: =SECTIONS.PRINCIPAL({80000000,20000000,10000000})
```

```text output
A1: 81622776.6016838
B1: 18377223.3983162
C1: -0.160875277198321
```

### Use f32

This formula calls `SECTIONS.PRINCIPAL_F32` with the same inputs.

```excel run
A1: =SECTIONS.PRINCIPAL_F32({80000000,20000000,10000000})
```

```text output
A1: 81622776
B1: 18377224
C1: -0.160875275731087
```

## Excel XLL

### Get a result

This formula calls `SECTIONS.PRINCIPAL` with the same inputs.

```xll run
A1: =SECTIONS.PRINCIPAL({80000000,20000000,10000000})
```

```text output
A1: 81622776.6016838
B1: 18377223.3983162
C1: -0.160875277198321
```

### Use f32

This formula calls `SECTIONS.PRINCIPAL_F32` with the same inputs.

```xll run
A1: =SECTIONS.PRINCIPAL_F32({80000000,20000000,10000000})
```

```text output
A1: 81622776
B1: 18377224
C1: -0.160875275731087
```

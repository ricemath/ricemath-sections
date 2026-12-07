"""Check the examples files docs/examples/*.md (standard library only).

Each fenced block with the info string "<lang> run" is a complete program. The block that
follows it must be a "text output" block. The checker builds and runs each program with the
crate's own built library and compares its standard output with the output block.
Excel and Excel XLL blocks are cell formulas: the checker runs the same call in Rust and
compares the cell values.

Usage:
  python3 -I tools/check_examples.py              check every file
  python3 -I tools/check_examples.py --show       print the actual output of each block
  python3 -I tools/check_examples.py --update     paste the actual output into each output block
  python3 -I tools/check_examples.py --self-test  show that a bad file fails
"""

import asyncio
import os
import re
import shutil
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "examples-check"
LANGUAGES = [
    ("Rust", "rust"),
    ("C", "c"),
    ("Python", "python"),
    ("JavaScript", "js"),
    ("Go", "go"),
    ("Perl", "perl"),
    ("MATLAB", "matlab"),
    ("Excel", "excel"),
    ("Excel XLL", "xll"),
    ("Ada", "ada"),
]
TAG_OF = dict(LANGUAGES)
SUBSECTIONS = ["Get a result", "Read an error", "Use f32"]
FENCE = re.compile(r"^```(.*)$")
CARGO = ["cargo", "build", "--offline", "--locked", "-j", "2"]
LIB_SO = ROOT / "target" / "release" / "libricemath_sections_capi.so"
LIB_A = ROOT / "target" / "release" / "libricemath_sections_capi.a"
WASM = ROOT / "target" / "wasm" / "ricemath_sections_wasm.wasm"
MEX = ROOT / "target" / "matlab" / "ricemath_sections_mex.mex"
SECTION_FIELDS = [
    "area", "cx", "cy", "ixx", "iyy", "ixy", "polar", "i1", "i2", "theta", "rx", "ry", "r1", "r2",
    "c_left", "c_right", "c_bottom", "c_top", "zx_bottom", "zx_top", "zy_left", "zy_right",
    "zpx", "zpy",
]
# Rust calls that a cell formula can make: Excel name -> Rust expression of the argument.
CELL_CALLS = {"POLYGON": "ricemath_sections::polygon(&{args})"}


@@MID@@SELF_TEST = """# Selftest

The selftest function is a test. It has no inputs.

## Rust

### Get a result

Print a word.

```rust run
fn main() { println!("one"); }
```

```text output
two
```

### Read an error

Print a word.

```rust run
fn main() { println!("three"); }
```
"""


@@MAIN@@
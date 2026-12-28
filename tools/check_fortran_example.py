"""Check the complete Fortran program on fortran/README.md.

The program in the "## Example" section must equal fortran/example/rectangle.f90,
compile with gfortran against the C library that the gate built, run, and print
exactly the output block below it. Any other result fails.

Usage:
  check_fortran_example.py <C library link args...>
  check_fortran_example.py --self-test <C library link args...>
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
README = os.path.join(ROOT, "fortran", "README.md")
EXAMPLE = os.path.join(ROOT, "fortran", "example", "rectangle.f90")
RUNTIME = os.path.join(ROOT, "fortran", "src", "ricemath_sections.f90")


def example_section(text):
    """Return (program, output) from the ## Example section."""
    start = text.find("\n## Example\n")
    if start < 0:
        raise SystemExit("FAIL: fortran/README.md has no '## Example' section")
    end = text.find("\n## ", start + 1)
    section = text[start:end if end >= 0 else len(text)]
    blocks = re.findall(r"```(fortran|text)\n(.*?)```", section, re.DOTALL)
    programs = [body for kind, body in blocks if kind == "fortran"]
    outputs = [body for kind, body in blocks if kind == "text"]
    if len(programs) != 1 or len(outputs) != 1:
        raise SystemExit("FAIL: the Example section needs one fortran block and one text block")
    return programs[0], outputs[0]


def run_example(text, link_args, workdir):
    program, expected = example_section(text)
    if Path(EXAMPLE).read_text(encoding="utf-8") != program:
        raise SystemExit("FAIL: the Example program differs from fortran/example/rectangle.f90")
    src = os.path.join(workdir, "example.f90")
    Path(src).write_text(program, encoding="utf-8")
    exe = os.path.join(workdir, "example")
    compile_cmd = [
        "gfortran", "-std=f2018", "-Wall",
        f"-J{workdir}", f"-I{workdir}",
        RUNTIME, src, *link_args, "-o", exe,
    ]
    built = subprocess.run(compile_cmd, capture_output=True, text=True, check=False)
    if built.returncode != 0:
        raise SystemExit("FAIL: the example does not compile\n" + built.stderr)
    ran = subprocess.run([exe], capture_output=True, text=True, timeout=60, check=False)
    if ran.returncode != 0:
        raise SystemExit(f"FAIL: the example stopped with status {ran.returncode}\n{ran.stdout}{ran.stderr}")
    if ran.stdout.rstrip("\n") != expected.rstrip("\n"):
        raise SystemExit(
            "FAIL: the example prints something else\n"
            f"--- page ---\n{expected}--- program ---\n{ran.stdout}"
        )


def main(argv):
    self_test = bool(argv) and argv[0] == "--self-test"
    link_args = argv[1:] if self_test else argv
    with open(README, encoding="utf-8") as f:
        text = f.read()
    workdir = tempfile.mkdtemp(prefix="fortran_example_")
    try:
        if not self_test:
            run_example(text, link_args, workdir)
            print("fortran example: ok")
            return 0
        # Changing one number of the output block must make the check fail.
        start = text.find("\n## Example\n")
        out_start = text.find("```text\n", start) + len("```text\n")
        digit = re.search(r"\d", text[out_start:])
        if digit is None:
            raise SystemExit("FAIL: the Example output block has no number to change")
        pos = out_start + digit.start()
        changed = text[:pos] + ("9" if text[pos] != "9" else "8") + text[pos + 1:]
        try:
            run_example(changed, link_args, workdir)
        except SystemExit as stop:
            if str(stop).startswith("FAIL:"):
                print("fortran example self-test: ok (a changed number fails)")
                return 0
            raise
        raise SystemExit("FAIL: a changed number in the output did not fail the check")
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

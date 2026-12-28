"""Check the complete Fortran program on fortran/README.md.

The program in the "## Example" section must equal fortran/example/rectangle.f90,
compile with gfortran against the C library that the gate built, run, and print
exactly the output block below it. Any other result fails.

Usage:
  check_fortran_example.py <C library link args...>
  check_fortran_example.py --self-test <C library link args...>
"""

import asyncio
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = ROOT / "fortran" / "README.md"
EXAMPLE = ROOT / "fortran" / "example" / "rectangle.f90"
RUNTIME = ROOT / "fortran" / "src" / "ricemath_sections.f90"


class ExampleError(Exception):
    """A failed check of the Fortran example."""


async def _run_process(cmd: list[str], seconds: float) -> tuple[int, str, str]:
    """Run one command and return (status, stdout, stderr)."""
    proc = await asyncio.create_subprocess_exec(
        *cmd,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        out, err = await asyncio.wait_for(proc.communicate(), seconds)
    except TimeoutError:
        proc.kill()
        await proc.wait()
        message = f"FAIL: {cmd[0]} did not finish within {seconds} seconds"
        raise ExampleError(message) from None
    return proc.returncode or 0, out.decode("utf-8"), err.decode("utf-8")


def example_section(text: str) -> tuple[str, str]:
    """Return (program, output) from the ## Example section."""
    start = text.find("\n## Example\n")
    if start < 0:
        message = "FAIL: fortran/README.md has no '## Example' section"
        raise ExampleError(message)
    end = text.find("\n## ", start + 1)
    section = text[start : end if end >= 0 else len(text)]
    blocks = re.findall(r"```(fortran|text)\n(.*?)```", section, re.DOTALL)
    programs = [body for kind, body in blocks if kind == "fortran"]
    outputs = [body for kind, body in blocks if kind == "text"]
    if len(programs) != 1 or len(outputs) != 1:
        message = "FAIL: the Example section needs one fortran block and one text block"
        raise ExampleError(message)
    return programs[0], outputs[0]


def run_example(text: str, link_args: list[str], workdir: Path) -> None:
    """Compile, run and compare the example; raise ExampleError on any difference."""
    program, expected = example_section(text)
    if EXAMPLE.read_text(encoding="utf-8") != program:
        message = "FAIL: the Example program differs from fortran/example/rectangle.f90"
        raise ExampleError(message)
    src = workdir / "example.f90"
    src.write_text(program, encoding="utf-8")
    exe = workdir / "example"
    compile_cmd = [
        "gfortran",
        "-std=f2018",
        "-Wall",
        f"-J{workdir}",
        f"-I{workdir}",
        str(RUNTIME),
        str(src),
        *link_args,
        "-o",
        str(exe),
    ]
    built_status, _, built_err = asyncio.run(_run_process(compile_cmd, 300))
    if built_status != 0:
        message = "FAIL: the example does not compile\n" + built_err
        raise ExampleError(message)
    ran_status, ran_out, ran_err = asyncio.run(_run_process([str(exe)], 60))
    if ran_status != 0:
        message = f"FAIL: the example stopped with status {ran_status}\n{ran_out}{ran_err}"
        raise ExampleError(message)
    if ran_out.rstrip("\n") != expected.rstrip("\n"):
        message = (
            "FAIL: the example prints something else\n"
            f"--- page ---\n{expected}--- program ---\n{ran_out}"
        )
        raise ExampleError(message)


def self_test_text(text: str) -> str:
    """Return the README text with one number of the output block changed."""
    start = text.find("\n## Example\n")
    out_start = text.find("```text\n", start) + len("```text\n")
    digit = re.search(r"\d", text[out_start:])
    if digit is None:
        message = "FAIL: the Example output block has no number to change"
        raise ExampleError(message)
    pos = out_start + digit.start()
    replacement = "9" if text[pos] != "9" else "8"
    return text[:pos] + replacement + text[pos + 1 :]


def main(argv: list[str]) -> int:
    """Run the example check, or with --self-test, check that a changed number fails."""
    self_test = bool(argv) and argv[0] == "--self-test"
    link_args = argv[1:] if self_test else argv
    text = README.read_text(encoding="utf-8")
    workdir = Path(tempfile.mkdtemp(prefix="fortran_example_"))
    try:
        if not self_test:
            run_example(text, link_args, workdir)
            print("fortran example: ok")
            return 0
        changed = self_test_text(text)
        try:
            run_example(changed, link_args, workdir)
        except ExampleError as stop:
            if str(stop).startswith("FAIL:"):
                print("fortran example self-test: ok (a changed number fails)")
                return 0
            raise
        message = "FAIL: a changed number in the output did not fail the check"
        raise ExampleError(message)
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


if __name__ == "__main__":
    if shutil.which("gfortran") is None:
        print("FAIL: gfortran is not installed", file=sys.stderr)
        sys.exit(1)
    try:
        sys.exit(main(sys.argv[1:]))
    except ExampleError as failure:
        print(failure, file=sys.stderr)
        sys.exit(1)

"""Tests for tools/python/build_sdist.sh and the release workflow that calls it.

Run: python3 -I tools/test_build_sdist.py

Each script test copies the script into a temporary tree with its own python/ folder and a stub
maturin, so the repository's own licence files are never touched.
"""

import asyncio
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")

STUB = """#!/usr/bin/env bash
# Stub maturin: records what it saw in python/, then writes an archive file to --out.
set -eu
printf '%s\\n' "$@" > "$STUB_LOG"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$name" ]; then echo "present:$name" >> "$STUB_LOG"; fi
done
[ "${STUB_FAIL:-0}" = 0 ] || exit 3
out="$3"
mkdir -p "$out"
echo archive > "$out/pkg-0.1.0.tar.gz"
"""


async def _run_command(
    command: list[str], cwd: Path, env: dict[str, str]
) -> subprocess.CompletedProcess[str]:
    """Run a command in cwd with env and return its exit code and text output."""
    process = await asyncio.create_subprocess_exec(
        *command,
        cwd=cwd,
        env=env,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await process.communicate()
    return subprocess.CompletedProcess(command, process.returncode or 0, out.decode(), err.decode())


class BuildSdistScriptTest(unittest.TestCase):
    """The source package script moves the licence copies out of python/ and puts them back."""

    def setUp(self) -> None:
        """Make a temporary tree with the script, a stub maturin and the three licence files."""
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        (self.tmp / "tools" / "python").mkdir(parents=True)
        shutil.copy(ROOT / "tools" / "python" / "build_sdist.sh", self.tmp / "tools" / "python")
        (self.tmp / "python").mkdir()
        (self.tmp / "python" / "pyproject.toml").write_text("[project]\n")
        self.stub = self.tmp / "stub-maturin"
        self.stub.write_text(STUB)
        self.stub.chmod(0o755)
        self.log = self.tmp / "stub.log"
        self.env = os.environ | {"MATURIN": str(self.stub), "STUB_LOG": str(self.log)}
        self.env.pop("STUB_FAIL", None)
        for name in LICENCES:
            (self.tmp / name).write_text(f"text of {name}\n")

    def run_script(self, *args: str, fail: bool = False) -> subprocess.CompletedProcess[str]:
        """Run the copied script in the temporary tree; fail makes the stub maturin exit 3."""
        env = dict(self.env)
        if fail:
            env["STUB_FAIL"] = "1"
        script = str(self.tmp / "tools" / "python" / "build_sdist.sh")
        command = ["bash", script, *args]
        return asyncio.run(_run_command(command, self.tmp, env))

    def copies_in_python(self) -> list[str]:
        """Return the licence file names that are present in python/."""
        return [name for name in LICENCES if (self.tmp / "python" / name).exists()]

    def test_copies_present_build_exits_zero_and_copies_come_back(self) -> None:
        """With copies in python/, the build exits 0 without them and the copies are restored."""
        for name in LICENCES:
            shutil.copy(self.tmp / name, self.tmp / "python" / name)
        result = self.run_script("out")
        assert result.returncode == 0, result.stderr
        log = self.log.read_text().split("\n")
        assert log[:2] == ["sdist", "--out"]
        assert "present:LICENSE-MIT" not in log, "maturin ran with the copies in place"
        assert "present:NOTICE" not in log
        assert (self.tmp / "out" / "pkg-0.1.0.tar.gz").exists()
        for name in LICENCES:
            assert (self.tmp / "python" / name).read_text() == f"text of {name}\n"

    def test_copies_come_back_after_a_failed_build(self) -> None:
        """A failing maturin still leaves the copies in python/ after the script exits."""
        for name in LICENCES:
            shutil.copy(self.tmp / name, self.tmp / "python" / name)
        result = self.run_script("out", fail=True)
        assert result.returncode != 0
        for name in LICENCES:
            assert (self.tmp / "python" / name).read_text() == f"text of {name}\n"

    def test_no_copies_is_a_normal_build(self) -> None:
        """Without copies in python/, the build exits 0 and python/ gains no licence file."""
        result = self.run_script("out")
        assert result.returncode == 0, result.stderr
        assert self.copies_in_python() == []

    def test_usage_error_without_folder(self) -> None:
        """Running the script without an output folder is a usage error (exit 2)."""
        result = self.run_script()
        assert result.returncode == 2


class WorkflowSdistTest(unittest.TestCase):
    """The release workflow builds the source package only through the script."""

    def test_no_workflow_job_runs_maturin_sdist_directly(self) -> None:
        """No workflow file has a line that runs maturin sdist itself."""
        workflows = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
        assert workflows, "no workflow files found"
        direct = []
        for path in workflows:
            for number, line in enumerate(path.read_text().splitlines(), 1):
                code = line.split("#", 1)[0]
                if re.search(r"\bmaturin\s+sdist\b", code):
                    direct.append(f"{path.name}:{number}")
        assert direct == [], "these lines run maturin sdist directly"

    def test_sdist_job_calls_the_script(self) -> None:
        """The sdist job in wheels.yml calls the script with the sdist-out folder."""
        text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
        assert "bash tools/python/build_sdist.sh sdist-out" in text


if __name__ == "__main__":
    unittest.main()

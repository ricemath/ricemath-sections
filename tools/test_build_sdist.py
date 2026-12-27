"""Tests for tools/python/build_sdist.sh and the release workflow that calls it.

Run: python3 -I tools/test_build_sdist.py

Each script test copies the script into a temporary tree with its own python/ folder and a stub
maturin, so the repository's own licence files are never touched.
"""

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


class BuildSdistScriptTest(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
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
        env = dict(self.env)
        if fail:
            env["STUB_FAIL"] = "1"
        return subprocess.run(
            ["bash", str(self.tmp / "tools" / "python" / "build_sdist.sh"), *args],
            cwd=self.tmp, env=env, capture_output=True, text=True, check=False,
        )

    def copies_in_python(self):
        return [name for name in LICENCES if (self.tmp / "python" / name).exists()]

    def test_copies_present_build_exits_zero_and_copies_come_back(self):
        for name in LICENCES:
            shutil.copy(self.tmp / name, self.tmp / "python" / name)
        result = self.run_script("out")
        self.assertEqual(result.returncode, 0, result.stderr)
        log = self.log.read_text().split("\n")
        self.assertEqual(log[:2], ["sdist", "--out"])
        self.assertNotIn("present:LICENSE-MIT", log, "maturin ran with the copies in place")
        self.assertNotIn("present:NOTICE", log)
        self.assertTrue((self.tmp / "out" / "pkg-0.1.0.tar.gz").exists())
        for name in LICENCES:
            self.assertEqual((self.tmp / "python" / name).read_text(), f"text of {name}\n")

    def test_copies_come_back_after_a_failed_build(self):
        for name in LICENCES:
            shutil.copy(self.tmp / name, self.tmp / "python" / name)
        result = self.run_script("out", fail=True)
        self.assertNotEqual(result.returncode, 0)
        for name in LICENCES:
            self.assertEqual((self.tmp / "python" / name).read_text(), f"text of {name}\n")

    def test_no_copies_is_a_normal_build(self):
        result = self.run_script("out")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.copies_in_python(), [])

    def test_usage_error_without_folder(self):
        result = self.run_script()
        self.assertEqual(result.returncode, 2)


class WorkflowSdistTest(unittest.TestCase):
    def test_no_workflow_job_runs_maturin_sdist_directly(self):
        workflows = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
        self.assertTrue(workflows, "no workflow files found")
        direct = []
        for path in workflows:
            for number, line in enumerate(path.read_text().splitlines(), 1):
                code = line.split("#", 1)[0]
                if re.search(r"\bmaturin\s+sdist\b", code):
                    direct.append(f"{path.name}:{number}")
        self.assertEqual(direct, [], "these lines run maturin sdist directly")

    def test_sdist_job_calls_the_script(self):
        text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
        self.assertIn("bash tools/python/build_sdist.sh sdist-out", text)


if __name__ == "__main__":
    unittest.main()

Plan: fix two lint findings in tools/test_build_sdist.py (subprocess.run check=, dict(os.environ,...) -> dict union). Verify with ruff/refurb on that file and run the file tests.
Done: ruff clean, unittest 6 OK after edits. Committing.

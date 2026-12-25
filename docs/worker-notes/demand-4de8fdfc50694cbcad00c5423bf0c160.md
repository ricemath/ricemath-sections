Plan: read AGENTS.md, then cargo features, keep.rs, gen_keep.py, sdist script, workflow, docs.
- explored; now editing Cargo/lib.rs/keep.rs/gen_keep.py
- Cargo/lib.rs/keep.rs/gen_keep.py done, builds, 121 exports. next: _native.py fallback, threads test, sdist script, workflow, gate, docs
- sdist needs license-files=[] in pyproject (dup LICENSE conflict); testing sdist_install_check
- gate edited; next workflow jobs, docs, run gate
- docs done; gate run found 3 node test failures; fixing
- running full gate in background (log /tmp/gate2.log)
- fixed ruff; rerunning gate (/tmp/gate3.log)

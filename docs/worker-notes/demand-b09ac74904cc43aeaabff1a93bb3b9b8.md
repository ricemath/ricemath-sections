Plan: add tools/python/build_sdist.sh (moves 3 licence copies out of python/, runs maturin sdist, restores on EXIT), call it from wheels.yml/platform-wheels.yml, add test that workflows never run maturin sdist directly, wire into gate.
- 07:11 script, gate, workflow, changelog edited; sdist tests run

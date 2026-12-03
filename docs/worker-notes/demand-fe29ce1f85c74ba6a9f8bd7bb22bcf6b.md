Will add Python thread coverage, a checked example, the Python document, and the README section within the assigned file scope.
First inspect repository rules, replay helpers, and the C error-detail interface to preserve existing contracts.
Start with failing tests, then implement the example and documentation and run focused checks followed by the project gate.
Confirmed the C error-detail contract and replay table; wrote tests first for concurrent bits, cross-thread code decoding, example output, and documented exports. Building the C library before the expected missing-document test failure.
The initial example tests failed for the missing document as intended. Added the example and full API document; strict ruff found assertion, executable-mode and subprocess-style issues, and the README heading needs its exact existing spelling checked before insertion.
All 30 Python tests passed in 0.39 seconds, including the fourfold eight-worker replay and checked example. Corrected the last import-order lint finding; README adds only the Python section before the existing Sources, citations and licence heading (there is no heading named Licence). Running the full gate next.

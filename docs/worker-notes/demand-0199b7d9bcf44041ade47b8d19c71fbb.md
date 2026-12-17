# Worker notes demand-0199b7d9bcf44041ade47b8d19c71fbb
- Built functions per the expansion doc: IShape::symmetric_filleted and HollowRectangle::rounded.
- Plan: make the C ABI and wasm/TS exports for these agree with Rust, and fix the gate failures (docs/c-api.md plain-words mismatch, missing iShapeSymmetricFilleted example).
- Next: run tools/gate.sh to see the exact failures.

# Worker notes demand-92a43fc16bb74634be4fc9d4ec2f3f70
- Goal: C/wasm exports for X41 tapered flanges/fillets as listed in docs/expansion/x41-tapered-flanges-and-remainin.md.
- Plan: read the doc, check which functions are built, port to capi/ and wasm only if they exist in Rust.
- Fix gate: docs/c-api.md plain-words mismatch for HollowRectangle::rounded and IShape::symmetric_filleted.

# SECTIONS-X41-TAPERED-FLANGES-AND-REMAININ-C

Intent: export the already-built public functions from docs/expansion/x41 (IShape::symmetric_filleted and HollowRectangle::rounded) through the C ABI and wasm/JS/TS, matching existing layout and Rust results. Gate currently fails because docs/c-api.md plain words for those two differ from docs/pages/functions.md.

Plan: compare the two page texts, align them to the page-check rule, confirm C and wasm exports exist and agree with Rust, then run tools/gate.sh until the last line is GATE GREEN.

Tapered flanges and channel/tee/angle fillets stay later work; do not add them.

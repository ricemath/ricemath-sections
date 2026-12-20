# X41: tapered flanges and remaining fillets, inventory

Task SECTIONS-X41-TAPERED-FLANGES-AND-REMAININ-RS. Owner answer (hint of the task): leave tapered flanges
and channel, tee and angle fillets as later work (PLAN.md already lists them) and close this task with
this inventory. No function was added and no source, test, spec or fixture was changed.

Search: `rg -n -i "fillet|taper|rounded|flange" src` and `pub fn` listing of `src/i_shape.rs`,
`src/hollow_box_ellipse.rs`, `src/channel_tee.rs`, `src/angle_z.rs`, `src/composite.rs`, `src/polygon.rs`.

## Inventory

| Function in the plan | Status | Evidence |
|---|---|---|
| Root fillets of a symmetric I shape | Already present | `IShape::symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius)` at `src/i_shape.rs:255`; `IShape::root_radius` at `src/i_shape.rs:294`; spec `spec/i_shape.yaml`; test data `tests/data/i_fillet.tsv` |
| Rounded corners of a hollow rectangle (rounded box) | Already present | `HollowRectangle::rounded(width, height, thickness, outer_radius)` at `src/hollow_box_ellipse.rs:115` |
| Tapered flanges of rolled shapes (I, channel, tee) | Left out (later work) | No code in `src/` has a sloped flange. PLAN.md:55 lists it as later work. Needs a slope convention decision; no shape table may be copied (AGENTS.md section 1, item 3). See `docs/sverif/expansion.md` row S2. |
| Root fillets of a channel (`Channel::filleted`) | Left out (later work) | `Channel::new` in `src/channel_tee.rs:144` has sharp corners only. Owner answer: later work. See `docs/sverif/expansion.md` row S1. |
| Root fillets of a tee (`Tee::filleted`) | Left out (later work) | `Tee::new` in `src/channel_tee.rs:305` has sharp corners only. Owner answer: later work. |
| Root fillets of an angle (`Angle`) | Left out (later work) | `Angle::new` in `src/angle_z.rs:53` has sharp corners only. Owner answer: later work. |
| Rounded corners of a hollow section (HSS) | Partly present | `HollowRectangle::rounded` (above) covers the rounded hollow rectangle. A rounded hollow circle is not a separate item. |

## Notes for later tasks

- Functions already built are not repeated. The remaining later work is tapered flanges and the channel,
  tee and angle fillets. Each needs a new generator in `tools/oracle/` (a tools row) and a spec.
- Per PLAN.md "Later, not in 0.1", the finite-element torsion work is in `docs/expansion/x40-fem-torsion-constant-warping.md`.
- No new public function, no new file in `src/`, no change to `tests/`, `spec/` or `tools/`.
- Excel and XLL (task SECTIONS-X41-TAPERED-FLANGES-AND-REMAININ-MLXL): the two built functions, `HollowRectangle::rounded` and `IShape::symmetric_filleted`, are now in Excel as `HOLLOW_RECTANGLE_ROUNDED` and `I_SHAPE_SYMMETRIC_FILLETED`, and in the XLL. The MATLAB/Octave wrappers already had them. The other 20 later members stay deferred.

# X41: tapered flanges and remaining fillets (inventory)

Scope read: `PLAN.md` (later work: "fillets, rounded corners and tapered flanges of rolled shapes").

## Inventory at this head

| Item | Status | Where |
|---|---|---|
| I shape with symmetric circular root fillets, `IShape::symmetric_filleted(depth, flange_width, flange_thickness, web_thickness, root_radius)` | already present | `src/i_shape.rs:255`, spec `spec/i_shape.yaml`, `tests/i_fillet.rs` |
| `IShape::root_radius(&self) -> T` | already present | `src/i_shape.rs:294` |
| Rounded hollow rectangle (concentric outer corner radius), `HollowRectangle::rounded(width, height, thickness, outer_radius)` | already present | `src/hollow_box_ellipse.rs:115`, `tests/rounded_tube.rs` |
| Tapered flanges (flange thickness varying with distance from the web, rolled-shape taper) | left out, see below | none |
| Root fillets on channel, tee or angle | left out, see below | none (`src/channel_tee.rs`, `src/angle_z.rs` have no fillet parameter) |

## Left out, with reason

1. **Tapered flanges.** No function exists in `src/`. Building one needs an independent reference route
   (route O, mpmath). AGENTS.md section 2 forbids changing `tools/`, `tests/fixtures/` and `tests/common/`
   in an item row, and this task cannot add a generator formula or fixture without that change. A test that
   checks the function only against itself would not meet the task's "independent reference values" rule.
   Owner decision needed (see `NEEDS_OWNER.json`).
2. **Root fillets on channel, tee and angle.** Same reason as item 1: each needs a closed form with a
   reference route, and the spec would need routes O, S and P. Not started in this run.

## Public API added by this task

None. No code was changed.

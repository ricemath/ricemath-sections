Previously not caught: 43; killed by this row: 43; equivalent: 0.

All locations below are in `src/simd/aarch64.rs`, inside its test module.
The helpers are private, so their regression tests are in that same module.
No production code changes are needed. There are no equivalent mutants.

The private `zeros` and `val` helpers now explicitly require `Default`, and
`val` also requires `core::ops::Rem<Output = T>`. Both supported float types
already satisfy these bounds. This makes default-return and remainder mutations
compile on AArch64 so the regression tests, rather than type errors, reject them.

The native mutation command on a non-AArch64 target still reports these 43
mutants as MISSED: the entire module is excluded by target configuration.
These are execution exclusions, not equivalent mutations. The table accounts
for every native MISSED result and identifies the assertion that distinguishes
each mutation when the module is compiled and executed for AArch64.

In the table, `next`, `zeros`, `val`, `eq`, and `same` refer respectively to
`next_returns_and_updates_exact_state`,
`zeros_have_requested_length_and_positive_zero_{f32,f64}`,
`val_covers_specials_and_scales_{f32,f64}`,
`eq_accepts_only_matching_bits_or_two_nans_{f32,f64}`, and
`same_checks_every_lane_field_{f32,f64}`.

| Location | Mutation | Distinguishing code fact tested |
|---|---|---|
| 210:9 `next` | Return `0` | `next` must return the nonzero image of state one and update the caller's state. |
| 210:9 `next` | Return `1` | `next` must return zero for state zero and update a nonzero state to its exact image. |
| 210:12 `next` | `^=` to `&=` | `next` checks a high-bit seed whose exact image retains bits that AND removes. |
| 210:12 `next` | `^=` to `\|=` | `next` checks a mixed-bit seed whose exact image cancels overlapping bits. |
| 210:18 `next` | `<<` to `>>` | `next` checks the image of state one, whose low bit spreads toward higher bits. |
| 211:12 `next` | `^=` to `&=` | `next` checks exact state images rather than accepting any random stream. |
| 211:12 `next` | `^=` to `\|=` | `next` checks a mixed-bit seed whose second shift cancels overlapping bits. |
| 211:18 `next` | `>>` to `<<` | `next` checks a high-bit seed whose second shift contributes lower bits. |
| 212:12 `next` | `^=` to `&=` | `next` checks that state one returns its full nonzero image. |
| 212:12 `next` | `^=` to `\|=` | `next` checks a mixed-bit seed whose last shift cancels overlapping bits. |
| 212:18 `next` | `<<` to `>>` | `next` checks that the last shift contributes the expected upper bits. |
| 216:9 `zeros` | Return `vec![Default::default()]` | `zeros` requires the requested length for zero, one, and multiple elements. |
| 216:9 `zeros` | Return `vec![]` | `zeros` requires nonempty output for every positive requested length. |
| 221:9 `val` | Return `Default::default()` | `val` checks nonzero values and advancement to the exact next state. |
| 222:35 `val` | `/` to `%` | `val` requires half the minimum positive normal as a nonzero subnormal. |
| 222:35 `val` | `/` to `*` | `val` checks the exact bits of the positive subnormal. |
| 225:13 `val` | Delete `-` | `val` requires the negative-zero sign bit for special index one. |
| 227:13 `val` | Delete `-` | `val` requires a negative subnormal for special index three. |
| 229:13 `val` | Delete `-` | `val` requires negative maximum finite magnitude for special index five. |
| 230:20 `val` | `/` to `%` | `val` requires one quarter of maximum finite magnitude for special index six. |
| 230:20 `val` | `/` to `*` | `val` requires a finite value for special index six. |
| 232:13 `val` | Delete `-` | `val` requires negative one for special index eight. |
| 238:40 `val` | `>>` to `<<` | `val` checks an exact dyadic output for each of the four scales. |
| 240:14 `val` | `%` to `+` | `val` checks nonzero multiples of seven that must enter the special-value branch. |
| 240:14 `val` | `%` to `/` | `val` checks nonzero multiples of seven above seven that must enter the special-value branch. |
| 240:18 `val` | `==` to `!=` | `val` checks both selected special values and ordinary finite outputs. |
| 241:40 `val` | `>>` to `<<` | `val` checks successive special indices from known state images. |
| 241:46 `val` | `%` to `+` | `val` checks a nonzero special value rather than the fallback zero. |
| 241:46 `val` | `%` to `/` | `val` checks the signed-zero entry at index one rather than index zero. |
| 244:46 `val` | `>>` to `<<` | `val` checks a finite positive output with nonzero upper state bits. |
| 244:67 `val` | `/` to `%` | `val` checks the normalized upper-bit fraction through its exact dyadic output. |
| 244:67 `val` | `/` to `*` | `val` checks a finite output bounded by the selected scale. |
| 245:27 `val` | `-` to `+` | `val` checks negative finite outputs below the unit midpoint. |
| 245:27 `val` | `-` to `/` | `val` checks that the exact midpoint produces positive zero. |
| 245:34 `val` | `*` to `+` | `val` checks the negative finite output at the unit scale. |
| 245:34 `val` | `*` to `/` | `val` checks a nonunit scale with a nonzero output. |
| 248:9 `eq` | Return `false` | `eq` must accept equal finite values and two NaNs. |
| 248:9 `eq` | Return `true` | `eq` must reject distinct finite values and opposite signed zeros. |
| 248:21 `eq` | `&&` to `\|\|` | `eq` must reject exactly one NaN in either argument position. |
| 248:36 `eq` | `\|\|` to `&&` | `eq` must accept equal finite values even though neither is NaN. |
| 248:60 `eq` | `==` to `!=` | `eq` must accept matching finite bits and reject different finite bits. |
| 251:9 `same` | Return `false` | `same` must accept identical lane arrays and NaNs with different signs. |
| 251:9 `same` | Return `true` | `same` must reject a signed-zero mismatch at every field of either lane. |

The constants are exact integer images and inverse images of XOR shifts, and
exact dyadic floating-point values, not copied numerical fixtures. RNG images
were checked independently with symmetric differences of sets of bit positions.
The value tests do not use the equality helpers they are intended to validate.

Reproduce the architecture-aware mutation check with cargo-mutants 27.1.0:

```sh
CARGO_NET_OFFLINE=true \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER='qemu-aarch64 -L /usr/aarch64-linux-gnu' \
nice -n 10 cargo mutants -p ricemath-sections -f src/simd/aarch64.rs \
  --no-shuffle -j 2 --jobserver-tasks 2 \
  -C=--target=aarch64-unknown-linux-gnu \
  --cargo-test-arg=--lib --cargo-test-arg=simd::aarch64::tests \
  --cargo-test-arg=-- --cargo-test-arg=--skip \
  --cargo-test-arg=neon_matches_scalar -o target/mutants-aarch64-final
```

Only the pre-existing randomized comparison tests are filtered out of this
focused mutation run; the gate runs those separately. Two workers respect the
repository CPU limit.

Validation results:

- cargo-mutants 27.1.0: 43 tested, 43 caught, zero missed, timeout, or unviable.
- All nine new tests pass under QEMU in 0.39 seconds total in the focused run.
- The gate executes the full AArch64 unit and batch suites, including the new tests.
- `tools/gate.sh` exits zero with the last line `GATE GREEN`.

The gate's default staticcheck cache was read-only, so the successful run used
these environment overrides without changing any gate checks:

```sh
XDG_CACHE_HOME="$PWD/target/gate-cache" \
STATICCHECK_CACHE="$PWD/target/gate-cache/staticcheck" \
GOLANGCI_LINT_CACHE="$PWD/target/gate-cache/golangci-lint" \
nice -n 10 tools/gate.sh
```

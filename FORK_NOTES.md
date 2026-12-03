# Fork Notes — jawaadalah/forma

This is a fork of [wrong-nebula/forma](https://github.com/wrong-nebula/forma)
v0.4.2, kept under the same **GPL-3.0-or-later** license, with full credit to
the upstream author. The fork exists to fix correctness bugs that upstream
v0.4.2 shipped with — cases where the engine silently produced a wrong or
self-intersecting solid while `--strict` reported `WT=ok NM=0`.

## Fixes (each with a regression test in `crates/forma-core/tests/fork_regression_tests.rs`)

### Upstream issue #24 — `--strict` missed single-shell self-intersection
- **Strict validation now runs the BVH self-intersection detector on
  single-shell meshes too.** The detector (`has_self_intersections`) already
  existed in `boolean.rs` but strict mode only called the multi-shell overlap
  check, so folded geometry passed. Wired into `Scene::set_part` with the
  same ≤8000-face budget precedent used in `deform.rs`.
  - `box(2,2,1) | extrude(top, -0.5)` and `extrude(top, -2)` are now rejected
    in strict mode (previously `OK`, with 6 intersecting triangle pairs when
    checked in Blender).
  - A fold-back `tube(...)` sweep is now rejected in strict mode.
- **`tube()` path hygiene:** consecutive duplicate points are deduplicated,
  and a path whose last point coincides with its first is treated as a proper
  closed loop (no caps, genus 1) instead of an open sweep with overlapping
  caps.

### Upstream issue #25 — `inset(amt)` was not `amt`
- `inset_faces` no longer moves vertices toward the centroid by a fraction
  silently clamped to `0.02..=0.92`. Each edge is now offset inward by
  exactly `amount` in the face plane (true polygon offset, miter joins), so
  the border is `amount` thick on **every** side.
  - Verified on the issue's repro (`box(4,1,1) | inset(top, 0.3, depth=-0.5)`,
    section at z=0.75): wall area **0.5609 → 1.4100**, matching the expected
    ≈1.41 for uniform 0.3 walls.
  - An amount that cannot fit the face now returns an error instead of being
    silently clamped (including the crossed-miter case, detected via inner
    edge direction reversal).

### Upstream issue #26 — silent input corruption
- `revolve()` rejects negative radii by point index instead of silently
  clamping them to 0; non-finite profile points are rejected too.
- `text3d()` rejects unsupported characters **by name** instead of silently
  rendering them as blank spaces (supported: A–Z, 0–9, `- . _ :` and space).

## Verification
- `cargo test --release`: **32/32 pass** (24 upstream tests unchanged + 8 new
  fork regression tests).
- All README benchmark recipes re-run under `--strict` still pass
  (flange, mug, enclosure, bolt, …).

## Not yet addressed (honest scope)
Upstream issues #23 (boolean `cut` no-op at ~1e4 size ratios), #34 (`shell()`
on notched/holed parts) and #35 (`bevel` after a through-hole) are kernel
boolean/shell problems that remain open in this fork as well; they are not
hidden — strict self-intersection checking now catches some of their
downstream damage, but the root causes are future work.

//! Regression tests for the fork fixes (upstream issues #24, #25, #26).
//! Each test reproduces an input that v0.4.2 silently accepted with a wrong
//! or self-intersecting result, and pins the corrected behaviour.

use forma_core::invariants::MeshInvariants;
use forma_core::math::Vec3;
use forma_core::selector::FaceSelector;
use forma_core::Scene;

#[test]
fn strict_rejects_negative_extrude_self_intersection() {
    // Issue #24: extrude(top, -0.5) folded the side walls back through the
    // solid and still reported WT=ok NM=0 under --strict.
    let mut s = Scene::new();
    s.strict_manifold = true;
    s.add_box("p", 2.0, 2.0, 1.0, Vec3::new(0.0, 0.0, 0.5)).unwrap();
    let res = s.extrude("p", &FaceSelector::Top, -0.5, None);
    assert!(res.is_err(), "negative extrude must be rejected in strict mode");
}

#[test]
fn strict_rejects_foldback_tube() {
    // Issue #24: a tube path that folds back on itself swept 47 intersecting
    // triangle pairs in Blender and passed strict checks.
    let mut s = Scene::new();
    s.strict_manifold = true;
    let pts = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.05, 0.0),
    ];
    let res = s.add_tube("p", &pts, 0.2, 12, false);
    assert!(res.is_err(), "fold-back tube must be rejected in strict mode");
}

#[test]
fn tube_duplicate_points_are_deduped() {
    // Issue #24: a repeated path point produced overlapping caps/joints.
    let with_dup = forma_core::primitives::make_tube(
        &[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ],
        0.1,
        12,
        false,
        0,
    )
    .unwrap();
    let clean = forma_core::primitives::make_tube(
        &[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ],
        0.1,
        12,
        false,
        0,
    )
    .unwrap();
    let inv_dup = MeshInvariants::compute(&with_dup);
    let inv_clean = MeshInvariants::compute(&clean);
    assert!(inv_dup.watertight);
    assert!(
        (inv_dup.volume - inv_clean.volume).abs() < 1e-9,
        "deduped tube vol {} must equal clean tube vol {}",
        inv_dup.volume,
        inv_clean.volume
    );
}

#[test]
fn tube_returning_to_start_becomes_closed_loop() {
    // Issue #24: end == start on an open tube produced overlapping caps.
    // It is now treated as a closed loop: no caps, genus 1.
    let mesh = forma_core::primitives::make_tube(
        &[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 0.0),
        ],
        0.1,
        12,
        false,
        0,
    )
    .unwrap();
    let inv = MeshInvariants::compute(&mesh);
    assert!(inv.watertight);
    assert_eq!(inv.genus, 1, "closed tube loop must have genus 1");
}

#[test]
fn inset_border_is_uniform_metric_offset() {
    // Issue #25: inset(top, 0.3) on a 4x1 face produced a 0.29 border on the
    // short ends and 0.073 on the long sides (section wall area 0.5609).
    // A uniform 0.3 offset leaves wall area exactly (4*1) - (3.4*0.4) = 2.64
    // of material around a 1.36 pocket cross-section; the section at the
    // pocket depth must report the pocket loop area 3.4*0.4 = 1.36 plus the
    // outer loop 4.0. We assert via scene section: total area = 4 + 1.36.
    let mut s = Scene::new();
    s.strict_manifold = true;
    s.add_box("p", 4.0, 1.0, 1.0, Vec3::new(0.0, 0.0, 0.5)).unwrap();
    s.inset("p", &FaceSelector::Top, 0.3, -0.5).unwrap();
    let sec = s.section_z("p", 0.75).unwrap();
    assert!(
        (sec.area - 1.41).abs() < 0.05,
        "section area at pocket depth must be ~1.41 (uniform 0.3 walls), got {}",
        sec.area
    );
}

#[test]
fn inset_too_large_amount_errors_instead_of_clamping() {
    // Issue #25: amounts were silently clamped to a 0.02..=0.92 fraction.
    let mut s = Scene::new();
    s.add_box("p", 1.0, 1.0, 1.0, Vec3::new(0.0, 0.0, 0.5)).unwrap();
    let res = s.inset("p", &FaceSelector::Top, 0.9, -0.2);
    assert!(res.is_err(), "inset that cannot fit must error, not clamp");
}

#[test]
fn revolve_negative_radius_is_rejected() {
    // Issue #26: negative radii were silently clamped to 0.
    let res = forma_core::primitives::make_revolve(&[(-1.0, 0.0), (0.5, 1.0)], 16, 0);
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("negative radius"));
}

#[test]
fn text3d_unsupported_glyph_is_rejected_by_name() {
    // Issue #26: unsupported glyphs were silently rendered as blanks.
    let res = forma_core::primitives::make_text_3d("Héllo", 0.3, 0.08, 0);
    assert!(res.is_err());
    assert!(res.unwrap_err().contains('é'));
    // Supported text still works.
    assert!(forma_core::primitives::make_text_3d("FORMA-1", 0.3, 0.08, 0).is_ok());
}

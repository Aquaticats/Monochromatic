//! What:
//!     The unit tests for the shape library's picture grid,
//!     in the sidecar file `lib_tests.rs`.
//! Why:
//!     They check that `frame_basis` and `place` undo each other on every view
//!     and that the mine shape looks the same when turned inside out,
//!     matching the shader's `mirror_of`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `Views`,
///     `frame_basis`,
///     `place` and `models` from `lib.rs`.
/// Why:
///     The tests call those functions on every model's views
///     and use the same `vec2` and `vec3` helpers as the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lib from './lib.ts';
/// ```
use super::*;

/// What:
///     `every_picture_is_found_from_its_own_side` checks that mapping a picture's
///     own direction through `place` lands back on that picture's grid cell,
///     except for corners outside a disc view.
/// Why:
///     The game uses `place` to pick a picture from a direction,
///     so a mismatch would show the wrong side of a unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every picture is found from its own side', () => { });
/// ```
#[test]
fn every_picture_is_found_from_its_own_side() {
    for m in models::all() {
        let (c, r) = match m.views {
            Views::Chase { cols, rows } | Views::Half { cols, rows } => (cols, rows),
            Views::Above { n } => (n, n),
        };
        for (i, j) in (0..r).flat_map(|j| return (0..c).map(move |i| return (i, j))) {
            let f = frame_basis(m.views, i, j).0;
            let at = place(m.views, f) * vec2(c as f32 - 1.0, r as f32 - 1.0);
            // The corners of a disc lie outside of it.
            let g = vec2(i as f32 / (c - 1) as f32, j as f32 / (r - 1) as f32 * 2.0 - 1.0);
            let out = match m.views {
                Views::Chase { .. } => false,
                Views::Half { .. } => g.length() > 1.0,
                Views::Above { .. } => vec2(g.x * 2.0 - 1.0, g.y).length() > 1.0,
            };
            assert!(out || at.distance(vec2(i as f32, j as f32)) < 0.01, "{} {i} {j}: {at}", m.name);
        }
    }
}

/// What:
///     `a_mine_is_the_same_inside_out` checks that the mine's distance field and paint agree at opposite points,
///     apart from the paint's patterned variation.
/// Why:
///     The game shows the mine from below by turning it inside out in `pictures.wgsl`,
///     so the baked shape must be symmetric in the way the shader assumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mine is the same inside out', () => { });
/// ```
#[test]
fn a_mine_is_the_same_inside_out() {
    let m = models::all().into_iter().find(|m| return m.name == "mine").unwrap();
    for k in 0..4000 {
        let p = vec3((k % 17) as f32 / 8.5 - 1.0, (k % 23) as f32 / 11.5 - 1.0, (k % 29) as f32 / 14.5 - 1.0) * 0.97 + 0.0031;
        let ((a, i), (b, j)) = ((m.shape)(p), (m.shape)(-p));
        assert!((a - b).abs() < 1e-4 && (i == j || a > 0.05), "{p}: {a} {i} and {b} {j}");
        let (here, opposite) = ((m.paint)(3, p, Vec3::Z).alb, (m.paint)(3, -p, Vec3::Z).alb);
        assert!(here.distance(opposite) < 1e-4 || ((p.y.atan2(p.x) * 6.0).sin() - 0.55).abs() < 1e-3, "{p}");
    }
}

//! What:
//!     The unit tests for the wall and crystal damage pictures,
//!     in the sidecar file `marks_tests.rs`.
//! Why:
//!     They check that the damage marks grow with each hit and repeat at the tile edges
//!     so no seam shows on a building.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `wall`,
///     `crystal` and the screen-space helpers from `marks.rs`.
/// Why:
///     The tests sample those functions across the texture and compare their returned channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as marks from './marks.ts';
/// ```
use super::*;

/// What:
///     `marked` reports whether a point on a wall is a hole or a crack
///     when the hull has lost `harm`.
/// Why:
///     Every sampling loop below needs the same rule for counting damaged spots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function marked(p: Vec2, harm: number): boolean { const [crack, open, hole, comes] = wall(p); return harm > comes && hole < 0.5 || harm > open + 0.05 && crack < 0.12; }
/// ```
fn marked(p: Vec2, harm: f32) -> bool {
    let [crack, open, hole, comes] = wall(p);
    return harm > comes && hole < 0.5 || harm > open + 0.05 && crack < 0.12
}

/// What:
///     `the_first_hit_shows_on_every_wall_and_more_with_every_quarter` samples nine parts of the wall
///     at four damage levels and checks each level has more marked points than the one before.
/// Why:
///     The first hit must be visible anywhere on a building,
///     and each further quarter must make the damage visibly worse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the first hit shows and more with every quarter', () => { });
/// ```
#[test]
fn the_first_hit_shows_on_every_wall_and_more_with_every_quarter() {
    // Parts of the picture as big as the side of a small tower: 9 units.
    for part in 0..9 {
        let corner = vec2((part % 3) as f32, (part / 3) as f32) / 3.0;
        let share = |harm: f32| return (0..3600).filter(|i| return marked(corner + vec2((i % 60) as f32, (i / 60) as f32) / 180.0, harm)).count() as f32 / 3600.0;
        let steps = [0.032, 0.25, 0.50, 0.75].map(share);
        assert!(steps[0] > 0.004, "part {part}: {steps:?}");
        assert!(steps.windows(2).all(|w| return w[1] > w[0] * 1.15), "part {part}: {steps:?}");
    }
}

/// What:
///     `the_pictures_repeat_without_a_seam` compares the wall and crystal textures
///     just inside one edge with just inside the opposite edge.
/// Why:
///     A mismatch there would draw a visible seam wherever a wall tile meets its neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the pictures repeat without a seam', () => { });
/// ```
#[test]
fn the_pictures_repeat_without_a_seam() {
    for f in [wall, crystal] {
        for i in 0..200 {
            let t = i as f32 / 200.0;
            for (near_a, near_b) in [(vec2(t, 1e-4), vec2(t, 1.0 + 1e-4)), (vec2(1e-4, t), vec2(1.0 + 1e-4, t))] {
                let (a, b) = (f(near_a), f(near_b));
                assert!((a[0] - b[0]).abs() < 0.02 && (a[2] - b[2]).abs() < 0.02, "{a:?} {b:?}");
            }
        }
    }
}

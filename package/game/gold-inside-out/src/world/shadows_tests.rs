//! What:
//!     The unit tests for the terrain shadow caster,
//!     in the sidecar file `shadows_tests.rs`.
//! Why:
//!     They check that the shadow of a pole points away from the sun,
//!     grows longer when the sun is low and moves smoothly with the sun.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `cast` and `H_SCALE` from `shadows.rs`.
/// Why:
///     The tests build a small height grid and call the shadow caster on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shadows from './shadows.ts';
/// ```
use super::*;

/// What:
///     `pole` raises a five-by-five pole twenty units tall in the middle of a height grid,
///     casts its shadow in direction `sun` and returns the shadow's length and bearing in degrees.
/// Why:
///     The shadow tests then check direction and length at many sun angles from one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pole(sun: Vec3): [number, number] { /* cast the grid and scan the shadow */ }
/// ```
fn pole(sun: Vec3) -> (f32, f32) {
    let (w, rows) = (1024usize, 400usize);
    let mut h = vec![0u16; w * rows];
    for y in 198..203 {
        for x in 510..515 {
            h[y * w + x] = (20.0 * H_SCALE) as u16;
        }
    }
    let s = cast(&h, w, 0, sun.normalize());
    let mut best = (0.0f32, 0.0, 0.0);
    for y in 0..rows {
        for x in 0..w {
            let (dx, dy) = ((x as f32 - 512.0) * 0.5, (y as f32 - 200.0) * 0.5);
            if s[y * w + x] > 0.5 && Vec3::new(dx, dy, 0.0).length() > best.0 {
                best = (Vec3::new(dx, dy, 0.0).length(), dx, dy);
            }
        }
    }
    return (best.0, best.2.atan2(best.1).to_degrees())
}

/// What:
///     `shadows_point_away_from_the_light_and_stretch_when_it_is_low` checks the pole shadow
///     at twelve sun bearings and two heights.
/// Why:
///     A high sun must give a twenty-unit shadow away from the light,
///     and a low sun a forty-unit one at the same bearing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('shadows point away from the light and stretch when it is low', () => { });
/// ```
#[test]
fn shadows_point_away_from_the_light_and_stretch_when_it_is_low() {
    for deg in (0..360).step_by(30) {
        let a = (deg as f32 + 4.0).to_radians();
        let high = pole(Vec3::new(a.cos(), a.sin(), 1.0));
        let low = pole(Vec3::new(a.cos(), a.sin(), 0.5));
        for (long, want) in [(high, 20.0), (low, 40.0)] {
            assert!((long.0 - want).abs() < want * 0.16 + 1.5, "{deg}: {} long, not {want}", long.0);
            let off = (long.1 - a.to_degrees() - 180.0).rem_euclid(360.0);
            assert!(off.min(360.0 - off) < 9.0, "{deg}: it points to {}", long.1);
        }
    }
}

/// What:
///     `a_small_move_of_the_light_changes_the_shadow_a_little` compares the pole shadow length
///     before and after moving the sun 0.4 degrees near the four map corners.
/// Why:
///     The shadow map is rebuilt while the sun moves,
///     and a jump at a tile boundary would show as a flicker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a small move of the light changes the shadow a little', () => { });
/// ```
#[test]
fn a_small_move_of_the_light_changes_the_shadow_a_little() {
    // Also where the light changes from one side of the map to the other.
    let at = |deg: f32| {
        let a = deg.to_radians();
        return pole(Vec3::new(a.cos(), a.sin(), 0.8)).0
    };
    for deg in [44.8f32, 134.8, 224.8, 314.8] {
        assert!((at(deg) - at(deg + 0.4)).abs() < 1.6);
    }
}

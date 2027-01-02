//! What:
//!     The unit tests for the day-and-night light curve,
//!     in the sidecar file `daylight_tests.rs`.
//! Why:
//!     They check that the light changes smoothly through the day,
//!     that a new game starts in the morning,
//!     and that dusk and dawn pass slowly enough not to flash.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `light`,
///     `hours`,
///     `Daylight` and the timing constant `t` from `daylight.rs`.
/// Why:
///     The tests compare consecutive `light` samples and use `t::DAY_LONG` to step a day at sixty pictures a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as daylight from './daylight.ts';
/// ```
use super::*;

/// What:
///     `the_light_never_jumps` steps `light` through two whole days at sixty pictures a second.
/// Why:
///     Every colour channel and the light's direction must stay continuous,
///     because a jump would appear as a flicker on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the light never jumps', () => { });
/// ```
#[test]
fn the_light_never_jumps() {
    // Two rounds of the clock, 60 pictures a second.
    let all = |l: &Daylight| return [l.sky, l.ground, l.air, l.low, l.high];
    let dt = 24.0 / t::DAY_LONG / 60.0;
    let mut old = light(0.0);
    for i in 1..(48.0 / dt) as u32 {
        let new = light(i as f32 * dt);
        for (a, b) in all(&old).into_iter().zip(all(&new)) {
            assert!((a - b).abs().max_element() < 0.0011, "at {}", i as f32 * dt);
            assert!(b.min_element() > 0.0);
        }
        assert!((old.key - new.key).abs().max_element() < 0.02);
        // What the light does to a face that looks its way: this is what would show.
        assert!((old.to * old.key.max_element() - new.to * new.key.max_element()).length() < 0.045, "at {}", i as f32 * dt);
        assert!((old.lamps - new.lamps).abs() < 0.002 && (old.night - new.night).abs() < 0.004);
        assert!(new.to.z >= -1e-6 && (new.to.length() - 1.0).abs() < 1e-3);
        old = new;
    }
}

/// What:
///     `a_new_game_starts_in_the_morning_and_the_day_comes_round` checks the starting hour,
///     the day length and how bright noon is compared with midnight.
/// Why:
///     The game opens on a sunrise in the morning and its clock must repeat exactly after one day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a new game starts in the morning and the day comes round', () => { });
/// ```
#[test]
fn a_new_game_starts_in_the_morning_and_the_day_comes_round() {
    assert!((6.0..10.0).contains(&hours(0.0)));
    assert!((hours(t::DAY_LONG) - hours(0.0) - 24.0).abs() < 1e-3);
    let (a, b) = (light(hours(10.0)), light(hours(10.0 + t::DAY_LONG)));
    assert!((a.key - b.key).length() < 1e-3 && (a.to - b.to).length() < 1e-3);
    assert!(light(12.0).night < 0.01 && light(0.0).night > 0.99);
    assert!(light(12.0).key.element_sum() > light(0.0).key.element_sum() * 1.8);
}

/// What:
///     `ground` models how bright flat ground looks on screen at an hour,
///     including the tone mapping and gamma step.
/// Why:
///     The dusk test measures how bright the screen is at each moment,
///     so it needs the same display curve the game uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ground(hours: number): number { /* colour and tone-map the light, then return luma */ }
/// ```
fn ground(hours: f32) -> f32 {
    let l = light(hours);
    let c = (l.key * l.to.z.max(0.0) * 0.8 + l.ground.lerp(l.sky, 1.0)) * Vec3::new(0.16, 0.36, 0.24) * 1.06;
    let m = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
    return m.dot(Vec3::new(0.30, 0.59, 0.11)).powf(1.0 / 2.2)
}

/// What:
///     `dusk_and_dawn_take_their_time` prints the brightness each half hour
///     and checks the fastest change over a second stays under 0.035.
/// Why:
///     A sudden brightness change at dusk or dawn would look like a flash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('dusk and dawn take their time', () => { });
/// ```
#[test]
fn dusk_and_dawn_take_their_time() {
    let sec = 24.0 / t::DAY_LONG;
    for i in 0..48 {
        println!("{:4.1} h  {:.3}", i as f32 * 0.5, ground(i as f32 * 0.5));
    }
    let worst = (0..t::DAY_LONG as i32 * 4).map(|i| return i as f32 * sec / 4.0).max_by(|a, b| return (ground(a + sec) - ground(*a)).abs().total_cmp(&(ground(b + sec) - ground(*b)).abs())).unwrap();
    let step = (ground(worst + sec) - ground(worst)).abs();
    println!("fastest at {worst:.2} h: {step:.4} in a second");
    assert!(step < 0.035);
}

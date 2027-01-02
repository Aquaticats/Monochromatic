//! Day and night.
//! The light of the valley for every hour,
//! and a clock that starts in the morning of every new game,
//! and runs with the game's own time.
/// Import the game's tuning numbers under the short name `t`.
/// What:
///     `crate::tuning` is the module that holds every number of the game in one place,
///     and `as t` gives it the short local name `t`.
/// Why:
///     `hours` and `light` read `DAY_START`,
///     `DAY_LONG`,
///     `SUNRISE`,
///     `SUNSET` and `NOON` from it,
///     so the day's timing and the sun's height have one home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// Import the names that Bevy's prelude offers to every program.
/// What:
///     Here the prelude brings `Vec3`,
///     Bevy's three-number vector,
///     and `Resource`,
///     the trait for a value stored once in Bevy's world.
/// Why:
///     `Daylight`,
///     `arc`,
///     `light` and the `at` closure build `Vec3` values,
///     and the prelude keeps the name unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec3, Resource } from '@bevy';
/// ```
use bevy::prelude::*;

/// What:
///     `struct Daylight` is the whole light of one moment in the valley:
///     the direction of the sun or moon,
///     its own colour,
///     the light from above and below,
///     the air's colour,
///     the two sky colours that water mirrors,
///     the strength of lamps,
///     and how far into night the hour is.
/// Why:
///     `light` returns one of these for the current hour,
///     and the shaders read its fields to colour the land,
///     the water and the lamps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Daylight = { to: Vec3; key: Vec3; sky: Vec3; ground: Vec3; air: Vec3; low: Vec3; high: Vec3; lamps: number; night: number };
/// ```
/// The light at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Daylight {
    /// Points to the sun,
    /// or to the moon at night.
    pub to: Vec3,
    /// The colour and strength of the sun or moon's own light,
    /// which shines straight from the direction in `to`.
    pub key: Vec3,
    /// Light from above and from below.
    pub sky: Vec3,
    /// Light that comes up from the lit ground.
    pub ground: Vec3,
    /// Light scattered in the air,
    /// which fills the shadows with colour.
    pub air: Vec3,
    /// The sky that water mirrors:
    /// low,
    /// and right above.
    pub low: Vec3,
    /// The colour of the sky straight above,
    /// which the water mirrors at steep angles.
    pub high: Vec3,
    /// How strong windows,
    /// crystals and other lamps look.
    pub lamps: f32,
    /// 0 by day,
    /// 1 at night.
    pub night: f32,
}

/// What:
///     `pub fn hours` turns a number of seconds since the game started into the hour of the day,
///     with fractions of an hour.
/// Why:
///     A new game starts at `DAY_START`,
///     a whole day lasts `DAY_LONG` seconds,
///     and the shaders only need the hour to pick the light.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hours(seconds: number): number {
///   return t.DAY_START + seconds * 24.0 / t.DAY_LONG;
/// }
/// ```
/// The hour of the day after so many seconds of a game.
/// It goes on past 24.
pub fn hours(seconds: f32) -> f32 {
    return t::DAY_START + seconds * 24.0 / t::DAY_LONG
}

/// What:
///     `const fn v` packs three floats into a fixed three-element array.
///     `const fn` means the function can run while the program is compiled,
///     which is what `MOMENTS` needs.
/// Why:
///     The table `MOMENTS` below is written with it so each colour takes one short call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const v = (x: number, y: number, z: number): [number, number, number] => [x, y, z];
/// ```
const fn v(x: f32, y: f32, z: f32) -> [f32; 3] {
    return [x, y, z]
}
/// What:
///     `type Moment` is one row of the day's light table:
///     the hour,
///     then the colours from above,
///     from below,
///     in the air,
///     of the low sky,
///     of the high sky,
///     and the strength of lamps.
/// Why:
///     `MOMENTS` is an array of these rows and `parts` reads them as a flat list of numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Moment = [number, [number, number, number], [number, number, number], [number, number, number], [number, number, number], [number, number, number], number];
/// ```
/// Hour,
/// light from above,
/// from below,
/// air,
/// low sky,
/// high sky,
/// and lamps.
type Moment = (f32, [f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3], f32);
/// What:
///     `const MOMENTS` holds the light of the valley at nine hours of the day,
///     from midnight through dawn and noon to dusk and back to midnight.
///     Each row is a `Moment`:
///     hour,
///     sky light,
///     ground bounce,
///     air colour,
///     low sky,
///     high sky and lamp strength.
/// Why:
///     `between_moments` blends these rows smoothly for any hour between them,
///     so the whole day's colour is given by these few numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOMENTS: Moment[] = [ /* nine rows, hour by hour */ ];
/// ```
const MOMENTS: [Moment; 9] = [
    (0.0, v(0.007, 0.012, 0.036), v(0.004, 0.005, 0.014), v(0.006, 0.009, 0.026), v(0.012, 0.018, 0.050), v(0.002, 0.003, 0.012), 1.45),
    (3.6, v(0.007, 0.012, 0.036), v(0.004, 0.005, 0.014), v(0.006, 0.009, 0.026), v(0.012, 0.018, 0.050), v(0.002, 0.003, 0.012), 1.45),
    (5.4, v(0.380, 0.330, 0.800), v(0.170, 0.120, 0.250), v(0.300, 0.180, 0.360), v(0.72, 0.36, 0.46), v(0.040, 0.045, 0.200), 1.25),
    (7.0, v(0.290, 0.250, 0.600), v(0.150, 0.100, 0.180), v(0.480, 0.275, 0.430), v(0.92, 0.48, 0.44), v(0.045, 0.060, 0.240), 1.00),
    (11.0, v(0.210, 0.240, 0.630), v(0.135, 0.095, 0.190), v(0.385, 0.255, 0.490), v(0.60, 0.38, 0.52), v(0.032, 0.056, 0.245), 0.85),
    (15.5, v(0.215, 0.215, 0.600), v(0.130, 0.085, 0.200), v(0.420, 0.215, 0.440), v(0.74, 0.30, 0.40), v(0.035, 0.045, 0.200), 0.95),
    (18.2, v(0.340, 0.215, 0.520), v(0.180, 0.095, 0.160), v(0.640, 0.275, 0.290), v(1.10, 0.40, 0.26), v(0.045, 0.040, 0.190), 1.10),
    (19.6, v(0.400, 0.300, 0.820), v(0.180, 0.115, 0.250), v(0.340, 0.155, 0.330), v(0.78, 0.26, 0.36), v(0.034, 0.030, 0.160), 1.28),
    (21.4, v(0.007, 0.012, 0.036), v(0.004, 0.005, 0.014), v(0.006, 0.009, 0.026), v(0.012, 0.018, 0.050), v(0.002, 0.003, 0.012), 1.45),
];
/// What:
///     `const PARTS: usize` is how many numbers one moment has when flattened:
///     fifteen colour numbers and one lamp strength,
///     which is 16.
/// Why:
///     `between_moments` blends the rows as flat arrays of `PARTS` numbers,
///     so it needs their length and the type of an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTS = 16;
/// ```
const PARTS: usize = 16;
/// What:
///     `fn parts(m: &Moment) -> [f32; PARTS]` flattens one row of `MOMENTS` into its sixteen numbers.
///     `&Moment` borrows the row read-only instead of moving it out of the table.
/// Why:
///     `between_moments` blends every number of a moment the same way,
///     whichever field it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parts(m: Moment): number[] {
///   const [, a, b, c, d, e, f] = m;
///   return [...a, ...b, ...c, ...d, ...e, f];
/// }
/// ```
fn parts(m: &Moment) -> [f32; PARTS] {
    let (_, a, b, c, d, e, f) = *m;
    return [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2], e[0], e[1], e[2], f]
}

/// What:
///     `fn between_moments(hour: f32) -> [f32; PARTS]` blends the nine rows of `MOMENTS`
///     to give the flattened light at any hour,
///     wrapping around midnight.
///     It finds the two rows on either side of the hour and fits a cubic curve through the four rows around them,
///     choosing each slope so the curve has no corner at a row and never overshoots.
/// Why:
///     `light` reads sky,
///     ground,
///     air,
///     low sky,
///     high sky and lamp strength from its result for the current hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function betweenMoments(hour: number): number[] {
///   // locate the row at or before hour, wrap around 24 hours, cubic Hermite blend
/// }
/// ```
/// All of them at any hour.
/// The curve goes through every moment without a corner and never past it.
fn between_moments(hour: f32) -> [f32; PARTS] {
    let n = MOMENTS.len();
    let i = (0..n).rev().find(|&i| return MOMENTS[i].0 <= hour).unwrap_or(0);
    let at = |k: i32| {
        let j = (i as i32 + k).rem_euclid(n as i32) as usize;
        let turn = (i as i32 + k).div_euclid(n as i32) as f32 * 24.0;
        return (MOMENTS[j].0 + turn, parts(&MOMENTS[j]))
    };
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    let (h0, h1, h2) = (b.0 - a.0, c.0 - b.0, d.0 - c.0);
    let x = (hour - b.0) / h1;
    return std::array::from_fn(|k| {
        let (d0, d1, d2) = ((b.1[k] - a.1[k]) / h0, (c.1[k] - b.1[k]) / h1, (d.1[k] - c.1[k]) / h2);
        let lean = |p: f32, q: f32| if p * q <= 0.0 { return 0.0 } else { return 2.0 * p * q / (p + q) };
        let (m0, m1) = (lean(d0, d1) * h1, lean(d1, d2) * h1);
        let (x2, x3) = (x * x, x * x * x);
        return (2.0 * x3 - 3.0 * x2 + 1.0) * b.1[k] + (x3 - 2.0 * x2 + x) * m0 + (3.0 * x2 - 2.0 * x3) * c.1[k] + (x3 - x2) * m1
    })
}

/// What:
///     `fn step(a: f32, b: f32, x: f32) -> f32` maps `x` from the range `a` to `b` into a smooth 0 to 1 curve,
///     flat at both ends.
/// Why:
///     `light` uses it to fade the sun's colour in as it rises,
///     to dim it near the horizon and to switch the night factor on and off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function step(a: number, b: number, x: number): number {
///   const k = Math.min(1, Math.max(0, (x - a) / (b - a)));
///   return k * k * (3 - 2 * k);
/// }
/// ```
fn step(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    return k * k * (3.0 - 2.0 * k)
}

/// What:
///     `fn arc(part: f32) -> Vec3` gives the direction to the sun or moon on its daily arc,
///     where `part` runs from 0 to 1 along the arc.
///     It rises on the right,
///     stands highest behind you at noon and goes down on the left.
/// Why:
///     `light` calls it with the fraction of the day or night passed,
///     and the direction is what the shaders light the land from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function arc(part: number): Vec3 {
///   const s = Math.sin(part * Math.PI), c = Math.cos(part * Math.PI);
///   const a = Math.sin(t.NOON * Math.PI / 180), b = Math.cos(t.NOON * Math.PI / 180);
///   return new Vec3(c, -s * b, s * a);
/// }
/// ```
/// Up on the right,
/// high behind you,
/// down on the left.
/// `part` runs from 0 to 1 on the way.
fn arc(part: f32) -> Vec3 {
    let (s, c) = (part * std::f32::consts::PI).sin_cos();
    let (a, b) = t::NOON.to_radians().sin_cos();
    return Vec3::new(c, -s * b, s * a)
}

/// What:
///     `pub fn light(hours: f32) -> Daylight` gives the whole light for an hour of the day.
///     It moves the sun and the moon along the same arc by day and by night,
///     colours the key light red,
///     then gold,
///     then nearly white as it rises,
///     and blends the rest from `MOMENTS`.
/// Why:
///     The render code calls it every frame with the current hour,
///     so the valley's colours follow the game clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function light(hours: number): Daylight {
///   // hour modulo 24, sun by day and moon by night, colour by height, blend MOMENTS
/// }
/// ```
/// The light at an hour.
/// Sun and moon change places while both stand at the edge of the land and give no light.
pub fn light(hours: f32) -> Daylight {
    let hour = hours.rem_euclid(24.0);
    let day = (t::SUNRISE..t::SUNSET).contains(&hour);
    let to = if day { arc((hour - t::SUNRISE) / (t::SUNSET - t::SUNRISE)) } else { arc((hour - t::SUNSET).rem_euclid(24.0) / (24.0 - t::SUNSET + t::SUNRISE)) };
    let up = to.z;
    let key = if day {
        // Red at the edge of the land, then gold, then nearly white. It is stronger while it is low,
        // because it only grazes the ground then.
        let reddish = Vec3::new(4.10, 1.10, 0.26).lerp(Vec3::new(3.70, 1.75, 0.66), step(0.03, 0.30, up));
        let golden = reddish.lerp(Vec3::new(2.62, 1.58, 0.92), step(0.24, 0.66, up));
        golden.lerp(Vec3::new(2.12, 1.45, 0.98), step(0.62, 0.86, up)) * step(0.0, 0.17, up)
    } else {
        // A thin moon: just enough to tell where the land goes on.
        Vec3::new(0.038, 0.062, 0.150) * step(0.0, 0.30, up)
    };
    let p = between_moments(hour);
    let at = |i: usize| return Vec3::new(p[i], p[i + 1], p[i + 2]);
    let night = 1.0 - step(4.6, 6.6, hour) * (1.0 - step(18.4, 20.6, hour));
    return Daylight { to, key, sky: at(0), ground: at(3), air: at(6), low: at(9), high: at(12), lamps: p[15], night }
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `daylight.rs`,
///     and the `#[path]` attribute takes them from the separate file `daylight_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // daylight.test.ts beside daylight.rs
/// ```
#[cfg(test)]
#[path = "daylight_tests.rs"]
mod tests;

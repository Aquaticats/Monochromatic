//! Day and night.
//! The light of the valley for every hour,
//! and a clock that starts in the morning
//! of every new game and runs with the game's own time.
use crate::tuning as t;
use bevy::prelude::*;

/// The light at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Daylight {
    /// Points to the sun,
    /// or to the moon at night.
    pub to: Vec3,
    pub key: Vec3,
    /// Light from above and from below.
    pub sky: Vec3,
    pub ground: Vec3,
    pub air: Vec3,
    /// The sky that water mirrors:
    /// low,
    /// and right above.
    pub low: Vec3,
    pub high: Vec3,
    /// How strong windows,
    /// crystals and other lamps look.
    pub lamps: f32,
    /// 0 by day,
    /// 1 at night.
    pub night: f32,
}

/// The hour of the day after so many seconds of a game.
/// It goes on past 24.
pub fn hours(seconds: f32) -> f32 {
    t::DAY_START + seconds * 24.0 / t::DAY_LONG
}

const fn v(x: f32, y: f32, z: f32) -> [f32; 3] {
    [x, y, z]
}
/// Hour,
/// light from above,
/// from below,
/// air,
/// low sky,
/// high sky,
/// and lamps.
type Moment = (f32, [f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3], f32);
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
const PARTS: usize = 16;
fn parts(m: &Moment) -> [f32; PARTS] {
    let (_, a, b, c, d, e, f) = *m;
    [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2], e[0], e[1], e[2], f]
}

/// All of them at any hour.
/// The curve goes through every moment without a corner and never past it.
fn between_moments(hour: f32) -> [f32; PARTS] {
    let n = MOMENTS.len();
    let i = (0..n).rev().find(|&i| MOMENTS[i].0 <= hour).unwrap_or(0);
    let at = |k: i32| {
        let j = (i as i32 + k).rem_euclid(n as i32) as usize;
        let turn = (i as i32 + k).div_euclid(n as i32) as f32 * 24.0;
        (MOMENTS[j].0 + turn, parts(&MOMENTS[j]))
    };
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    let (h0, h1, h2) = (b.0 - a.0, c.0 - b.0, d.0 - c.0);
    let x = (hour - b.0) / h1;
    std::array::from_fn(|k| {
        let (d0, d1, d2) = ((b.1[k] - a.1[k]) / h0, (c.1[k] - b.1[k]) / h1, (d.1[k] - c.1[k]) / h2);
        let lean = |p: f32, q: f32| if p * q <= 0.0 { 0.0 } else { 2.0 * p * q / (p + q) };
        let (m0, m1) = (lean(d0, d1) * h1, lean(d1, d2) * h1);
        let (x2, x3) = (x * x, x * x * x);
        (2.0 * x3 - 3.0 * x2 + 1.0) * b.1[k] + (x3 - 2.0 * x2 + x) * m0 + (3.0 * x2 - 2.0 * x3) * c.1[k] + (x3 - x2) * m1
    })
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Up on the right,
/// high behind you,
/// down on the left.
/// `part` runs from 0 to 1 on the way.
fn arc(part: f32) -> Vec3 {
    let (s, c) = (part * std::f32::consts::PI).sin_cos();
    let (a, b) = t::NOON.to_radians().sin_cos();
    Vec3::new(c, -s * b, s * a)
}

/// The light at an hour.
/// Sun and moon change places while both stand at the edge of the land and
/// give no light.
pub fn light(hours: f32) -> Daylight {
    let hour = hours.rem_euclid(24.0);
    let day = (t::SUNRISE..t::SUNSET).contains(&hour);
    let to = if day { arc((hour - t::SUNRISE) / (t::SUNSET - t::SUNRISE)) } else { arc((hour - t::SUNSET).rem_euclid(24.0) / (24.0 - t::SUNSET + t::SUNRISE)) };
    let up = to.z;
    let key = if day {
        // Red at the edge of the land, then gold, then nearly white. It is stronger while it is low,
        // because it only grazes the ground then.
        let c = Vec3::new(4.10, 1.10, 0.26).lerp(Vec3::new(3.70, 1.75, 0.66), step(0.03, 0.30, up));
        let c = c.lerp(Vec3::new(2.62, 1.58, 0.92), step(0.24, 0.66, up));
        c.lerp(Vec3::new(2.12, 1.45, 0.98), step(0.62, 0.86, up)) * step(0.0, 0.17, up)
    } else {
        // A thin moon: just enough to tell where the land goes on.
        Vec3::new(0.038, 0.062, 0.150) * step(0.0, 0.30, up)
    };
    let p = between_moments(hour);
    let at = |i: usize| Vec3::new(p[i], p[i + 1], p[i + 2]);
    let night = 1.0 - step(4.6, 6.6, hour) * (1.0 - step(18.4, 20.6, hour));
    Daylight { to, key, sky: at(0), ground: at(3), air: at(6), low: at(9), high: at(12), lamps: p[15], night }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_never_jumps() {
        // Two rounds of the clock, 60 pictures a second.
        let all = |l: &Daylight| [l.sky, l.ground, l.air, l.low, l.high];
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

    #[test]
    fn a_new_game_starts_in_the_morning_and_the_day_comes_round() {
        assert!((6.0..10.0).contains(&hours(0.0)));
        assert!((hours(t::DAY_LONG) - hours(0.0) - 24.0).abs() < 1e-3);
        let (a, b) = (light(hours(10.0)), light(hours(10.0 + t::DAY_LONG)));
        assert!((a.key - b.key).length() < 1e-3 && (a.to - b.to).length() < 1e-3);
        assert!(light(12.0).night < 0.01 && light(0.0).night > 0.99);
        assert!(light(12.0).key.element_sum() > light(0.0).key.element_sum() * 1.8);
    }

    /// About how bright flat ground looks on the screen,
    /// from 0 to 1.
    fn ground(hours: f32) -> f32 {
        let l = light(hours);
        let c = (l.key * l.to.z.max(0.0) * 0.8 + l.ground.lerp(l.sky, 1.0)) * Vec3::new(0.16, 0.36, 0.24) * 1.06;
        let m = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
        m.dot(Vec3::new(0.30, 0.59, 0.11)).powf(1.0 / 2.2)
    }

    #[test]
    fn dusk_and_dawn_take_their_time() {
        let sec = 24.0 / t::DAY_LONG;
        for i in 0..48 {
            println!("{:4.1} h  {:.3}", i as f32 * 0.5, ground(i as f32 * 0.5));
        }
        let worst = (0..t::DAY_LONG as i32 * 4).map(|i| i as f32 * sec / 4.0).max_by(|a, b| (ground(a + sec) - ground(*a)).abs().total_cmp(&(ground(b + sec) - ground(*b)).abs())).unwrap();
        let step = (ground(worst + sec) - ground(worst)).abs();
        println!("fastest at {worst:.2} h: {step:.4} in a second");
        assert!(step < 0.035);
    }
}

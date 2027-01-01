//! Small,
//! fast,
//! seedable noise used to grow the land.

#[inline]
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// A repeatable random number in 0..1 for a grid cell.
#[inline]
pub fn rand2(x: i32, y: i32, seed: u32) -> f32 {
    hash(x, y, seed) as f32 * (1.0 / 4_294_967_296.0)
}

#[inline]
fn grad(h: u32, x: f32, y: f32) -> f32 {
    // Eight directions, all of the same length.
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match h & 7 {
        0 => x,
        1 => -x,
        2 => y,
        3 => -y,
        4 => (x + y) * D,
        5 => (x - y) * D,
        6 => (y - x) * D,
        _ => (-x - y) * D,
    }
}

/// Gradient noise,
/// about -1..1.
#[inline]
pub fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let u = tx * tx * tx * (tx * (tx * 6.0 - 15.0) + 10.0);
    let v = ty * ty * ty * (ty * (ty * 6.0 - 15.0) + 10.0);
    let a = grad(hash(ix, iy, seed), tx, ty);
    let b = grad(hash(ix + 1, iy, seed), tx - 1.0, ty);
    let c = grad(hash(ix, iy + 1, seed), tx, ty - 1.0);
    let d = grad(hash(ix + 1, iy + 1, seed), tx - 1.0, ty - 1.0);
    let x0 = a + (b - a) * u;
    let x1 = c + (d - c) * u;
    (x0 + (x1 - x0) * v) * 1.5
}

/// Several layers of noise,
/// about -1..1.
pub fn fbm(mut x: f32, mut y: f32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut tot) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += noise(x, y, seed.wrapping_add(o * 101)) * amp;
        tot += amp;
        amp *= 0.5;
        // Turn each layer a little so the grid never shows.
        let (nx, ny) = (x * 1.6 - y * 1.2, x * 1.2 + y * 1.6);
        x = nx + 17.3;
        y = ny - 9.1;
    }
    sum / tot
}

/// Sharp mountain ridges,
/// 0..1.
pub fn ridged(mut x: f32, mut y: f32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut tot, mut prev) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        let r = 1.0 - noise(x, y, seed.wrapping_add(o * 57)).abs();
        let r = r * r;
        sum += r * amp * prev;
        tot += amp;
        prev = r;
        amp *= 0.5;
        let (nx, ny) = (x * 1.6 - y * 1.2, x * 1.2 + y * 1.6);
        x = nx + 5.2;
        y = ny + 1.3;
    }
    sum / tot
}

#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

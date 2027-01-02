//! Small,
//! fast,
//! seedable noise used to grow the land.

/// What:
///     `hash(x, y, seed)` mixes two signed grid coordinates and a seed into one unsigned 32-bit number.
///     `x` and `y` are `i32`,
///     the signed 32-bit integer sibling of `u32` and `i64` and `usize`.
///     `seed` and the result are `u32`,
///     the unsigned 32-bit integer sibling of `u64` and `i32`.
///     `.wrapping_mul` and `.wrapping_add` multiply and add modulo 2 to the 32nd power,
///     so overflow wraps around instead of panicking.
/// Why:
///     Random numbers here must be the same on every computer and every run without a stateful generator,
///     so each cell gets its value from its coordinates.
///     `u32` is the width whose shifts and bit masks cover the whole value in a few steps,
///     while `u64` would be more work on 32-bit phones and `i32` would overflow on signed shifts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hash(x: number, y: number, seed: number): number {
///   // Math.imul multiplies two 32-bit integers and keeps the low 32 bits.
///   let h = (Math.imul(x, 0x8da6b343) ^ Math.imul(y, 0xd8163841) ^ Math.imul(seed, 0xcb1ab31f)) >>> 0;
///   // ... the same shifts and multiplications ...
///   return (h ^ (h >>> 15)) >>> 0;
/// }
/// ```
#[inline]
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    return h ^ (h >> 15)
}

/// A repeatable random number in 0..1 for a grid cell.
#[inline]
pub fn rand2(x: i32, y: i32, seed: u32) -> f32 {
    return hash(x, y, seed) as f32 * (1.0 / 4_294_967_296.0)
}

/// What:
///     `grad(h, x, y)` picks one of eight directions from the low three bits of `h` and returns its dot product with `(x, y)`.
///     The eight directions point along the axes and the diagonals.
/// Why:
///     Gradient noise places a random slope at every grid corner,
///     and the interpolation between the four corners uses these dot products as the corner heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function grad(h: number, x: number, y: number): number {
///   const D = Math.SQRT1_2;
///   switch (h & 7) {
///     case 0: return x; case 1: return -x; case 2: return y; case 3: return -y;
///     case 4: return (x + y) * D; /* ... the other three diagonals ... */
///   }
/// }
/// ```
#[inline]
fn grad(h: u32, x: f32, y: f32) -> f32 {
    // Eight directions, all of the same length.
    /// What:
    ///     `D` is one over the square root of two,
    ///     the length factor that makes a diagonal direction as long as an axis direction.
    /// Why:
    ///     The diagonal offsets are sums of both axes,
    ///     which would be longer than an axis offset without this factor,
    ///     and uneven slope lengths would show as a grid in the noise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const D = Math.SQRT1_2;
    /// ```
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match h & 7 {
        0 => return x,
        1 => return -x,
        2 => return y,
        3 => return -y,
        4 => return (x + y) * D,
        5 => return (x - y) * D,
        6 => return (y - x) * D,
        _ => return (-x - y) * D,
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
    return (x0 + (x1 - x0) * v) * 1.5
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
    return sum / tot
}

/// Sharp mountain ridges,
/// 0..1.
pub fn ridged(mut x: f32, mut y: f32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut tot, mut prev) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        let ridge = 1.0 - noise(x, y, seed.wrapping_add(o * 57)).abs();
        let sharp = ridge * ridge;
        sum += sharp * amp * prev;
        tot += amp;
        prev = sharp;
        amp *= 0.5;
        let (nx, ny) = (x * 1.6 - y * 1.2, x * 1.2 + y * 1.6);
        x = nx + 5.2;
        y = ny + 1.3;
    }
    return sum / tot
}

/// What:
///     `smoothstep(a, b, x)` maps `x` from the range `a` to `b` onto 0 to 1 with an S-shaped curve,
///     staying at 0 below `a` and at 1 above `b`.
/// Why:
///     The land and the burning ground use it to fade a change in and out with no visible edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smoothstep(a: number, b: number, x: number): number {
///   const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
///   return t * t * (3 - 2 * t);
/// }
/// ```
#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    return t * t * (3.0 - 2.0 * t)
}

/// What:
///     `lerp(a, b, t)` returns the value a share `t` of the way from `a` to `b`:
///     `a` at 0,
///     `b` at 1 and a linear blend between them.
/// Why:
///     Heights and colours are mixed with it wherever two values stand in for each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lerp(a: number, b: number, t: number): number { return a + (b - a) * t; }
/// ```
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * t
}

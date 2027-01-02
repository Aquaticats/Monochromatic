//! What:
//!     Where a ray meets the shape one picture shows,
//!     in the way of the larger pictures the game draws while you fly.
//!     It is a module of the `leaves` example,
//!     beside its `main.rs`.
//! Why:
//!     The `leaves` example compares this way of reading a picture with the simpler `guess`,
//!     and `meet` in `sprites.wgsl` on the graphics card does the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function meet(pic: Pic, ro: Vec3, rd: Vec3): [t: number, state: number, uv: Vec2];
//! ```

/// What:
///     `Pic` is one picture of the shape with its depths,
///     and `Vec2`,
///     `Vec3` and `vec2` are the points and directions `main.rs` imports from `glam`.
/// Why:
///     `meet` reads a `Pic` along a ray,
///     which is a point and a direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Pic, Vec2, Vec3, vec2 } from './main';
/// ```
use super::*;

/// What:
///     `meet` walks along one picture `l` to find where a ray from `ro` in direction `rd` meets the shape,
///     which the picture shows.
///     It returns three values:
///     where on the ray the surface was found (`t`),
///     a state number that says what happened,
///     and the place in the picture (`uv`) the ray pointed at.
///     `state` is `1` when it hit,
///     `0` when there was nothing,
///     `-1` when the ray went behind something and the picture cannot tell,
///     but what lies right next to it probably goes on,
///     and `-2` when the ray went behind something and nothing may be filled in.
///     The larger pictures the game draws while you fly use the same way:
///     `meet` in `sprites.wgsl` does the same on the graphics card.
/// Why:
///     The `leaves` example compares this way of reading a picture with the simpler `guess`,
///     and writes pictures of how far apart they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function meet(l: Pic, ro: Vec3, rd: Vec3): [number, number, Vec2] {
///   // walk from the picture's front to its back, looking for where the stored depth crosses the ray
/// }
/// ```
pub(super) fn meet(l: &Pic, ro: Vec3, rd: Vec3) -> (f32, f32, Vec2) {
    let mut o = (0.0, 0.0, Vec2::ZERO);
    let b = ro.dot(rd);
    let q = b * b - ro.dot(ro) + var("B", 1.1);
    if q <= 0.0 {
        return o;
    }
    let (rf, off) = (rd.dot(l.f), ro.dot(l.f));
    // Nor is there anything in front of its front or behind its back.
    let near = (-b - q.sqrt()).max((l.slab.1 + 0.02 - off) / rf);
    let far = (-b + q.sqrt()).min((l.slab.0 - 0.02 - off) / rf);
    if near >= far {
        return o;
    }
    let start = l.uv(ro + rd * near);
    let run = l.uv(ro + rd * far) - start;
    let n = (run.length() / var("D", 0.017)).ceil().clamp(2.0, var("N", 24.0));
    let e = (run + vec2(1e-6, 0.0)).normalize() * 1.2 / (l.side as f32 / 2.0);
    let z = |s: f32| return off + rf * (near + (far - near) * s) - l.depth(start + run * s);
    let (mut lo, mut d_lo) = (0.0, z(0.0).max(0.001));
    for i in 1..=n as u32 {
        let hi = i as f32 / n;
        let d_hi = z(hi);
        if d_hi < 0.0 {
            let mut m = vec2(hi, d_hi);
            let mut before = lo;
            if d_lo >= 0.0 {
                let (mut p, mut r) = (vec2(lo, d_lo), m);
                for _ in 0..var("R", 3.0) as u32 {
                    m.x = p.x + (r.x - p.x) * (p.y / (p.y - r.y).max(1e-5)).clamp(0.1, 0.9);
                    m.y = z(m.x);
                    if m.y < 0.0 { r = m } else { p = m }
                    if m.y.abs() < 0.006 {
                        break;
                    }
                }
                before = p.x;
            }
            let at = start + run * m.x;
            if l.colour(at).w > 0.04 {
                let (ahead, behind) = (l.depth(at + e), l.depth(at - e));
                let jump = (ahead - behind).abs();
                // How much the depth changes over that distance if it is the surface itself that is so steep.
                let nn = l.face(at);
                let steep = nn.dot(vec2(e.x, -e.y)).abs() * 4.0 * PAD / (1.0 - nn.length_squared()).max(0.0).sqrt().max(0.03);
                let wall = jump > var("W", 0.1) + steep * var("S", 4.0);
                if m.y.abs() < var("H", 0.03) && !wall {
                    return (near + (far - near) * m.x, 1.0, at);
                }
                if !wall {
                    if o.1 == 0.0 {
                        o.1 = -2.0;
                    }
                } else if o.1 != -1.0 {
                    o.1 = -1.0;
                    o.2 = start + run * before - e * 2.0;
                    o.0 = (l.depth(o.2) - off) / rf;
                    // Only what is broad may go on behind it: not a spike.
                    let behind_at = o.2 - e.normalize() * var("L", 0.05);
                    if l.colour(behind_at).w < 0.5 || (l.depth(behind_at) - l.depth(o.2)).abs() > var("LD", 0.12) {
                        o.1 = -2.0;
                    }
                }
            }
        }
        (lo, d_lo) = (hi, d_hi);
    }
    return o
}

/// What:
///     `var` reads one number by name from the process environment,
///     such as `B`,
///     `D`,
///     `N`,
///     `R`,
///     `W`,
///     `S`,
///     `H`,
///     `LD` or `L`,
///     and returns `or` when that variable is missing or is not a number.
///     The numbers of `meet` and of the `leaves` scene can be changed from outside,
///     to try others.
/// Why:
///     Trying a value takes one environment variable and no rebuild,
///     which is how the example searches for settings that look right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNumber(name: string, fallback: number): number {
///   return numericEnvironmentVariable(name) ?? fallback;
/// }
/// ```
pub(super) fn var(name: &str, or: f32) -> f32 {
    /// What:
    ///     `std::sync::OnceLock` is Rust's standard cell that is set once and read many times.
    ///     The first call that asks for a value runs a function to make it,
    ///     and every later call gets that same value without running it again,
    ///     safe to share between threads.
    ///     Its siblings are `LazyLock` (a fixed closure at first read),
    ///     `Mutex` (a value changed later) and `RefCell` (one thread only).
    /// Why:
    ///     Reading the whole environment is slow and must give every pixel the same numbers,
    ///     so it is done once for the life of the program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a module-level `let all: Map<string, number> | undefined`, filled on first use.
    /// ```
    use std::sync::OnceLock;
    /// What:
    ///     `ALL` holds every environment variable whose value parses as a number,
    ///     by name,
    ///     in a `HashMap` (a key to value table like a JS `Map`).
    ///     The `OnceLock` lets this function keep the table between calls although it is declared here.
    /// Why:
    ///     `var("K", 0.003)` is asked for on every pixel of every square,
    ///     and without this table each call would read the whole environment again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ALL: Map<string, number> = new Map(process.env entries whose value is a number);
    /// ```
    static ALL: OnceLock<HashMap<String, f32>> = OnceLock::new();
    return *ALL.get_or_init(|| return std::env::vars().filter_map(|(k, v)| return Some((k, v.parse().ok()?))).collect()).get(name).unwrap_or(&or)
}

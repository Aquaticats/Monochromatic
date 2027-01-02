//! The shapes and paint of the ground machines and valley things.
//!
//! What:
//!     Crawler the tracked enemy carrier,
//!     Cannon the round gun turret,
//!     Gunboat the water enemy,
//!     Mine the spiked floating bomb,
//!     Crystal the tower shard,
//!     Rock and Coin the pickups,
//!     and Prism the eye on its obelisk.
//! Why:
//!     Each model's solid shape and its paint are kept beside each other,
//!     so one machine or pickup can be changed without touching the planes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export crawler, crawlerPaint, cannon, cannonPaint, gunboat, gunboatPaint, mine, minePaint,
//! // crystal, crystalPaint, rock, rockPaint, coin, coinPaint, prism, prismPaint
//! ```

/// What:
///     The shared model types and paint helpers of `super::model_types`:
///     `Paint` is a colour plus a glow strength,
///     `p` and `g` build a plain and a glowing paint,
///     `hex` turns a 24-bit colour into floats,
///     `best` picks the nearest shape,
///     and `line` tests whether a coordinate sits in a band.
/// Why:
///     Every shape below returns a material number and every paint looks it up
///     and returns a `Paint`,
///     so these helpers keep the expressions short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Paint, best, g, hex, line, p } from './model_types';
/// ```
use super::model_types::{Paint, best, g, hex, line, p};
/// What:
///     `crate::sdf` is the crate's shape toolkit:
///     `Wing` measures a flat wing,
///     and the functions build balls,
///     ellipsoids,
///     cones,
///     boxes,
///     capsules,
///     rings and octahedra and combine them with `su` and `min`.
/// Why:
///     Every model in this file is built from those primitives and asks their signed distance at a point `q`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sdf from '../sdf';
/// ```
use crate::sdf::*;
/// What:
///     `glam` is a small and fast linear algebra crate for 2D and 3D vectors,
///     used widely in Rust graphics programs.
///     `Vec3` is a triple of 32-bit floats,
///     `vec2` builds a pair and `vec3` builds a triple.
/// Why:
///     Model shapes take `Vec3` points and compare them with positions and sizes written as vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector3, vec2, vec3 } from 'three';
/// ```
use glam::{Vec3, vec2, vec3};

// --- 6 and 7. Crawler: hull and gun -------------------------------------------------------------
/// What:
///     `crawler` is the signed-distance shape of the tracked carrier:
///     hull,
///     deck,
///     ram,
///     tracks and teeth,
///     wheel hubs,
///     ring dome,
///     lamp and exhaust pipe with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Crawler from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crawler(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn crawler(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let hull = bx(q, vec3(0.0, 0.0, 0.02), vec3(0.40, 0.70, 0.13), 0.09);
    let deck = bx(q, vec3(0.0, -0.06, 0.16), vec3(0.32, 0.50, 0.08), 0.06);
    let ram = bx(vec3(q.x, q.y * 0.86 + q.z * 0.5, q.z * 0.86 - q.y * 0.5), vec3(0.0, 0.62, -0.28), vec3(0.36, 0.10, 0.10), 0.04);
    let track = {
        let d = vec2((m.y.abs() - 0.60).max(0.0), m.z + 0.04).length() - 0.19;
        (d.max((m.x - 0.55).abs() - 0.115)) - 0.0
    };
    let tooth = {
        let a = ((q.y * 7.5).rem_euclid(1.0) - 0.5).abs() / 7.5;
        let d = vec2((m.y.abs() - 0.60).max(0.0), m.z + 0.04).length() - 0.215;
        d.max((m.x - 0.55).abs() - 0.095).max(a - 0.030) * 0.8
    };
    let hub = [-0.5f32, -0.17, 0.17, 0.5].iter().fold(9.0f32, |a, &y| return a.min(ball(m, vec3(0.655, y, -0.05), 0.085)));
    let ringd = cyl_z(q, vec3(0.0, -0.02, 0.24), 0.27, 0.035, 0.02);
    let lamp = ball(m, vec3(0.28, 0.66, 0.10), 0.060);
    let pipe = cone(m, vec3(0.20, -0.62, 0.12), vec3(0.24, -0.78, 0.30), 0.052, 0.062);
    return best(&[(hull, 1), (deck, 1), (ram, 2), (track, 3), (tooth, 4), (hub, 5), (ringd, 2), (lamp, 6), (pipe, 2)])
}
/// What:
///     `crawler_paint` colours Crawler's purple hull with a glowing orange trim,
///     gold ram,
///     dark tracks and teeth,
///     bright hubs and a warm exhaust.
/// Why:
///     The paint function turns the material numbers from `crawler` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crawlerPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn crawler_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if n.z > 0.7 && (line(q.x.abs() - 0.24, 0.018) || line(q.y + 0.47, 0.018)) {
                return g(0xff7a4a, 0.55)
            } else if line((q.y * 3.0).rem_euclid(1.0) - 0.5, 0.03) {
                return p(0x3a2a55)
            } else {
                return p(0x5d4688)
            }
        }
        2 => return p(0xcf9038),
        3 => return p(0x2b2340),
        4 => return p(0x8a7aa8),
        5 => return g(0xff6a4a, 0.45),
        _ => return g(0xffc27a, 1.0),
    }
}
/// What:
///     `cannon` is the signed-distance shape of the turret enemy:
///     base,
///     orb,
///     cap,
///     barrel,
///     hoops,
///     lip,
///     shot and side ears with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Cannon from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannon(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn cannon(q: Vec3) -> (f32, u8) {
    let base = cyl_z(q, vec3(0.0, 0.0, -0.20), 0.34, 0.09, 0.04);
    let orb = ball(q, vec3(0.0, 0.0, 0.02), 0.33);
    let cap = ball(q, vec3(0.0, 0.0, 0.02), 0.37).max(0.10 - q.z);
    let barrel = cone(q, vec3(0.0, 0.18, 0.05), vec3(0.0, 0.84, 0.10), 0.125, 0.085);
    let hoops = [0.42f32, 0.60].iter().fold(9.0f32, |a, &y| return a.min(ring_y(q, vec3(0.0, y, 0.075), 0.115, 0.028)));
    let lip = ring_y(q, vec3(0.0, 0.86, 0.10), 0.090, 0.040);
    let shot = ball(q, vec3(0.0, 0.88, 0.10), 0.080);
    let m = vec3(q.x.abs(), q.y, q.z);
    let ear = cone(m, vec3(0.26, -0.10, 0.18), vec3(0.42, -0.42, 0.46), 0.075, 0.018);
    return best(&[(base, 2), (orb, 3), (cap, 1), (barrel, 1), (hoops, 2), (lip, 2), (shot, 4), (ear, 2)])
}
/// What:
///     `cannon_paint` colours Cannon's purple body with a glowing orange split,
///     gold rings,
///     a red eye and a warm muzzle glow.
/// Why:
///     The paint function turns the material numbers from `cannon` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cannonPaint(m: number, q: Vec3, _n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn cannon_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.03 && q.y < 0.2 { return g(0xff7a4a, 0.6) } else { return p(0x6b51a0) }
        }
        2 => return p(0xd79a3a),
        3 => return g(0xff5a6a, 0.35),
        _ => return g(0xffb070, 1.0),
    }
}

// --- 8. Gunboat -----------------------------------------------------------------------------------
/// What:
///     `gunboat` draws the gunboat's longer-than-unit shape at `q` by calling
///     `gunboat_full` and dividing both distance and scale by `BOAT`.
/// Why:
///     A boat is longer than it is wide,
///     so the model is built slightly larger than the unit ball and shrunk to fit
///     the same radius as every other model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gunboat(q: Vec3): [number, number] { const [d, m] = gunboatFull(q * BOAT); return [d / BOAT, m]; }
/// ```
pub(super) fn gunboat(q: Vec3) -> (f32, u8) {
    let (d, m) = gunboat_full(q * BOAT);
    return (d / BOAT, m)
}
/// The hull is drawn a little longer than the unit ball,
/// then shrunk to fit.
const BOAT: f32 = 1.12;
/// What:
///     `gunboat_full` is the signed-distance shape of the whole wooden gunboat
///     before scaling:
///     hull,
///     deck,
///     prow,
///     stern,
///     cabin,
///     roof,
///     mast,
///     lamp,
///     trim,
///     shields and seat with material numbers.
/// Why:
///     `gunboat` wraps this longer shape and scales it into the model's unit ball.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gunboatFull(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
fn gunboat_full(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    // Hull: narrow at both ends, open on top, with raised bow and stern.
    let k = (q.y / 0.92).clamp(-1.0, 1.0);
    let half = 0.27 * (1.0 - k * k).max(0.0).powf(0.55) + 0.012;
    let sheer = 0.05 + 0.17 * k * k * k * k;
    let keel = -0.17 + 0.12 * k * k * k * k;
    let hull = {
        let w = half * (0.72 + 0.28 * ((q.z - keel) / (sheer - keel)).clamp(0.0, 1.0));
        let d = vec3(m.x - w, m.y - 0.92, (q.z - (sheer + keel) * 0.5).abs() - (sheer - keel) * 0.5);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.012) * 0.70
    };
    let hollow = {
        let d = vec3(m.x - (half - 0.045), m.y - 0.78, (sheer - 0.055) - q.z);
        d.max_element() * 0.7
    };
    let deck = hull.max(-hollow);
    let prow = cone(q, vec3(0.0, 0.86, 0.16), vec3(0.0, 0.98, 0.44), 0.050, 0.030).min(ring_x(q, vec3(0.0, 0.915, 0.50), 0.070, 0.028));
    let stern = cone(q, vec3(0.0, -0.86, 0.16), vec3(0.0, -0.95, 0.36), 0.045, 0.020);
    let cabin = bx(q, vec3(0.0, -0.36, 0.10), vec3(0.13, 0.17, 0.12), 0.04);
    let roof = ell(q, vec3(0.0, -0.36, 0.22), vec3(0.18, 0.22, 0.075));
    let mast = capsule(q, vec3(0.0, -0.10, 0.0), vec3(0.0, -0.10, 0.66), 0.018);
    let lamp = octa(q, vec3(0.0, -0.10, 0.70), vec3(0.075, 0.075, 0.120));
    let trim = {
        let d = vec2((m.x - half).abs() - 0.016, (q.z - sheer).abs() - 0.018);
        (d.max(glam::Vec2::ZERO).length() + d.max_element().min(0.0) - 0.006).max(m.y - 0.90) * 0.65
    };
    let shields = [-0.56f32, -0.28, 0.0, 0.28, 0.56].iter().fold(9.0f32, |a, &y| {
        let kk = y / 0.92;
        let w = 0.27 * (1.0f32 - kk * kk).powf(0.55);
        return a.min(ell(m, vec3(w + 0.015, y, 0.045), vec3(0.030, 0.080, 0.080)))
    });
    let seat = cyl_z(q, vec3(0.0, 0.34, 0.06), 0.15, 0.05, 0.02);
    return best(&[(deck, 1), (prow, 2), (stern, 2), (cabin, 3), (roof, 4), (mast, 2), (lamp, 5), (trim, 2), (shields, 6), (seat, 2)])
}
/// What:
///     `gunboat_paint` colours Gunboat's purple hull with a glowing pink waterline,
///     wooden deck stripes,
///     gold trim,
///     dark cabin windows,
///     red roof and a pink lamp.
/// Why:
///     The paint function turns the material numbers from `gunboat` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gunboatPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn gunboat_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let scaled = q * BOAT;
    match m {
        1 => {
            if scaled.z < -0.035 {
                return p(0x33204a)
            } else if n.z > 0.6 {
                if (scaled.x * 16.0).rem_euclid(1.0) < 0.12 { return p(0x5a3a38) } else { return p(0x94664e) }
            } else if line(scaled.z, 0.014) {
                return g(0xff6aa0, 0.5)
            } else {
                return p(0x4e3068)
            }
        }
        2 => return p(0xd99c3c),
        3 => {
            if n.z < 0.5 && line((scaled.y * 7.0).rem_euclid(1.0) - 0.5, 0.18) && line(scaled.z - 0.12, 0.05) { return g(0xffc070, 0.9) } else { return p(0x6a4a7c) }
        }
        4 => return p(0xb8354a),
        5 => return g(0xff86c0, 1.0),
        _ => {
            if n.x.abs() > 0.93 { return p(0xe9b14a) } else { return p(0xb8354a) }
        }
    }
}

// --- 9. Mine ----------------------------------------------------------------------------------------
/// What:
///     `mine` is the signed-distance shape of the spiked mine:
///     core ball with crossed slots,
///     spikes,
///     knobs and a thin outer ring with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Mine from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mine(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn mine(q: Vec3) -> (f32, u8) {
    let core = ball(q, Vec3::ZERO, 0.44);
    let slot = ring_z(q, Vec3::ZERO, 0.44, 0.045).min(ring_x(q, Vec3::ZERO, 0.44, 0.045)).min(ring_y(q, Vec3::ZERO, 0.44, 0.045));
    let a = q.abs();
    // Eight spikes at the corners, six knobs on the axes.
    let dirn = Vec3::splat(0.577);
    let spike = cone(a, dirn * 0.40, dirn * 0.86, 0.095, 0.012);
    let tip = ball(a, dirn * 0.86, 0.036);
    let b = if a.x > a.y && a.x > a.z { a } else if a.y > a.z { vec3(a.y, a.x, a.z) } else { vec3(a.z, a.x, a.y) };
    let knob = ball(b, vec3(0.45, 0.0, 0.0), 0.105);
    let r = {
        let c = vec3(q.x, q.y * 0.90 + q.z * 0.436, q.z * 0.90 - q.y * 0.436);
        let d = vec2((vec2(c.x, c.y).length() - 0.80).abs() - 0.040, c.z.abs() - 0.016);
        d.max(glam::Vec2::ZERO).length() + d.max_element().min(0.0) - 0.008
    };
    return best(&[(core.max(-slot), 1), (ball(q, Vec3::ZERO, 0.41), 2), (spike, 3), (tip, 2), (knob, 2), (r, 3)])
}
/// What:
///     `mine_paint` colours Mine's dark purple core,
///     bright pink glow and gold spikes with glowing pink tips.
/// Why:
///     The paint function turns the material numbers from `mine` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function minePaint(m: number, q: Vec3, _n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn mine_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => return p(0x3b2c5c),
        2 => return g(0xff4f8e, 1.0),
        _ => {
            if vec2(q.x, q.y).length() > 0.62 && (q.y.atan2(q.x) * 6.0).sin() > 0.55 { return g(0xff8ab8, 0.6) } else { return p(0xcf9038) }
        }
    }
}

// --- 10. Tower crystal -------------------------------------------------------------------------------
/// What:
///     `crystal` is the signed-distance shape of the tower crystal:
///     a six-sided shard,
///     a core ellipsoid,
///     a halo ring and four small octahedra with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Crystal from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crystal(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn crystal(q: Vec3) -> (f32, u8) {
    let c = {
        // Six-sided shard, longer at the bottom.
        let a = q.y.atan2(q.x);
        let s = std::f32::consts::TAU / 6.0;
        let b = (a / s).round() * s;
        let r = vec2(q.x, q.y).length() * (a - b).cos();
        let up = if q.z > 0.12 { (0.82 - q.z) / 0.70 } else { (q.z + 0.92) / 1.04 };
        (r - 0.38 * up.clamp(-0.2, 1.0)) * 0.86
    };
    let core = ell(q, vec3(0.0, 0.0, 0.05), vec3(0.17, 0.17, 0.42));
    let halo = ring_z(q, vec3(0.0, 0.0, 0.10), 0.62, 0.034);
    let bits = (0..4).fold(9.0f32, |acc, i| {
        let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.78;
        return acc.min(octa(q, vec3(a.cos() * 0.62, a.sin() * 0.62, 0.10), vec3(0.085, 0.085, 0.19)))
    });
    return best(&[(c, 1), (core, 2), (halo, 3), (bits, 2)])
}
/// What:
///     `crystal_paint` colours Crystal's pink shard with a pale glowing face,
///     a bright pale core and a gold halo.
/// Why:
///     The paint function turns the material numbers from `crystal` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crystalPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn crystal_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let f = (n.x * 0.6 + n.y * 0.3 + n.z * 0.5).clamp(0.0, 1.0);
            let inner = (1.0 - vec2(q.x, q.y).length() * 2.2).clamp(0.0, 1.0);
            return Paint { alb: hex(0xc02a86).lerp(hex(0xffb8ea), f * 0.75), glow: 0.35 + 0.35 * inner }
        }
        2 => return g(0xffd0f2, 1.0),
        _ => return p(0xe0a340),
    }
}

// --- 11 and 12. Broken stone and coins -----------------------------------------------------------------
/// What:
///     `rock` is the signed-distance shape of a broken stone:
///     a rounded box cut by five planes with a little noise on its surface,
///     with material number 1.
/// Why:
///     `bake::lib` walks rays against this shape to draw Rock from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rock(q: Vec3): [number, number] { /* rounded box cut by planes with noise */ }
/// ```
pub(super) fn rock(q: Vec3) -> (f32, u8) {
    let mut d = bx(q, Vec3::ZERO, vec3(0.52, 0.42, 0.36), 0.04);
    for (nx, off) in [(vec3(0.6, 0.5, 0.62), 0.48), (vec3(-0.7, 0.3, 0.65), 0.50), (vec3(0.2, -0.8, 0.56), 0.42), (vec3(-0.4, -0.5, -0.77), 0.40), (vec3(0.75, -0.2, -0.63), 0.46)] {
        d = d.max(q.dot(nx.normalize()) - off);
    }
    return (d + (noise3(q * 5.0) - 0.5) * 0.06, 1)
}
/// What:
///     `rock_paint` colours a broken stone in mottled purple-grey and paints glowing orange bands on its side faces.
/// Why:
///     The paint function turns the material number from `rock` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rockPaint(_: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn rock_paint(_: u8, q: Vec3, n: Vec3) -> Paint {
    if (q.z * 2.1 + 0.4).rem_euclid(1.0) < 0.10 && n.z.abs() < 0.7 {
        return g(0xffa050, 0.6)
    } else {
        return Paint { alb: hex(0x6f5a96).lerp(hex(0x9a86bc), noise3(q * 7.0)), glow: 0.0 }
    }
}
/// What:
///     `coin` is the signed-distance shape of an upright gold coin:
///     a disc with a rim and a square hole turned to face forward,
///     with material number 1.
/// Why:
///     `bake::lib` walks rays against this shape to draw Coin from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coin(q: Vec3): [number, number] { /* disc with rim and square hole */ }
/// ```
pub(super) fn coin(q: Vec3) -> (f32, u8) {
    // Stands upright, facing forward.
    let disc = cyl_y(q, Vec3::ZERO, 0.78, 0.115, 0.04);
    let rim = ring_y(q, Vec3::ZERO, 0.74, 0.115);
    let hole = bx(vec3(q.x * 0.707 + q.z * 0.707, q.y, q.z * 0.707 - q.x * 0.707), Vec3::ZERO, vec3(0.19, 0.5, 0.19), 0.02);
    return best(&[(disc.min(rim).max(-hole), 1)])
}
/// What:
///     `coin_paint` colours the gold coin with a warm glow and brighter marks around its face.
/// Why:
///     The paint function turns the material number from `coin` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coinPaint(_: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn coin_paint(_: u8, q: Vec3, n: Vec3) -> Paint {
    let r = vec2(q.x, q.z).length();
    let a = q.z.atan2(q.x);
    if n.y.abs() > 0.8 && (0.36..0.56).contains(&r) && (a * 8.0).sin() > 0.35 { return g(0xfff0a0, 0.5) } else { return g(0xf5b93a, 0.28) }
}

// --- 13. Prism: an eye in a ring, on top of an obelisk -------------------------------------------------
/// What:
///     `prism` is the signed-distance shape of the eye in a ring:
///     eye ball,
///     lens,
///     lid,
///     hoop rings,
///     spokes,
///     horns and gems with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Prism from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prism(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn prism(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    // It looks forward.
    let ball_ = ball(q, vec3(0.0, 0.0, 0.0), 0.40);
    let lens = ell(q, vec3(0.0, 0.30, 0.0), vec3(0.25, 0.17, 0.25));
    let lid = ball(q, Vec3::ZERO, 0.455).max(-(q.z.abs() * 1.05 + q.y * 0.55 - 0.30)).max(-(0.24 - q.z.abs()));
    let hoop = ring_y(q, vec3(0.0, -0.02, 0.0), 0.70, 0.070);
    let hoop2 = ring_y(q, vec3(0.0, -0.02, 0.0), 0.70, 0.030).min(ring_y(q, vec3(0.0, 0.07, 0.0), 0.62, 0.020));
    let spoke = cone(m, vec3(0.38, 0.0, 0.0), vec3(0.68, 0.0, 0.0), 0.060, 0.035).min(cone(vec3(q.x, q.y, q.z.abs()), vec3(0.0, 0.0, 0.38), vec3(0.0, 0.0, 0.68), 0.060, 0.035));
    let horn = cone(vec3(m.x, q.y, q.z.abs()), vec3(0.50, -0.02, 0.50), vec3(0.66, 0.16, 0.66), 0.075, 0.012);
    let gem = octa(vec3(m.x, q.y, q.z.abs()), vec3(0.0, 0.0, 0.80), vec3(0.075, 0.075, 0.16)).min(octa(m, vec3(0.80, 0.0, 0.0), vec3(0.16, 0.075, 0.075)));
    return best(&[(ball_, 1), (lens, 2), (lid, 3), (hoop, 4), (hoop2, 5), (spoke, 4), (horn, 4), (gem, 5)])
}
/// What:
///     `prism_paint` colours Prism's dark body with gold stripes,
///     a pale glowing eye with an amber iris,
///     a purple lid and gold rings with bright gems.
/// Why:
///     The paint function turns the material numbers from `prism` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prismPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn prism_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let a = q.z.atan2(q.x);
            if (a * 9.0).sin().abs() < 0.18 && q.y > 0.0 { return g(0xffd98a, 0.35) } else { return p(0x2c1f4a) }
        }
        2 => {
            let r = vec2(q.x, q.z).length();
            if r < 0.075 { return p(0x241433) } else if r < 0.17 { return g(0xfff3c4, 1.0) } else { return g(0xffb63e, 0.85) }
        }
        3 => return p(0x7a5bb0),
        4 => {
            let a = q.z.atan2(q.x);
            if vec2(q.x, q.z).length() > 0.6 && ((a / std::f32::consts::TAU * 24.0).rem_euclid(1.0) - 0.5).abs() < 0.10 { return p(0x6a4720) } else if n.y < -0.5 { return p(0xa87830) } else { return p(0xe0a340) }
        }
        _ => return g(0xffd27a, 0.95),
    }
}

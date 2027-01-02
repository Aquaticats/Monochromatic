//! The shapes and paint of Kestrel,
//! Tempest,
//! Cinder,
//! Wraith and Scarab.
//!
//! What:
//!     The first three of your planes and two of the enemies:
//!     Kestrel the cream and red gun fighter,
//!     Tempest the indigo lightning plane,
//!     Cinder the copper moth with a flamethrower,
//!     Wraith the fast enemy ray,
//!     and Scarab the slow armoured enemy.
//! Why:
//!     Each model's solid shape and its paint are kept beside each other,
//!     so a change to one machine stays in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export kestrel, kestrelPaint, tempest, tempestPaint, cinder, cinderPaint, wraith, wraithPaint, scarab, scarabPaint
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

// --- 1. Kestrel: cream and red, two bolt guns -------------------------------------------------
/// What:
///     `K_WING` is the outline and thickness of Kestrel's main wing:
///     root and tip span across x,
///     front and back follow y,
///     z sets its height range,
///     and thick,
///     bow and round shape its section.
/// Why:
///     The wing shape and the sun mark painted on it both read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const K_WING = { root: 0.08, tip: 0.94, front: [0.36, -0.06], back: [-0.10, -0.34], z: [0.0, 0.11], thick: [0.040, 0.016], bow: 0.03, round: 0.10 };
/// ```
const K_WING: Wing = Wing { root: 0.08, tip: 0.94, front: (0.36, -0.06), back: (-0.10, -0.34), z: (0.0, 0.11), thick: (0.040, 0.016), bow: 0.03, round: 0.10 };
/// What:
///     `K_TAIL` is Kestrel's small tail plane outline with the same fields as its main wing.
/// Why:
///     The tail is drawn from its own outline and painted as a wing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const K_TAIL = { root: 0.05, tip: 0.36, front: [-0.58, -0.74], back: [-0.80, -0.88], z: [0.03, 0.07], thick: [0.022, 0.010], bow: 0.0, round: 0.25 };
/// ```
const K_TAIL: Wing = Wing { root: 0.05, tip: 0.36, front: (-0.58, -0.74), back: (-0.80, -0.88), z: (0.03, 0.07), thick: (0.022, 0.010), bow: 0.0, round: 0.25 };
/// What:
///     `kestrel` is the signed-distance shape of the cream and red plane:
///     fuselage,
///     nose cone,
///     canopy,
///     frame,
///     swept fin,
///     twin guns and muzzles,
///     wing pods,
///     engine and exhaust with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Kestrel from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kestrel(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn kestrel(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.10, 0.0), vec3(0.135, 0.80, 0.130)), ell(q, vec3(0.0, -0.45, 0.015), vec3(0.105, 0.52, 0.100)), 0.10);
    let nose = cone(q, vec3(0.0, 0.80, -0.005), vec3(0.0, 0.97, -0.01), 0.045, 0.008);
    let can = ell(q, vec3(0.0, 0.26, 0.095), vec3(0.078, 0.235, 0.088));
    let frame = ring_y(q, vec3(0.0, 0.25, 0.085), 0.083, 0.010);
    let fin = {
        // Swept upright fin.
        let s = ((q.z - 0.06) / 0.34).clamp(0.0, 1.0);
        let (f, b) = (-0.48 - 0.26 * s, -0.82 - 0.10 * s);
        let d = vec3(q.x.abs() - 0.014 * (1.0 - 0.5 * s), (q.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (q.z - 0.22).abs() - 0.17);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.8
    };
    let gun = capsule(m, vec3(0.44, 0.02, 0.0), vec3(0.44, 0.34, 0.0), 0.026);
    let muzzle = cyl_y(m, vec3(0.44, 0.35, 0.0), 0.034, 0.035, 0.01);
    let pod = ell(m, vec3(0.94, -0.20, 0.115), vec3(0.030, 0.19, 0.030));
    let eng = cyl_y(q, vec3(0.0, -0.93, 0.02), 0.092, 0.050, 0.02);
    let fire = ball(q, vec3(0.0, -0.955, 0.02), 0.070);
    return best(&[(body, 1), (K_WING.d(m), 2), (K_TAIL.d(m), 2), (fin, 3), (can, 4), (frame, 5), (nose, 5), (gun, 6), (muzzle, 5), (pod, 3), (eng, 5), (fire, 7)])
}
/// What:
///     `kestrel_paint` colours Kestrel's cream hull with red bands,
///     red-and-cream wings with a gold leading edge and sun mark,
///     gold tail,
///     blue canopy glass,
///     dark guns and a pale cyan exhaust.
/// Why:
///     The paint function turns the material numbers from `kestrel` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kestrelPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn kestrel_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y + 0.24, 0.035) || line(q.y + 0.33, 0.012) {
                return p(0xc9402f)
            } else if q.z < -0.03 && n.z < 0.0 {
                return p(0xcbb79a)
            } else if line(q.y - 0.56, 0.008) || line(q.y + 0.60, 0.008) {
                return p(0xb39d80)
            } else {
                return p(0xf6eedd)
            }
        }
        2 => {
            let x = q.x.abs();
            if q.y < -0.5 {
                return if x > 0.29 { p(0xf4e6cc) } else { p(0xd2432f) };
            }
            let (s, c) = K_WING.uv(vec3(x, q.y, q.z));
            // A pale chevron, a gold front edge and a dark aileron line.
            if c > 0.90 {
                return p(0xe9b14a)
            } else if (0.70..0.80).contains(&s) {
                return p(0xf6eedd)
            } else if line(c - 0.22, 0.012) && (0.30..0.68).contains(&s) || line(s - 0.30, 0.006) && c < 0.22 {
                return p(0x7c2119)
            } else if s > 0.80 {
                return p(0xb8301f)
            } else {
                // A sun mark on each wing.
                let r = vec2((s - 0.53) * 0.80, (c - 0.58) * 0.36).length();
                if r < 0.048 { return p(0xf2c14e) } else if r < 0.066 { return p(0xf6eedd) } else { return p(0xd9452f) }
            }
        }
        3 => {
            if q.z > 0.30 { return p(0xf6eedd) } else if q.x.abs() > 0.5 { return p(0xeeb748) } else { return p(0xe5a93c) }
        }
        4 => {
            let hi = (q.z - 0.12) * 6.0;
            return Paint { alb: hex(0x17405f).lerp(hex(0x5fc0d8), hi.clamp(0.0, 1.0) * 0.7), glow: 0.0 }
        }
        5 => return p(0xd79a3a),
        6 => return p(0x4c4460),
        _ => return g(0xaef6ff, 1.0),
    }
}

// --- 2. Tempest: indigo and gold, lightning ---------------------------------------------------
/// What:
///     `T_WING` is the outline and thickness of Tempest's main wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the lightning bolt painted on it read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const T_WING = { root: 0.06, tip: 0.90, front: [0.20, 0.42], back: [-0.44, 0.02], z: [0.02, 0.05], thick: [0.050, 0.014], bow: -0.06, round: 0.08 };
/// ```
const T_WING: Wing = Wing { root: 0.06, tip: 0.90, front: (0.20, 0.42), back: (-0.44, 0.02), z: (0.02, 0.05), thick: (0.050, 0.014), bow: -0.06, round: 0.08 };
/// What:
///     `T_REAR` is Tempest's rear wing or tail outline with the same fields as its main wing.
/// Why:
///     The rear plane is shaped and painted from its own outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const T_REAR = { root: 0.05, tip: 0.52, front: [-0.34, -0.62], back: [-0.70, -0.84], z: [0.0, -0.03], thick: [0.030, 0.012], bow: 0.0, round: 0.15 };
/// ```
const T_REAR: Wing = Wing { root: 0.05, tip: 0.52, front: (-0.34, -0.62), back: (-0.70, -0.84), z: (0.0, -0.03), thick: (0.030, 0.012), bow: 0.0, round: 0.15 };
/// What:
///     `tempest` is the signed-distance shape of the indigo lightning plane:
///     fuselage,
///     forked nose,
///     spark ball,
///     canopy,
///     coils,
///     wing rods and tips,
///     fin,
///     engine and exhaust with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Tempest from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tempest(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn tempest(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.18, 0.0), vec3(0.115, 0.74, 0.105)), ell(q, vec3(0.0, -0.38, 0.0), vec3(0.150, 0.46, 0.100)), 0.12);
    let fork = cone(m, vec3(0.055, 0.62, -0.01), vec3(0.105, 0.97, -0.01), 0.045, 0.012);
    let spark = ball(q, vec3(0.0, 0.86, -0.01), 0.050);
    let can = ell(q, vec3(0.0, 0.30, 0.080), vec3(0.068, 0.25, 0.075));
    let coil = [0.44, 0.60, 0.76].iter().fold(9.0f32, |a, &x| {
        let y = 0.17 + (x - 0.06) * 0.26 / 0.84 + 0.02;
        return a.min(ring_y(m, vec3(x, y, 0.045), 0.070 - (x - 0.44) * 0.03, 0.014))
    });
    let rod = capsule(m, vec3(0.92, 0.02, 0.055), vec3(0.92, 0.62, 0.055), 0.020);
    let tip = ball(m, vec3(0.92, 0.64, 0.055), 0.036);
    let fin = {
        let r = vec3(m.x - 0.36 - (m.z - 0.02) * 0.45, m.y, m.z);
        let s = ((r.z) / 0.30).clamp(0.0, 1.0);
        let (f, b) = (-0.46 - 0.22 * s, -0.80 - 0.10 * s);
        let d = vec3(r.x.abs() - 0.012, (r.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (r.z - 0.14).abs() - 0.15);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.72
    };
    let eng = cyl_y(m, vec3(0.085, -0.80, 0.0), 0.062, 0.060, 0.02);
    let fire = ball(m, vec3(0.085, -0.845, 0.0), 0.048);
    return best(&[(body, 1), (T_WING.d(m), 2), (T_REAR.d(m), 2), (fork, 3), (spark, 7), (can, 4), (coil, 3), (rod, 3), (tip, 7), (fin, 5), (eng, 3), (fire, 7)])
}
/// What:
///     `tempest_paint` colours Tempest's indigo hull with gold trim,
///     wings with a glowing lightning bolt and gold leading edge,
///     gold coils and fin,
///     cyan canopy glass and a pale cyan exhaust.
/// Why:
///     The paint function turns the material numbers from `tempest` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tempestPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn tempest_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.014 && n.z > 0.2 {
                return p(0xe9b14a)
            } else if line(q.y + 0.10, 0.010) || line(q.y + 0.46, 0.010) {
                return p(0x1c1a44)
            } else if q.y > 0.48 {
                return p(0x5a63c8)
            } else {
                return p(0x363c93)
            }
        }
        2 => {
            let x = q.x.abs();
            if q.y < -0.30 && x < 0.55 && q.z < 0.02 && x > 0.10 {
                return if x > 0.46 { p(0xe9b14a) } else { p(0x2c2f78) };
            }
            let (s, c) = T_WING.uv(vec3(x, q.y, q.z));
            // A bolt of light painted across the wing.
            let z = (s * 9.0).fract();
            let zig = 0.40 + 0.16 * if (s * 9.0) as i32 % 2 == 0 { z - 0.5 } else { 0.5 - z };
            if c > 0.92 {
                return p(0xe9b14a)
            } else if n.z > 0.0 && (c - zig).abs() < 0.050 && s > 0.12 && s < 0.90 {
                return g(0x8ff4ff, 0.75)
            } else if c < 0.10 {
                return p(0x23245f)
            } else if (s * 6.0).fract() < 0.035 {
                return p(0x23245f)
            } else {
                return Paint { alb: hex(0x3d45a6).lerp(hex(0x6b78e0), s * 0.7), glow: 0.0 }
            }
        }
        3 => return p(0xe0a340),
        4 => return Paint { alb: hex(0x0e3f58).lerp(hex(0x7ee8ea), ((q.z - 0.09) * 7.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => {
            if q.z > 0.21 { return p(0xe9b14a) } else { return p(0x4a52b8) }
        }
        _ => return g(0xa6f3ff, 1.0),
    }
}

// --- 3. Cinder: copper moth, bursting fire ----------------------------------------------------
/// What:
///     `C_WING` is the outline and thickness of Cinder's front wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the moth-eye paint on it read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C_WING = { root: 0.05, tip: 0.88, front: [0.36, 0.52], back: [-0.02, -0.12], z: [0.03, 0.14], thick: [0.046, 0.018], bow: 0.06, round: 0.42 };
/// ```
const C_WING: Wing = Wing { root: 0.05, tip: 0.88, front: (0.36, 0.52), back: (-0.02, -0.12), z: (0.03, 0.14), thick: (0.046, 0.018), bow: 0.06, round: 0.42 };
/// What:
///     `C_HIND` is the outline of Cinder's rear wing with the same fields as the front wing.
/// Why:
///     The hind wing has its own circle position and colours in the moth-eye paint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C_HIND = { root: 0.05, tip: 0.62, front: [-0.10, -0.22], back: [-0.40, -0.80], z: [0.0, -0.02], thick: [0.036, 0.016], bow: 0.04, round: 0.55 };
/// ```
const C_HIND: Wing = Wing { root: 0.05, tip: 0.62, front: (-0.10, -0.22), back: (-0.40, -0.80), z: (0.0, -0.02), thick: (0.036, 0.016), bow: 0.04, round: 0.55 };
/// What:
///     `cinder` is the signed-distance shape of the copper moth plane:
///     body,
///     eyes,
///     feelers,
///     canopy,
///     side pots and maws,
///     tail,
///     exhaust,
///     and its two wing pairs with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Cinder from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cinder(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn cinder(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.28, 0.02), vec3(0.155, 0.40, 0.145)), ell(q, vec3(0.0, -0.36, 0.0), vec3(0.120, 0.54, 0.110)), 0.10);
    let eye = ball(m, vec3(0.075, 0.62, 0.055), 0.058);
    let feel = cone(m, vec3(0.05, 0.64, 0.07), vec3(0.24, 0.94, 0.17), 0.016, 0.010).min(ball(m, vec3(0.24, 0.94, 0.17), 0.026));
    let can = ell(q, vec3(0.0, 0.34, 0.125), vec3(0.085, 0.20, 0.080));
    let pot = cyl_y(m, vec3(0.34, 0.36, -0.02), 0.060, 0.13, 0.03);
    let maw = ball(m, vec3(0.34, 0.475, -0.02), 0.044);
    let tail = cone(q, vec3(0.0, -0.80, 0.0), vec3(0.0, -0.95, 0.02), 0.070, 0.035);
    let fire = ball(q, vec3(0.0, -0.955, 0.02), 0.052);
    return best(&[(body, 1), (C_WING.d(m), 2), (C_HIND.d(m), 3), (eye, 4), (feel, 5), (can, 6), (pot, 5), (maw, 7), (tail, 5), (fire, 7)])
}
/// What:
///     `cinder_paint` colours Cinder's copper body with dark bands,
///     its moth-eye wings with gold and orange rings,
///     gold eyes,
///     feet and pots,
///     a dark glowing canopy and a warm exhaust.
/// Why:
///     The paint function turns the material numbers from `cinder` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cinderPaint(m: number, q: Vec3, _n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn cinder_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            let k = (q.y * 9.0).rem_euclid(1.0);
            if q.y < 0.02 {
                if k < 0.40 { return p(0xf0a43c) } else { return p(0x5a2430) }
            } else {
                return p(0x7c2f34)
            }
        }
        2 | 3 => {
            let w = if m == 2 { &C_WING } else { &C_HIND };
            let (s, c) = w.uv(vec3(q.x.abs(), q.y, q.z));
            // Moth eyes.
            let (cx, cy, r) = if m == 2 { (0.60, 0.52, 0.120) } else { (0.58, 0.50, 0.088) };
            let chord = 0.40;
            let d = vec2((s - cx) * (w.tip - w.root), (c - cy) * chord).length() / r;
            if d < 0.34 {
                return g(0xffd873, 0.55)
            } else if d < 0.58 {
                return p(0x35131f)
            } else if d < 0.80 {
                return g(0xff8a35, 0.30)
            } else if d < 1.0 {
                return p(0x35131f)
            } else if c > 0.90 || s > 0.95 {
                return p(0xf6d79a)
            } else if c < 0.14 {
                return p(0x4a1c2a)
            } else if ((s * 11.0 + c * 0.8).rem_euclid(1.0)) < 0.07 {
                return p(0x9c3f28)
            } else {
                return Paint { alb: hex(0xd9672c).lerp(hex(0xf0a545), c * 0.8), glow: 0.0 }
            }
        }
        4 => return g(0xff9a3d, 0.45),
        5 => return p(0xc98438),
        6 => return Paint { alb: hex(0x3a1430).lerp(hex(0xff9c74), ((q.z - 0.15) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        _ => return g(0xffc060, 1.0),
    }
}

// --- 4. Wraith: a fast enemy ray ----------------------------------------------------------------
/// What:
///     `W_WING` is the outline and thickness of Wraith's broad wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the pink glowing stripe pattern painted on it read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const W_WING = { root: 0.02, tip: 0.92, front: [0.62, -0.30], back: [-0.52, -0.52], z: [0.0, 0.20], thick: [0.095, 0.014], bow: -0.05, round: 0.12 };
/// ```
const W_WING: Wing = Wing { root: 0.02, tip: 0.92, front: (0.62, -0.30), back: (-0.52, -0.52), z: (0.0, 0.20), thick: (0.095, 0.014), bow: -0.05, round: 0.12 };
/// What:
///     `wraith` is the signed-distance shape of the fast enemy ray:
///     body,
///     horns,
///     eyes,
///     tail,
///     gun balls,
///     back ridge and its wing with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Wraith from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wraith(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn wraith(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = ell(q, vec3(0.0, 0.10, 0.02), vec3(0.17, 0.60, 0.13));
    let horn = cone(m, vec3(0.10, 0.52, 0.0), vec3(0.20, 0.90, -0.05), 0.050, 0.010);
    let eye = ell(q, vec3(0.0, 0.44, 0.105), vec3(0.085, 0.13, 0.060));
    let tail = cone(q, vec3(0.0, -0.40, 0.02), vec3(0.0, -0.95, 0.09), 0.060, 0.012);
    let gun = ball(m, vec3(0.30, 0.22, -0.03), 0.060);
    let ridge = (0..4).fold(9.0f32, |a, i| return a.min(ell(q, vec3(0.0, 0.14 - i as f32 * 0.16, 0.13 - i as f32 * 0.012), vec3(0.035, 0.085, 0.060))));
    return best(&[(su(body, W_WING.d(m), 0.05), 1), (horn, 2), (eye, 3), (tail, 1), (gun, 3), (ridge, 2)])
}
/// What:
///     `wraith_paint` colours Wraith's dark violet hull and wing with pink glowing veins,
///     purple horns and a bright pink eye and exhaust.
/// Why:
///     The paint function turns the material numbers from `wraith` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wraithPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn wraith_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let (s, c) = W_WING.uv(vec3(q.x.abs(), q.y, q.z));
            let v = ((s * 5.0 - c * 1.6).rem_euclid(1.0) - 0.5).abs();
            if n.z > 0.1 && v < 0.045 && s > 0.16 && s < 0.93 && c > 0.10 && c < 0.88 {
                return g(0xff4fb0, 0.60)
            } else if c > 0.93 && s > 0.1 {
                return p(0x9a5cc8)
            } else {
                return Paint { alb: hex(0x3a2358).lerp(hex(0x6d3f92), s), glow: 0.0 }
            }
        }
        2 => return p(0xb98ae0),
        _ => return g(0xff62b8, 1.0),
    }
}

// --- 5. Scarab: a slow, armoured enemy ----------------------------------------------------------
/// What:
///     `S_WING` is the outline and thickness of Scarab's small wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the gold-and-glow pattern painted on it read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S_WING = { root: 0.20, tip: 0.95, front: [0.22, -0.02], back: [-0.22, -0.30], z: [0.10, 0.02], thick: [0.022, 0.010], bow: 0.05, round: 0.35 };
/// ```
const S_WING: Wing = Wing { root: 0.20, tip: 0.95, front: (0.22, -0.02), back: (-0.22, -0.30), z: (0.10, 0.02), thick: (0.022, 0.010), bow: 0.05, round: 0.35 };
/// What:
///     `scarab` is the signed-distance shape of the armoured beetle enemy:
///     shell,
///     belly,
///     head,
///     jaws,
///     eyes,
///     back gem,
///     legs and wings with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Scarab from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scarab(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn scarab(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let shell = ell(q, vec3(0.0, -0.14, 0.05), vec3(0.42, 0.62, 0.27)).max(-(q.z + 0.06));
    let groove = m.x - 0.016;
    let shell = shell.max(-(groove.max(-(q.y + 0.9)))).max(-((q.y - 0.26).abs() - 0.018));
    let belly = ell(q, vec3(0.0, -0.12, -0.02), vec3(0.34, 0.55, 0.17));
    let head = ell(q, vec3(0.0, 0.50, 0.03), vec3(0.24, 0.20, 0.15));
    let jaw = cone(m, vec3(0.13, 0.60, 0.0), vec3(0.16, 0.88, 0.0), 0.050, 0.018).min(cone(m, vec3(0.16, 0.88, 0.0), vec3(0.05, 0.97, 0.0), 0.022, 0.008));
    let eye = ball(m, vec3(0.150, 0.60, 0.085), 0.060);
    let gem = ell(q, vec3(0.0, 0.10, 0.285), vec3(0.075, 0.115, 0.060));
    let legs = [0.16f32, -0.12, -0.40].iter().fold(9.0f32, |a, &y| return a.min(cone(m, vec3(0.30, y, -0.05), vec3(0.62, y - 0.10, -0.16), 0.032, 0.014)));
    return best(&[(shell, 1), (belly, 2), (head, 3), (jaw, 4), (eye, 5), (gem, 5), (S_WING.d(m), 6), (legs, 4)])
}
/// What:
///     `scarab_paint` colours Scarab's teal shell with a purple sheen and a glowing orange split,
///     red belly light,
///     teal head and gold accents.
/// Why:
///     The paint function turns the material numbers from `scarab` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scarabPaint(m: number, q: Vec3, _n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn scarab_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            let k = ((q.y * 7.0 + q.x.abs() * 2.2).rem_euclid(1.0) - 0.5).abs();
            if q.x.abs() < 0.035 {
                return g(0xff7a3c, 0.8)
            } else if k < 0.05 {
                return p(0x1c5a5e)
            } else {
                return Paint { alb: hex(0x1f7a74).lerp(hex(0x7b4fb8), (q.x.abs() * 2.2 + 0.25 - q.y * 0.3).clamp(0.0, 1.0)), glow: 0.0 }
            }
        }
        2 => return g(0xc6402a, 0.10),
        3 => return p(0x255f6a),
        4 => return p(0xd79a3a),
        5 => return g(0xff8a3c, 1.0),
        _ => {
            let (s, c) = S_WING.uv(vec3(q.x.abs(), q.y, q.z));
            if ((s * 4.0 + c).rem_euclid(1.0)) < 0.12 || c > 0.9 { return p(0xd79a3a) } else { return g(0xffb27a, 0.22) }
        }
    }
}

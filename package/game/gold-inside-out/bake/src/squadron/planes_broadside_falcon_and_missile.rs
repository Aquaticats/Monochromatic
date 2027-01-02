//! The shapes and paint of Broadside,
//! Falcon and the missile.
//!
//! What:
//!     The wooden gunship Broadside,
//!     the emerald raptor Falcon,
//!     and the missile both sides fire.
//! Why:
//!     Each model's solid shape and its paint are kept beside each other,
//!     so one machine can be changed without touching the others.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export broadside, broadsidePaint, falcon, falconPaint, missile, missilePaint
//! ```

/// What:
///     The paint helpers of `crate::models` used here:
///     `Paint` is a surface colour plus a glow strength,
///     `p` and `g` build a plain and a glowing paint,
///     `hex` turns a 24-bit screen colour into three floats,
///     `best` picks the nearest shape from a list of distances,
///     and `line` tests whether a coordinate sits within a band.
/// Why:
///     Every shape here returns a material number and every paint looks it up
///     and returns a `Paint`;
///     these helpers keep those expressions short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Paint, best, g, hex, line, p } from './models/model_types';
/// ```
use crate::models::{Paint, best, g, hex, line, p};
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
///     Broadside,
///     Falcon and the missile are built from those primitives and ask their signed distance at a point `q`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sdf from './sdf';
/// ```
use crate::sdf::*;
/// What:
///     `glam` is a small and fast linear algebra crate for 2D and 3D vectors,
///     used widely in Rust graphics programs.
///     `Vec3` is a triple of 32-bit floats,
///     and `vec3(x, y, z)` builds one.
/// Why:
///     Model shapes take `Vec3` points and compare them with positions and sizes written as vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector3, vec3 } from 'three';
/// ```
use glam::{Vec3, vec3};

// --- Broadside: a wooden gunship with rows of brass guns on both sides ---------------------------
/// What:
///     `B_WING` is the outline and thickness of Broadside's sail-wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the sail-cloth paint on it both read this outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const B_WING = { root: 0.12, tip: 0.95, front: [0.16, 0.10], back: [-0.20, -0.14], z: [0.17, 0.20], thick: [0.040, 0.020], bow: 0.02, round: 0.26 };
/// ```
const B_WING: Wing = Wing { root: 0.12, tip: 0.95, front: (0.16, 0.10), back: (-0.20, -0.14), z: (0.17, 0.20), thick: (0.040, 0.020), bow: 0.02, round: 0.26 };
/// What:
///     `B_TAIL` is Broadside's small tail sail outline with the same fields as the main wing.
/// Why:
///     The tail sail is shaped and painted from its own outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const B_TAIL = { root: 0.05, tip: 0.40, front: [-0.62, -0.72], back: [-0.86, -0.88], z: [0.12, 0.15], thick: [0.024, 0.012], bow: 0.0, round: 0.30 };
/// ```
const B_TAIL: Wing = Wing { root: 0.05, tip: 0.40, front: (-0.62, -0.72), back: (-0.86, -0.88), z: (0.12, 0.15), thick: (0.024, 0.012), bow: 0.0, round: 0.30 };
/// What:
///     `B_GUNS` lists the y positions of the four brass guns along each side of Broadside.
/// Why:
///     Shape and paint loop over the same four places to put a barrel,
///     muzzle,
///     port
///     and trim on each gun.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const B_GUNS: number[] = [0.44, 0.27, -0.30, -0.46];
/// ```
const B_GUNS: [f32; 4] = [0.44, 0.27, -0.30, -0.46];
/// What:
///     `broadside` is the signed-distance shape of the wooden gunship:
///     hull,
///     deck,
///     rails,
///     cabin,
///     beak,
///     brass guns,
///     ports,
///     sail wings,
///     tail,
///     fan,
///     hub and exhaust with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Broadside from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function broadside(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub fn broadside(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    // A hull with a keel.
    let hull = su(ell(q, vec3(0.0, 0.06, 0.01), vec3(0.200, 0.80, 0.150)), ell(q, vec3(0.0, 0.04, -0.09), vec3(0.085, 0.72, 0.125)), 0.08);
    let deck = bx(q, vec3(0.0, -0.05, 0.120), vec3(0.120, 0.50, 0.040), 0.03);
    let rail = capsule(m, vec3(0.165, 0.52, 0.060), vec3(0.165, -0.52, 0.060), 0.020);
    let cabin = ell(q, vec3(0.0, 0.42, 0.150), vec3(0.095, 0.170, 0.095));
    let beak = cone(q, vec3(0.0, 0.80, 0.02), vec3(0.0, 0.97, 0.05), 0.050, 0.012);
    let (mut gun, mut mouth, mut port) = (9.0f32, 9.0f32, 9.0f32);
    for y in B_GUNS {
        gun = gun.min(cone(m, vec3(0.14, y, 0.0), vec3(0.40, y, -0.055), 0.036, 0.026));
        mouth = mouth.min(cone(m, vec3(0.375, y, -0.050), vec3(0.415, y, -0.058), 0.036, 0.038));
        port = port.min(bx(m, vec3(0.185, y, 0.0), vec3(0.016, 0.052, 0.046), 0.010));
    }
    let fan = ring_y(m, vec3(0.60, 0.02, 0.19), 0.115, 0.024);
    let hub = ell(m, vec3(0.60, 0.02, 0.19), vec3(0.042, 0.130, 0.042));
    let fire = ball(m, vec3(0.60, -0.13, 0.19), 0.036);
    let fin = {
        let s = ((q.z - 0.10) / 0.28).clamp(0.0, 1.0);
        let (f, b) = (-0.58 - 0.14 * s, -0.88 - 0.05 * s);
        let d = vec3(q.x.abs() - 0.014, (q.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (q.z - 0.23).abs() - 0.15);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.85
    };
    return best(&[(hull, 1), (deck, 2), (rail, 5), (cabin, 4), (beak, 5), (gun, 6), (mouth, 5), (port, 8), (B_WING.d(m), 3), (B_TAIL.d(m), 3), (fan, 5), (hub, 6), (fire, 7), (fin, 9)])
}
/// What:
///     `broadside_paint` colours the wooden hull,
///     deck,
///     sail wing,
///     cyan cabin glass,
///     brass guns and teal ports of Broadside,
///     plus its warm exhaust.
/// Why:
///     The paint function turns the material numbers from `broadside` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function broadsidePaint(m: number, q: Vec3, _: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn broadside_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            // Planks, and a pale band along the gun ports.
            if q.z < 0.055 && q.z > -0.050 {
                return p(0xefdcae)
            } else if (q.z * 22.0).rem_euclid(1.0) < 0.16 {
                return p(0x54270f)
            } else {
                return Paint { alb: hex(0x7a3d1a).lerp(hex(0x96562a), (q.y * 5.0).sin() * 0.5 + 0.5), glow: 0.0 }
            }
        }
        2 => {
            if (q.x * 20.0).rem_euclid(1.0) < 0.15 { return p(0x8a5c30) } else { return p(0xc08c50) }
        }
        3 => {
            let w = if q.y < -0.5 { &B_TAIL } else { &B_WING };
            let (s, c) = w.uv(vec3(q.x.abs(), q.y, q.z));
            // Sail cloth on ribs.
            if c > 0.90 || s > 0.94 {
                return p(0xd29a3c)
            } else if (0.66..0.80).contains(&s) {
                return p(0x1f8a86)
            } else if (s * 9.0).fract() < 0.07 {
                return p(0xb49a70)
            } else {
                return Paint { alb: hex(0xe6d3a6).lerp(hex(0xf8edcb), c), glow: 0.0 }
            }
        }
        4 => return Paint { alb: hex(0x103c3c).lerp(hex(0x8ff0dc), ((q.z - 0.14) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => return p(0xd29a3c),
        6 => return p(0x3c4148),
        8 => return p(0x1f8a86),
        9 => {
            if q.z > 0.30 { return p(0xd29a3c) } else { return p(0x1f8a86) }
        }
        _ => return g(0xffe2a0, 1.0),
    }
}

// --- Falcon: emerald and white, a folded raptor with missiles under its wings ---------------------
/// What:
///     `F_WING` is the outline and section of Falcon's main wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and its feather paint both read this outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const F_WING = { root: 0.05, tip: 0.86, front: [0.34, -0.44], back: [-0.46, -0.72], z: [0.02, 0.0], thick: [0.046, 0.014], bow: 0.05, round: 0.05 };
/// ```
const F_WING: Wing = Wing { root: 0.05, tip: 0.86, front: (0.34, -0.44), back: (-0.46, -0.72), z: (0.02, 0.0), thick: (0.046, 0.014), bow: 0.05, round: 0.05 };
/// What:
///     `F_TAIL` is Falcon's small tail outline with the same fields as its wing.
/// Why:
///     The tail feathers are shaped and painted from this outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const F_TAIL = { root: 0.04, tip: 0.40, front: [-0.60, -0.84], back: [-0.84, -0.95], z: [0.01, 0.02], thick: [0.024, 0.010], bow: 0.0, round: 0.06 };
/// ```
const F_TAIL: Wing = Wing { root: 0.04, tip: 0.40, front: (-0.60, -0.84), back: (-0.84, -0.95), z: (0.01, 0.02), thick: (0.024, 0.010), bow: 0.0, round: 0.06 };
/// What:
///     `falcon` is the signed-distance shape of the emerald raptor:
///     body,
///     beak,
///     eyes,
///     canopy,
///     wing and tail feathers,
///     two capsule missiles with heads and racks,
///     a tail fin,
///     engine and exhaust with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Falcon from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function falcon(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub fn falcon(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.14, 0.0), vec3(0.110, 0.72, 0.105)), ell(q, vec3(0.0, -0.44, 0.0), vec3(0.145, 0.46, 0.085)), 0.12);
    let beak = cone(q, vec3(0.0, 0.76, -0.015), vec3(0.0, 0.96, -0.065), 0.050, 0.008);
    let eyes = ell(m, vec3(0.062, 0.60, 0.045), vec3(0.030, 0.060, 0.026));
    let can = ell(q, vec3(0.0, 0.36, 0.085), vec3(0.064, 0.22, 0.070));
    let (mut rocket, mut head, mut rack) = (9.0f32, 9.0f32, 9.0f32);
    for (x, y) in [(0.34f32, 0.02f32), (0.54, -0.16)] {
        rocket = rocket.min(capsule(m, vec3(x, y + 0.13, -0.075), vec3(x, y - 0.22, -0.075), 0.034));
        head = head.min(cone(m, vec3(x, y + 0.15, -0.075), vec3(x, y + 0.24, -0.075), 0.034, 0.010));
        rack = rack.min(bx(m, vec3(x, y - 0.05, -0.036), vec3(0.012, 0.11, 0.030), 0.006));
    }
    let fin = {
        let r = vec3(m.x - 0.17 - (m.z - 0.02) * 0.40, m.y, m.z);
        let s = (r.z / 0.28).clamp(0.0, 1.0);
        let (f, b) = (-0.50 - 0.24 * s, -0.80 - 0.10 * s);
        let d = vec3(r.x.abs() - 0.012, (r.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (r.z - 0.13).abs() - 0.14);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.72
    };
    let eng = cyl_y(m, vec3(0.072, -0.86, 0.0), 0.060, 0.060, 0.02);
    let fire = ball(m, vec3(0.072, -0.905, 0.0), 0.046);
    return best(&[(body, 1), (F_WING.d(m), 2), (F_TAIL.d(m), 2), (beak, 3), (eyes, 8), (can, 4), (rocket, 5), (head, 6), (rack, 9), (fin, 3), (eng, 9), (fire, 7)])
}
/// What:
///     `falcon_paint` colours Falcon's emerald and white body,
///     speckled belly,
///     feathered wing and tail,
///     gold beak,
///     amber eyes,
///     white missiles with red heads,
///     and pale green exhaust glow.
/// Why:
///     The paint function turns the material numbers from `falcon` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function falconPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn falcon_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.y > 0.52 {
                return p(0xf4f1e2)
            } else if n.z < -0.2 {
                // Speckled below, like the bird.
                if ((q.y * 11.0).rem_euclid(1.0) < 0.35) ^ ((q.x * 14.0).rem_euclid(1.0) < 0.5) { return p(0xb9c9a8) } else { return p(0xf4f1e2) }
            } else if (q.y * 7.0 + q.x.abs() * 6.0).rem_euclid(1.0) < 0.10 {
                return p(0x0c5a40)
            } else {
                return p(0x159a68)
            }
        }
        2 => {
            let (s, c) = if q.y < -0.62 && q.x.abs() < 0.42 { F_TAIL.uv(vec3(q.x.abs(), q.y, q.z)) } else { F_WING.uv(vec3(q.x.abs(), q.y, q.z)) };
            // Long feathers along the back edge, small ones before them.
            if c > 0.93 {
                return p(0xe9b14a)
            } else if n.z < -0.2 {
                return p(0xe6e6d2)
            } else if c < 0.34 {
                if (s * 11.0).fract() < 0.12 { return p(0x0c5a40) } else if c < 0.08 { return p(0xf4f1e2) } else { return p(0x24b981) }
            } else if c < 0.40 {
                return p(0xf4f1e2)
            } else if ((s * 15.0).fract() - 0.5).abs() * 0.24 + (c * 6.0).fract() * 0.20 < 0.045 {
                return p(0x0c5a40)
            } else {
                return Paint { alb: hex(0x0f7f56).lerp(hex(0x1ea873), c), glow: 0.0 }
            }
        }
        3 => return p(0xe9b14a),
        4 => return Paint { alb: hex(0x3a2408).lerp(hex(0xffd070), ((q.z - 0.09) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => return p(0xf0efe8),
        6 => return p(0xe0452f),
        8 => return g(0xffd24a, 0.8),
        9 => return p(0x4b5660),
        _ => return g(0xc4ffe4, 1.0),
    }
}

/// A missile in the air.
pub fn missile(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = capsule(q, vec3(0.0, 0.42, 0.0), vec3(0.0, -0.62, 0.0), 0.125);
    let head = cone(q, vec3(0.0, 0.50, 0.0), vec3(0.0, 0.92, 0.0), 0.120, 0.020);
    let band = ring_y(q, vec3(0.0, 0.40, 0.0), 0.120, 0.022);
    let plate = |r: Vec3, y: f32, long: f32, wide: f32| {
        let back = ((r.x - 0.1) / wide).clamp(0.0, 1.0) * long * 0.6;
        let d = vec3(r.x - 0.1 - wide, (r.y - y + back * 0.5).abs() - long * 0.5 + back * 0.4, r.z.abs() - 0.014);
        return (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.75
    };
    let up = vec3(q.z.abs(), q.y, q.x);
    let fins = plate(m, -0.62, 0.34, 0.30).min(plate(up, -0.62, 0.34, 0.30)).min(plate(m, 0.16, 0.18, 0.17)).min(plate(up, 0.16, 0.18, 0.17));
    let fire = ball(q, vec3(0.0, -0.74, 0.0), 0.100);
    return best(&[(body, 1), (head, 2), (band, 3), (fins, 4), (fire, 7)])
}
/// What:
///     `missile_paint` colours the missile's white body with a green band,
///     red nose,
///     gold ring,
///     grey fins and warm exhaust.
/// Why:
///     The missile model's material numbers from `missile` need colours for the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missilePaint(m: number, q: Vec3, _: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn missile_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y + 0.10, 0.05) { return p(0x159a68) } else { return p(0xf0efe8) }
        }
        2 => return p(0xe0452f),
        3 => return p(0xe9b14a),
        4 => return p(0x9aa6ae),
        _ => return g(0xfff0c0, 1.0),
    }
}

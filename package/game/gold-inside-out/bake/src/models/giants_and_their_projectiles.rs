//! The shapes and paint of Golem,
//! Manta and Seeker.
//!
//! What:
//!     Golem the walking stone giant with a mortar on its back,
//!     Manta the great ray that drops seekers,
//!     and Seeker the small homing projectile.
//! Why:
//!     Each model's solid shape and its paint are kept beside each other,
//!     so one of these larger enemies or its projectile can be changed alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export golem, golemPaint, manta, mantaPaint, seeker, seekerPaint
//! ```

/// What:
///     The shared model types and paint helpers of `super::model_types`:
///     `Paint` is a colour plus a glow strength,
///     `p` and `g` build a plain and a glowing paint,
///     `hex` turns a 24-bit colour into floats,
///     and `best` picks the nearest shape.
/// Why:
///     Every shape below returns a material number and every paint looks it up
///     and returns a `Paint`,
///     so these helpers keep the expressions short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Paint, best, g, hex, p } from './model_types';
/// ```
use super::model_types::{Paint, best, g, hex, p};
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

// --- 14. Golem: a walking giant with a mortar on its back ------------------------------------------------
/// What:
///     `golem` is the signed-distance shape of the stone giant:
///     legs,
///     knees,
///     hip,
///     chest,
///     shoulders,
///     arms,
///     fists,
///     bands,
///     head,
///     brow,
///     eye,
///     core,
///     ring and the mortar pot,
///     lip and melt on its back with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Golem from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function golem(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn golem(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let leg = bx(m, vec3(0.24, -0.02, -0.52), vec3(0.120, 0.145, 0.25), 0.05).min(bx(m, vec3(0.25, 0.05, -0.76), vec3(0.150, 0.225, 0.065), 0.04));
    let knee = ball(m, vec3(0.24, 0.12, -0.42), 0.095);
    let hip = bx(q, vec3(0.0, -0.02, -0.24), vec3(0.32, 0.19, 0.10), 0.06);
    let chest = {
        // Wider at the shoulders.
        let k = ((q.z + 0.20) / 0.56).clamp(0.0, 1.0);
        let w = 0.29 + 0.16 * k;
        let d = vec3(m.x - w, (q.y - 0.01).abs() - (0.20 + 0.05 * k), (q.z - 0.08).abs() - 0.27);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.045) * 0.86
    };
    let shoulder = ball(m, vec3(0.56, 0.0, 0.28), 0.185);
    let arm = cone(m, vec3(0.62, 0.02, 0.16), vec3(0.68, 0.10, -0.18), 0.105, 0.095);
    let fist = bx(m, vec3(0.69, 0.16, -0.34), vec3(0.125, 0.145, 0.135), 0.05);
    let band = bx(m, vec3(0.665, 0.08, -0.12), vec3(0.125, 0.125, 0.040), 0.03);
    let head = ell(q, vec3(0.0, 0.24, 0.44), vec3(0.150, 0.150, 0.125));
    let brow = bx(q, vec3(0.0, 0.30, 0.50), vec3(0.150, 0.110, 0.034), 0.02);
    let eye = bx(q, vec3(0.0, 0.375, 0.435), vec3(0.095, 0.030, 0.022), 0.015);
    let core = ball(q, vec3(0.0, 0.235, 0.11), 0.105);
    let ring_ = ring_y(q, vec3(0.0, 0.255, 0.11), 0.130, 0.030);
    // The mortar leans forward over the shoulders.
    let axis = vec3(0.0, 0.36, 0.93);
    let foot = vec3(0.0, -0.20, 0.34);
    let along = (q - foot).dot(axis);
    let r = ((q - foot) - axis * along).length();
    let pot = {
        let d = vec2(r - 0.180 - 0.045 * along, (along - 0.22).abs() - 0.26);
        d.max(glam::Vec2::ZERO).length() + d.max_element().min(0.0) - 0.02
    };
    let hollow = vec2((r - 0.135).max(0.0), (0.36 - along).max(0.0)).length() - 0.0;
    let pot_hollow = pot.max(-(hollow - 0.0).min(0.2)).max(if along > 0.36 { 0.135 - r } else { -1.0 });
    let lip = {
        let c = foot + axis * 0.47;
        let l = q - c;
        let h = l.dot(axis);
        vec2((l - axis * h).length() - 0.195, h).length() - 0.040
    };
    let melt = {
        let l = q - (foot + axis * 0.37);
        ell(vec3(l.x, 0.0, 0.0) + vec3(0.0, l.dot(vec3(0.0, 0.93, -0.36)), l.dot(axis)), Vec3::ZERO, vec3(0.145, 0.145, 0.060))
    };
    return best(&[(leg, 1), (knee, 3), (hip, 2), (chest, 1), (shoulder, 2), (arm, 1), (fist, 2), (band, 3), (head, 2), (brow, 3), (eye, 5), (core, 5), (ring_, 3), (pot_hollow, 4), (lip, 3), (melt, 5)])
}
/// What:
///     `golem_paint` colours Golem's purple-grey stone with glowing fiery cracks,
///     dark joints,
///     gold bands,
///     a glowing mortar rim and a warm core.
/// Why:
///     The paint function turns the material numbers from `golem` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function golemPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn golem_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let grain = noise3(q * 9.0);
    match m {
        1 => {
            // Cracks with fire inside.
            let c = (noise3(q * 5.0 + vec3(3.1, 7.7, 1.3)) - 0.5).abs();
            if c < 0.022 && n.z < 0.9 { return g(0xff7a2c, 0.75) } else { return Paint { alb: hex(0x4d4168).lerp(hex(0x7b6d98), grain), glow: 0.0 } }
        }
        2 => return Paint { alb: hex(0x3a3052).lerp(hex(0x635580), grain), glow: 0.0 },
        3 => return p(0xc98a35),
        4 => {
            if (q.z * 11.0 + q.y * 4.0).rem_euclid(1.0) < 0.16 { return p(0xc98a35) } else { return p(0x2e2744) }
        }
        _ => return g(0xffa040, 1.0),
    }
}

// --- 15. Manta: a great ray that drops seekers ------------------------------------------------------------
/// What:
///     `M_WING` is the outline and thickness of Manta's wide wing,
///     with root and tip span,
///     front and back,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and the rows of lights painted on it read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const M_WING = { root: 0.0, tip: 0.97, front: [0.50, 0.02], back: [-0.46, -0.20], z: [0.0, 0.12], thick: [0.125, 0.012], bow: 0.13, round: 0.10 };
/// ```
const M_WING: Wing = Wing { root: 0.0, tip: 0.97, front: (0.50, 0.02), back: (-0.46, -0.20), z: (0.0, 0.12), thick: (0.125, 0.012), bow: 0.13, round: 0.10 };
/// What:
///     `manta` is the signed-distance shape of the great ray:
///     body,
///     scoop,
///     mouth,
///     tail,
///     sting,
///     fins,
///     pods,
///     eggs,
///     back spine and wings with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Manta from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manta(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn manta(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = ell(q, vec3(0.0, 0.06, 0.02), vec3(0.24, 0.52, 0.155));
    let scoop = cone(m, vec3(0.13, 0.46, 0.0), vec3(0.19, 0.76, -0.03), 0.075, 0.030);
    let mouth = ell(q, vec3(0.0, 0.52, -0.01), vec3(0.120, 0.060, 0.045));
    let tail = cone(q, vec3(0.0, -0.40, 0.02), vec3(0.0, -0.97, 0.07), 0.055, 0.010);
    let sting = octa(q, vec3(0.0, -0.93, 0.07), vec3(0.028, 0.070, 0.028));
    let fin = cone(m, vec3(0.09, -0.40, 0.04), vec3(0.20, -0.64, 0.17), 0.040, 0.010);
    let pod = ell(m, vec3(0.42, 0.06, -0.10), vec3(0.085, 0.20, 0.085));
    let egg = ball(m, vec3(0.42, 0.215, -0.10), 0.058);
    let spine = (0..5).fold(9.0f32, |a, i| return a.min(ell(q, vec3(0.0, 0.30 - i as f32 * 0.17, 0.165 - (i as f32 - 1.0).abs() * 0.014), vec3(0.040, 0.066, 0.046))));
    return best(&[(su(body, M_WING.d(m), 0.07), 1), (scoop, 2), (mouth, 3), (tail, 2), (sting, 3), (fin, 2), (pod, 4), (egg, 3), (spine, 3)])
}
/// What:
///     `manta_paint` colours Manta's dark blue wings with rows of green lights,
///     pale rims and stripes,
///     dark underside and gold-banded pods.
/// Why:
///     The paint function turns the material numbers from `manta` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mantaPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn manta_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let (s, c) = M_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // Rows of lights that follow the edge of the wing, and a pale rim.
            let row = [(0.30f32, 0.62f32, 0.040f32), (0.46, 0.60, 0.034), (0.61, 0.57, 0.028), (0.74, 0.53, 0.022), (0.85, 0.48, 0.016)];
            let spot = row.iter().any(|&(a, b, r)| return vec2((s - a) * 0.97, (c - b) * 0.55).length() < r);
            if n.z > 0.0 && spot {
                return g(0xc8ff5a, 0.9)
            } else if c > 0.92 {
                return p(0x7fc9b8)
            } else if n.z < -0.2 {
                return p(0x8fb8b4)
            } else if ((s * 7.0 + c * 2.2).rem_euclid(1.0)) < 0.09 && s > 0.2 {
                return p(0x173a52)
            } else {
                return Paint { alb: hex(0x12304a).lerp(hex(0x2a7384), (s * 0.9).clamp(0.0, 1.0)), glow: 0.0 }
            }
        }
        2 => return p(0x1d4a60),
        3 => return g(0xc8ff5a, 1.0),
        _ => {
            if (q.y * 14.0).rem_euclid(1.0) < 0.2 { return p(0xd79a3a) } else { return p(0x24566c) }
        }
    }
}

// --- 16. Seeker ----------------------------------------------------------------------------------------------
/// What:
///     `seeker` is the signed-distance shape of the homing projectile:
///     body cone,
///     eye ball,
///     hoop,
///     fins and exhaust ball with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Seeker from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seeker(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub(super) fn seeker(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = cone(q, vec3(0.0, 0.34, 0.0), vec3(0.0, -0.50, 0.0), 0.34, 0.12);
    let eye = ball(q, vec3(0.0, 0.46, 0.0), 0.29);
    let hoop = ring_y(q, vec3(0.0, 0.22, 0.0), 0.36, 0.055);
    let fin = cone(m, vec3(0.16, -0.20, 0.0), vec3(0.62, -0.72, 0.0), 0.100, 0.030).min(cone(q, vec3(0.0, -0.20, 0.10), vec3(0.0, -0.74, 0.55), 0.090, 0.030));
    let fire = ball(q, vec3(0.0, -0.62, 0.0), 0.13);
    return best(&[(body, 1), (eye, 2), (hoop, 3), (fin, 4), (fire, 2)])
}
/// What:
///     `seeker_paint` colours Seeker's dark blue body,
///     green glowing eye with a dark pupil,
///     gold hoop,
///     teal fins and bright green exhaust.
/// Why:
///     The paint function turns the material numbers from `seeker` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seekerPaint(m: number, q: Vec3, _n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub(super) fn seeker_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => return p(0x1d4a60),
        2 => {
            if q.y > 0.60 && vec2(q.x, q.z).length() < 0.11 { return p(0x16261c) } else { return g(0xd2ff66, 1.0) }
        }
        3 => return p(0xd79a3a),
        _ => return p(0x2f7f88),
    }
}

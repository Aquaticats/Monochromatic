//! The shapes and paint of Anvil,
//! Longbow,
//! Scythe and the swinging blade.
//!
//! What:
//!     Three of your planes and the blade that Scythe swings:
//!     Anvil the steel bomber,
//!     Longbow the single-gun plane,
//!     Scythe the crescent-winged fighter,
//!     and the jointed arm and blade.
//! Why:
//!     Each plane's solid shape and its paint are kept beside each other,
//!     so a change to one plane stays in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export anvil, anvilPaint, longbow, longbowPaint, scythe, scythePaint, blade, bladePaint
//! ```

/// What:
///     The paint helpers of `crate::models` used here:
///     `Paint` is a surface colour plus a glow strength,
///     `p` and `g` build a plain and a glowing paint,
///     `hex` turns a 24-bit screen colour into three floats,
///     `best` picks the nearest shape from a list of distances,
///     and `line` tests whether a coordinate sits within a band.
/// Why:
///     Every shape below returns the nearest material number and every paint
///     looks up that number and returns a `Paint`;
///     these helpers keep the return values short.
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
///     Every model in this file is built from those primitives and asks their signed distance at a point `q`.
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
///     `vec2` and `vec3` build a pair and a triple.
/// Why:
///     A model shape takes a `Vec3` point and compares it with positions and sizes written as vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector3, vec2, vec3 } from 'three';
/// ```
use glam::{Vec3, vec2, vec3};

// --- Anvil: a steel bomber, four engines, yellow stripes ----------------------------------------
/// What:
///     `A_WING` is the outline and thickness of Anvil's main wing in the plane's coordinates:
///     root and tip span across x,
///     front and back follow y,
///     z sets its height range,
///     and thick and bow shape its section.
/// Why:
///     The wing is painted and drawn from this one description so the shape and the stripes on it cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WING = { root: 0.10, tip: 0.96, front: [0.36, 0.20], back: [-0.10, -0.06], z: [0.07, 0.10], thick: [0.062, 0.026], bow: 0.0, round: 0.10 };
/// ```
const A_WING: Wing = Wing { root: 0.10, tip: 0.96, front: (0.36, 0.20), back: (-0.10, -0.06), z: (0.07, 0.10), thick: (0.062, 0.026), bow: 0.0, round: 0.10 };
/// What:
///     `A_TAIL` describes Anvil's small horizontal tail plane with the same fields as `A_WING`.
/// Why:
///     The tail is drawn from its own root,
///     tip,
///     height and thickness rather than reusing the main wing's outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TAIL = { root: 0.04, tip: 0.46, front: [-0.58, -0.66], back: [-0.82, -0.82], z: [0.05, 0.07], thick: [0.030, 0.014], bow: 0.0, round: 0.16 };
/// ```
const A_TAIL: Wing = Wing { root: 0.04, tip: 0.46, front: (-0.58, -0.66), back: (-0.82, -0.82), z: (0.05, 0.07), thick: (0.030, 0.014), bow: 0.0, round: 0.16 };
/// What:
///     `A_ENG` holds the x and y centres of Anvil's four engine nacelles on the right half of the plane;
///     the left half is mirrored from the same numbers.
/// Why:
///     Both the shape and the paint loop over the same two positions,
///     so every engine has matching nacelle and exhaust glow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_ENG: [number, number][] = [[0.33, 0.37], [0.62, 0.31]];
/// ```
const A_ENG: [(f32, f32); 2] = [(0.33, 0.37), (0.62, 0.31)];
/// What:
///     `anvil` is the signed-distance shape of the steel bomber:
///     it unions the fuselage,
///     wing,
///     tail,
///     nose ball,
///     engine nacelles,
///     belly bomb doors,
///     twin tail fins and an exhaust ball,
///     and returns the smallest distance together with a material number.
/// Why:
///     The ray walker in `bake::lib` needs one distance and material number at
///     every point to draw Anvil from all sides;
///     `anvil_paint` colours those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anvil(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub fn anvil(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(cone(q, vec3(0.0, 0.62, -0.02), vec3(0.0, -0.10, -0.02), 0.150, 0.165), cone(q, vec3(0.0, -0.10, -0.01), vec3(0.0, -0.84, 0.05), 0.160, 0.055), 0.10);
    let nose = ball(q, vec3(0.0, 0.68, -0.015), 0.142);
    let cage = (0..2).fold(ring_y(q, vec3(0.0, 0.72, -0.015), 0.135, 0.012), |a, i| return a.min(ring_y(q, vec3(0.0, 0.79 - i as f32 * 0.02, -0.015), 0.085, 0.009)));
    let can = ell(q, vec3(0.0, 0.46, 0.125), vec3(0.085, 0.160, 0.080));
    // Doors along the belly, over bombs that look out.
    let belly = bx(m, vec3(0.085, 0.08, -0.155), vec3(0.030, 0.34, 0.045), 0.012);
    let bombs = (0..3).fold(9.0f32, |a, i| return a.min(ell(q, vec3(0.0, 0.30 - i as f32 * 0.22, -0.185), vec3(0.052, 0.095, 0.052))));
    let (mut eng, mut hub, mut out) = (9.0f32, 9.0f32, 9.0f32);
    for (x, y) in A_ENG {
        eng = eng.min(cone(m, vec3(x, y + 0.08, 0.055), vec3(x, -0.14, 0.075), 0.078, 0.046));
        hub = hub.min(ring_y(m, vec3(x, y + 0.13, 0.055), 0.062, 0.020));
        out = out.min(ball(m, vec3(x, -0.185, 0.075), 0.042));
    }
    let fin = {
        // Twin upright tail plates.
        let s = ((q.z + 0.06) / 0.34).clamp(0.0, 1.0);
        let (f, b) = (-0.60 - 0.10 * s, -0.90 - 0.02 * s);
        let d = vec3((m.x - 0.45).abs() - 0.016, (q.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (q.z - 0.10).abs() - 0.17);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.008) * 0.85
    };
    return best(&[(body, 1), (A_WING.d(m), 2), (A_TAIL.d(m), 2), (nose, 4), (cage, 5), (can, 4), (belly, 6), (bombs, 8), (eng, 3), (hub, 5), (out, 7), (fin, 9)])
}
/// What:
///     `anvil_paint` gives the colour and glow of one material number `m` at point `q` with surface direction `n`.
///     It paints the blue hull with yellow stripes,
///     blue wings,
///     gold trim,
///     cyan canopy glass,
///     dark bombs and a warm exhaust.
/// Why:
///     `bake::lib` calls this function after it finds which material a ray hits,
///     so the painted picture follows the shape's material numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anvilPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn anvil_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let stripe = |t: f32| if t.rem_euclid(1.0) < 0.5 { return p(0xf2c230) } else { return p(0x23262e) };
    match m {
        1 => {
            if line(q.y - 0.24, 0.007) || line(q.y + 0.20, 0.007) || line(q.y + 0.48, 0.006) {
                return p(0x3b4552)
            } else if (-0.40..-0.30).contains(&q.y) {
                return p(0xf2c230)
            } else if n.z < -0.2 {
                return p(0xa7b4be)
            } else {
                return p(0x5680a2)
            }
        }
        2 => {
            if q.y < -0.5 {
                return if q.y < -0.78 { p(0x3b4552) } else { p(0x6f97b6) };
            }
            let (s, c) = A_WING.uv(vec3(q.x.abs(), q.y, q.z));
            if s > 0.80 && s < 0.93 {
                return stripe(s * 18.0 + c * 1.6)
            } else if c < 0.20 {
                if (s * 10.0).fract() < 0.05 { return p(0x3b4552) } else { return p(0x456a88) }
            } else if c > 0.90 {
                return p(0xcfd8dd)
            } else if (s * 7.0).fract() < 0.030 || line(c - 0.20, 0.018) {
                return p(0x34546e)
            } else {
                return Paint { alb: hex(0x5a86a9).lerp(hex(0x86b0cc), c), glow: 0.0 }
            }
        }
        3 => {
            if (q.y - 0.20).abs() < 0.035 { return p(0xf2c230) } else { return p(0x34546e) }
        }
        4 => return Paint { alb: hex(0x123a48).lerp(hex(0x8fe0dc), ((q.z - 0.02) * 5.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => return p(0xc8923e),
        6 => return stripe(q.y * 9.0),
        8 => {
            if q.y.rem_euclid(0.22) < 0.05 { return p(0xf2c230) } else { return p(0x2b3a36) }
        }
        9 => {
            if q.z > 0.16 { return p(0xf2c230) } else { return p(0x4b7494) }
        }
        _ => return g(0xffd58a, 1.0),
    }
}

// --- Longbow: ivory and azure, a plane built around one long gun ---------------------------------
/// What:
///     `L_WING` is the outline and section of Longbow's swept wing,
///     with the same fields as Anvil's `A_WING`.
/// Why:
///     The wing shape and the feather paint on it both read this one outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L_WING = { root: 0.05, tip: 0.90, front: [0.02, -0.46], back: [-0.24, -0.62], z: [0.0, 0.05], thick: [0.040, 0.014], bow: 0.17, round: 0.10 };
/// ```
const L_WING: Wing = Wing { root: 0.05, tip: 0.90, front: (0.02, -0.46), back: (-0.24, -0.62), z: (0.0, 0.05), thick: (0.040, 0.014), bow: 0.17, round: 0.10 };
/// What:
///     `L_CAN` describes the small canard wing near Longbow's nose.
/// Why:
///     The canard gets its own outline and material number,
///     painted azure and gold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L_CAN = { root: 0.05, tip: 0.33, front: [0.44, 0.32], back: [0.30, 0.25], z: [0.02, 0.06], thick: [0.022, 0.010], bow: 0.02, round: 0.20 };
/// ```
const L_CAN: Wing = Wing { root: 0.05, tip: 0.33, front: (0.44, 0.32), back: (0.30, 0.25), z: (0.02, 0.06), thick: (0.022, 0.010), bow: 0.02, round: 0.20 };
/// What:
///     `longbow` is the signed-distance shape of the ivory plane built around a long gun:
///     fuselage,
///     barrel,
///     muzzle brake,
///     rings,
///     canard,
///     wing rods and tips,
///     tail fin,
///     engine and exhaust,
///     each with a material number.
/// Why:
///     `bake::lib` walks rays against this shape to draw the plane from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longbow(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub fn longbow(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, -0.18, 0.0), vec3(0.120, 0.72, 0.125)), ell(q, vec3(0.0, 0.18, 0.02), vec3(0.085, 0.42, 0.090)), 0.10);
    // The barrel runs under the whole plane and far out in front.
    let gun = cone(q, vec3(0.0, 0.92, -0.065), vec3(0.0, -0.30, -0.075), 0.036, 0.058);
    let brake = cyl_y(q, vec3(0.0, 0.915, -0.065), 0.058, 0.055, 0.012);
    let bands = [0.62f32, 0.44, 0.26].iter().fold(9.0f32, |a, &y| return a.min(ring_y(q, vec3(0.0, y, -0.067), 0.046, 0.014)));
    let bore = ball(q, vec3(0.0, 0.962, -0.065), 0.034);
    let can = ell(q, vec3(0.0, 0.02, 0.105), vec3(0.066, 0.230, 0.078));
    // Two rods from the nose to the wing tips, like a string that is drawn.
    let string = capsule(m, vec3(0.86, -0.50, 0.045), vec3(0.10, -0.66, 0.02), 0.010);
    let tip = octa(m, vec3(0.895, -0.50, 0.05), vec3(0.035, 0.130, 0.035));
    let fin = {
        let s = ((q.z - 0.05) / 0.30).clamp(0.0, 1.0);
        let (f, b) = (-0.54 - 0.20 * s, -0.84 - 0.08 * s);
        let d = vec3(q.x.abs() - 0.013, (q.y - (f + b) * 0.5).abs() - (f - b) * 0.5, (q.z - 0.19).abs() - 0.15);
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.8
    };
    let eng = cyl_y(m, vec3(0.075, -0.86, 0.01), 0.058, 0.060, 0.02);
    let fire = ball(m, vec3(0.075, -0.905, 0.01), 0.044);
    return best(&[(body, 1), (L_WING.d(m), 2), (L_CAN.d(m), 3), (gun, 5), (brake, 6), (bands, 6), (bore, 8), (can, 4), (string, 6), (tip, 9), (fin, 3), (eng, 5), (fire, 7)])
}
/// What:
///     `longbow_paint` colours Longbow's material numbers:
///     ivory hull with an azure stripe,
///     a feathered wing,
///     a gold-edged canard,
///     dark gunmetal barrel and rings,
///     a cyan canopy and a pale blue exhaust.
/// Why:
///     The paint function turns the material numbers from `longbow` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longbowPaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn longbow_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.018 && n.z > 0.2 || line(q.y + 0.42, 0.012) {
                return p(0x2f8fd8)
            } else if n.z < -0.2 {
                return p(0xc3cfd6)
            } else {
                return p(0xf1f0e6)
            }
        }
        2 => {
            let (s, c) = L_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // Feathers of an arrow towards the tips.
            if c > 0.86 {
                return p(0xd8a848)
            } else if s > 0.52 && ((s * 13.0 + c * 1.4).rem_euclid(1.0)) < 0.48 {
                return p(0x1f6fc0)
            } else if s > 0.52 {
                return p(0x54b4ee)
            } else if line(s - 0.50, 0.010) || c < 0.10 {
                return p(0x7d98ab)
            } else {
                return p(0xf1f0e6)
            }
        }
        3 => {
            if q.z > 0.26 || q.x.abs() > 0.27 { return p(0xd8a848) } else { return p(0x2f8fd8) }
        }
        4 => return Paint { alb: hex(0x0c3050).lerp(hex(0x7ad0f0), ((q.z - 0.09) * 7.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => return p(0x45566a),
        6 => return p(0xd8a848),
        8 => return p(0x10141c),
        9 => return g(0x7fe0ff, 0.6),
        _ => return g(0xbdeeff, 1.0),
    }
}

// --- Scythe: dark steel and silver, wings like a crescent moon, a folded arm on its back ---------------
/// What:
///     `S_WING` is the crescent wing outline and section of Scythe,
///     storing root and tip span,
///     front and back points,
///     height,
///     thickness,
///     bow and roundness.
/// Why:
///     The wing shape and its cutting-edge paint read the same outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S_WING = { root: 0.05, tip: 0.84, front: [0.30, 0.58], back: [-0.30, 0.30], z: [0.02, 0.07], thick: [0.050, 0.012], bow: -0.13, round: 0.06 };
/// ```
const S_WING: Wing = Wing { root: 0.05, tip: 0.84, front: (0.30, 0.58), back: (-0.30, 0.30), z: (0.02, 0.07), thick: (0.050, 0.012), bow: -0.13, round: 0.06 };
/// What:
///     `S_TAIL` is Scythe's small tail plane outline,
///     with the same fields as the main wing.
/// Why:
///     The tail is shaped and painted from its own crescent outline rather than sharing the wing settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S_TAIL = { root: 0.05, tip: 0.40, front: [-0.42, -0.80], back: [-0.66, -0.92], z: [0.02, 0.10], thick: [0.026, 0.010], bow: 0.03, round: 0.10 };
/// ```
const S_TAIL: Wing = Wing { root: 0.05, tip: 0.40, front: (-0.42, -0.80), back: (-0.66, -0.92), z: (0.02, 0.10), thick: (0.026, 0.010), bow: 0.03, round: 0.10 };
/// What:
///     `scythe` is the signed-distance shape of the dark steel fighter:
///     fuselage,
///     beak,
///     canopy,
///     back ring,
///     post and eye,
///     ribs,
///     engines and exhaust,
///     plus its crescent wing and tail with material numbers.
/// Why:
///     `bake::lib` walks rays against this shape to draw Scythe from every view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scythe(q: Vec3): [number, number] { /* union of primitives -> [distance, material] */ }
/// ```
pub fn scythe(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.10, 0.0), vec3(0.130, 0.66, 0.105)), ell(q, vec3(0.0, -0.46, 0.01), vec3(0.095, 0.42, 0.085)), 0.10);
    let beak = cone(q, vec3(0.0, 0.66, -0.01), vec3(0.0, 0.94, -0.05), 0.055, 0.010);
    let can = ell(q, vec3(0.0, 0.36, 0.085), vec3(0.070, 0.20, 0.066));
    // A turning ring on the back, and the root of the arm.
    let ring = ring_z(q, vec3(0.0, -0.04, 0.125), 0.105, 0.026);
    let post = cyl_z(q, vec3(0.0, -0.04, 0.12), 0.058, 0.075, 0.02);
    let eye = ball(q, vec3(0.0, -0.04, 0.185), 0.036);
    let ribs = (0..3).fold(9.0f32, |a, i| return a.min(ell(q, vec3(0.0, -0.26 - i as f32 * 0.13, 0.085 - i as f32 * 0.008), vec3(0.030, 0.052, 0.042))));
    let eng = cyl_y(m, vec3(0.115, -0.62, 0.0), 0.054, 0.120, 0.025);
    let fire = ball(m, vec3(0.115, -0.735, 0.0), 0.042);
    return best(&[(body, 1), (S_WING.d(m), 2), (S_TAIL.d(m), 3), (beak, 5), (can, 4), (ring, 5), (post, 6), (eye, 7), (ribs, 5), (eng, 6), (fire, 7)])
}
/// What:
///     `scythe_paint` colours Scythe's material numbers:
///     dark steel hull with silver bands,
///     a crescent wing with a bright cutting edge and a glowing line,
///     grey tail planes,
///     a violet canopy and a pink engine glow.
/// Why:
///     The paint function turns the material numbers from `scythe` into the picture's colours and glow values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scythePaint(m: number, q: Vec3, n: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn scythe_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y - 0.18, 0.010) || line(q.y + 0.30, 0.008) {
                return p(0xc9ced8)
            } else if n.z < -0.2 {
                return p(0x1d2130)
            } else {
                return p(0x3a4260)
            }
        }
        2 => {
            let (s, c) = S_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // A bright cutting edge in front, a thin glowing line behind it.
            if c > 0.80 {
                return p(0xdfe4ea)
            } else if n.z > 0.0 && line(c - 0.70, 0.030) && s > 0.08 {
                return g(0xff6ad0, 0.8)
            } else if c < 0.10 {
                return p(0x191c29)
            } else if (s * 5.0 + c * 0.7).rem_euclid(1.0) < 0.05 {
                return p(0x1f2333)
            } else {
                return Paint { alb: hex(0x2f3650).lerp(hex(0x566189), s), glow: 0.0 }
            }
        }
        3 => {
            if q.x.abs() > 0.33 { return p(0xdfe4ea) } else { return p(0x3f4768) }
        }
        4 => return Paint { alb: hex(0x2a0d3a).lerp(hex(0xff9fe0), ((q.z - 0.09) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => return p(0xc9ced8),
        6 => return p(0x7a2f66),
        _ => return g(0xff9ae4, 1.0),
    }
}

/// The arm and its blade,
/// stretched out to the right (+x) from its hinge near the middle of the plane.
pub fn blade(q: Vec3) -> (f32, u8) {
    // Hinge at -0.93, elbow, and a long curved blade that sweeps back towards its point.
    let arm = cone(q, vec3(-0.93, 0.0, 0.0), vec3(-0.42, 0.17, 0.03), 0.050, 0.036);
    let fore = cone(q, vec3(-0.42, 0.17, 0.03), vec3(-0.10, 0.02, 0.0), 0.040, 0.034);
    let knee = ball(q, vec3(-0.42, 0.17, 0.03), 0.066);
    let root = ball(q, vec3(-0.93, 0.0, 0.0), 0.064);
    let grip = ball(q, vec3(-0.10, 0.02, 0.0), 0.058);
    // Between two circles, thin towards the front edge.
    let outer = vec2(q.x - 0.24, q.y + 0.62).length() - 0.74;
    let inner = 0.80 - vec2(q.x - 0.20, q.y + 0.86).length();
    let cut = (outer.max(inner)).max(-0.10 - q.x).max(q.x - 0.96);
    let edge = (-outer).clamp(0.0, 0.16);
    let steel = (vec2(cut.max(0.0), (q.z.abs() - (0.006 + edge * 0.16)).max(0.0)).length() + cut.max(q.z.abs() - (0.006 + edge * 0.16)).min(0.0)) * 0.8;
    return best(&[(arm, 1), (fore, 1), (knee, 2), (root, 2), (grip, 2), (steel, 3)])
}
/// What:
///     `blade_paint` colours the arm,
///     joints and steel edge of the blade:
///     grey striped arm,
///     pink joints,
///     and a white-hot glowing edge.
/// Why:
///     The blade is a separate model that Scythe carries,
///     and its material numbers from `blade` need colours for the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bladePaint(m: number, q: Vec3, _: Vec3): Paint { /* return a colour and glow */ }
/// ```
pub fn blade_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            if (q.x * 9.0).rem_euclid(1.0) < 0.22 { return p(0xc9ced8) } else { return p(0x59616e) }
        }
        2 => return p(0xb8397f),
        _ => {
            let outer = 0.74 - vec2(q.x - 0.24, q.y + 0.62).length();
            if outer < 0.030 { return g(0xffd6f4, 0.9) } else if outer < 0.050 { return g(0xff6ad0, 0.8) } else { return p(0xd5dbe3) }
        }
    }
}

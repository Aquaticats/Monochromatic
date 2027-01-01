//! The shapes and paint of everything that moves.
//! x is right,
//! y is forward,
//! z is up.
//! Each shape fits in a ball of radius 1.
use crate::sdf::*;
use crate::squadron::*;
use glam::{Vec3, vec2, vec3};

#[derive(Clone, Copy)]
pub struct Paint {
    pub alb: Vec3,
    /// Glow strength 0..1.
    /// The glow takes the surface colour.
    pub glow: f32,
}
pub struct Model {
    pub name: &'static str,
    pub shape: fn(Vec3) -> (f32, u8),
    pub paint: fn(u8, Vec3, Vec3) -> Paint,
    pub views: Views,
}
/// Which directions a model is drawn from.
#[derive(Clone, Copy)]
pub enum Views {
    /// Seen from behind and above:
    /// roll angle by tail angle.
    /// Only the right side is drawn;
    /// the game mirrors it for the left.
    Chase { cols: u32, rows: u32 },
    /// Seen from anywhere above,
    /// on a disc of directions.
    Above { n: u32 },
    /// The right half of that disc,
    /// for shapes that are the same on both sides.
    Half { cols: u32, rows: u32 },
}

pub fn hex(s: u32) -> Vec3 {
    // Colours are written as screen colours; the sheets are stored the same way.
    vec3(((s >> 16) & 255) as f32, ((s >> 8) & 255) as f32, (s & 255) as f32) / 255.0
}
pub fn p(c: u32) -> Paint {
    Paint { alb: hex(c), glow: 0.0 }
}
pub fn g(c: u32, glow: f32) -> Paint {
    Paint { alb: hex(c), glow }
}
pub fn best(list: &[(f32, u8)]) -> (f32, u8) {
    list.iter().copied().fold((9e9, 0), |a, b| if b.0 < a.0 { b } else { a })
}
pub fn line(x: f32, w: f32) -> bool {
    x.abs() < w
}

// --- 1. Kestrel: cream and red, two bolt guns -------------------------------------------------
const K_WING: Wing = Wing { root: 0.08, tip: 0.94, front: (0.36, -0.06), back: (-0.10, -0.34), z: (0.0, 0.11), thick: (0.040, 0.016), bow: 0.03, round: 0.10 };
const K_TAIL: Wing = Wing { root: 0.05, tip: 0.36, front: (-0.58, -0.74), back: (-0.80, -0.88), z: (0.03, 0.07), thick: (0.022, 0.010), bow: 0.0, round: 0.25 };
fn kestrel(q: Vec3) -> (f32, u8) {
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
    best(&[(body, 1), (K_WING.d(m), 2), (K_TAIL.d(m), 2), (fin, 3), (can, 4), (frame, 5), (nose, 5), (gun, 6), (muzzle, 5), (pod, 3), (eng, 5), (fire, 7)])
}
fn kestrel_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y + 0.24, 0.035) || line(q.y + 0.33, 0.012) {
                p(0xc9402f)
            } else if q.z < -0.03 && n.z < 0.0 {
                p(0xcbb79a)
            } else if line(q.y - 0.56, 0.008) || line(q.y + 0.60, 0.008) {
                p(0xb39d80)
            } else {
                p(0xf6eedd)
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
                p(0xe9b14a)
            } else if (0.70..0.80).contains(&s) {
                p(0xf6eedd)
            } else if line(c - 0.22, 0.012) && (0.30..0.68).contains(&s) || line(s - 0.30, 0.006) && c < 0.22 {
                p(0x7c2119)
            } else if s > 0.80 {
                p(0xb8301f)
            } else {
                // A sun mark on each wing.
                let r = vec2((s - 0.53) * 0.80, (c - 0.58) * 0.36).length();
                if r < 0.048 { p(0xf2c14e) } else if r < 0.066 { p(0xf6eedd) } else { p(0xd9452f) }
            }
        }
        3 => {
            if q.z > 0.30 { p(0xf6eedd) } else if q.x.abs() > 0.5 { p(0xeeb748) } else { p(0xe5a93c) }
        }
        4 => {
            let hi = (q.z - 0.12) * 6.0;
            Paint { alb: hex(0x17405f).lerp(hex(0x5fc0d8), hi.clamp(0.0, 1.0) * 0.7), glow: 0.0 }
        }
        5 => p(0xd79a3a),
        6 => p(0x4c4460),
        _ => g(0xaef6ff, 1.0),
    }
}

// --- 2. Tempest: indigo and gold, lightning ---------------------------------------------------
const T_WING: Wing = Wing { root: 0.06, tip: 0.90, front: (0.20, 0.42), back: (-0.44, 0.02), z: (0.02, 0.05), thick: (0.050, 0.014), bow: -0.06, round: 0.08 };
const T_REAR: Wing = Wing { root: 0.05, tip: 0.52, front: (-0.34, -0.62), back: (-0.70, -0.84), z: (0.0, -0.03), thick: (0.030, 0.012), bow: 0.0, round: 0.15 };
fn tempest(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.18, 0.0), vec3(0.115, 0.74, 0.105)), ell(q, vec3(0.0, -0.38, 0.0), vec3(0.150, 0.46, 0.100)), 0.12);
    let fork = cone(m, vec3(0.055, 0.62, -0.01), vec3(0.105, 0.97, -0.01), 0.045, 0.012);
    let spark = ball(q, vec3(0.0, 0.86, -0.01), 0.050);
    let can = ell(q, vec3(0.0, 0.30, 0.080), vec3(0.068, 0.25, 0.075));
    let coil = [0.44, 0.60, 0.76].iter().fold(9.0f32, |a, &x| {
        let y = 0.17 + (x - 0.06) * 0.26 / 0.84 + 0.02;
        a.min(ring_y(m, vec3(x, y, 0.045), 0.070 - (x - 0.44) * 0.03, 0.014))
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
    best(&[(body, 1), (T_WING.d(m), 2), (T_REAR.d(m), 2), (fork, 3), (spark, 7), (can, 4), (coil, 3), (rod, 3), (tip, 7), (fin, 5), (eng, 3), (fire, 7)])
}
fn tempest_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.014 && n.z > 0.2 {
                p(0xe9b14a)
            } else if line(q.y + 0.10, 0.010) || line(q.y + 0.46, 0.010) {
                p(0x1c1a44)
            } else if q.y > 0.48 {
                p(0x5a63c8)
            } else {
                p(0x363c93)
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
                p(0xe9b14a)
            } else if n.z > 0.0 && (c - zig).abs() < 0.050 && s > 0.12 && s < 0.90 {
                g(0x8ff4ff, 0.75)
            } else if c < 0.10 {
                p(0x23245f)
            } else if (s * 6.0).fract() < 0.035 {
                p(0x23245f)
            } else {
                Paint { alb: hex(0x3d45a6).lerp(hex(0x6b78e0), s * 0.7), glow: 0.0 }
            }
        }
        3 => p(0xe0a340),
        4 => Paint { alb: hex(0x0e3f58).lerp(hex(0x7ee8ea), ((q.z - 0.09) * 7.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => {
            if q.z > 0.21 { p(0xe9b14a) } else { p(0x4a52b8) }
        }
        _ => g(0xa6f3ff, 1.0),
    }
}

// --- 3. Cinder: copper moth, bursting fire ----------------------------------------------------
const C_WING: Wing = Wing { root: 0.05, tip: 0.88, front: (0.36, 0.52), back: (-0.02, -0.12), z: (0.03, 0.14), thick: (0.046, 0.018), bow: 0.06, round: 0.42 };
const C_HIND: Wing = Wing { root: 0.05, tip: 0.62, front: (-0.10, -0.22), back: (-0.40, -0.80), z: (0.0, -0.02), thick: (0.036, 0.016), bow: 0.04, round: 0.55 };
fn cinder(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.28, 0.02), vec3(0.155, 0.40, 0.145)), ell(q, vec3(0.0, -0.36, 0.0), vec3(0.120, 0.54, 0.110)), 0.10);
    let eye = ball(m, vec3(0.075, 0.62, 0.055), 0.058);
    let feel = cone(m, vec3(0.05, 0.64, 0.07), vec3(0.24, 0.94, 0.17), 0.016, 0.010).min(ball(m, vec3(0.24, 0.94, 0.17), 0.026));
    let can = ell(q, vec3(0.0, 0.34, 0.125), vec3(0.085, 0.20, 0.080));
    let pot = cyl_y(m, vec3(0.34, 0.36, -0.02), 0.060, 0.13, 0.03);
    let maw = ball(m, vec3(0.34, 0.475, -0.02), 0.044);
    let tail = cone(q, vec3(0.0, -0.80, 0.0), vec3(0.0, -0.95, 0.02), 0.070, 0.035);
    let fire = ball(q, vec3(0.0, -0.955, 0.02), 0.052);
    best(&[(body, 1), (C_WING.d(m), 2), (C_HIND.d(m), 3), (eye, 4), (feel, 5), (can, 6), (pot, 5), (maw, 7), (tail, 5), (fire, 7)])
}
fn cinder_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            let k = (q.y * 9.0).rem_euclid(1.0);
            if q.y < 0.02 {
                if k < 0.40 { p(0xf0a43c) } else { p(0x5a2430) }
            } else {
                p(0x7c2f34)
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
                g(0xffd873, 0.55)
            } else if d < 0.58 {
                p(0x35131f)
            } else if d < 0.80 {
                g(0xff8a35, 0.30)
            } else if d < 1.0 {
                p(0x35131f)
            } else if c > 0.90 || s > 0.95 {
                p(0xf6d79a)
            } else if c < 0.14 {
                p(0x4a1c2a)
            } else if ((s * 11.0 + c * 0.8).rem_euclid(1.0)) < 0.07 {
                p(0x9c3f28)
            } else {
                Paint { alb: hex(0xd9672c).lerp(hex(0xf0a545), c * 0.8), glow: 0.0 }
            }
        }
        4 => g(0xff9a3d, 0.45),
        5 => p(0xc98438),
        6 => Paint { alb: hex(0x3a1430).lerp(hex(0xff9c74), ((q.z - 0.15) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        _ => g(0xffc060, 1.0),
    }
}

// --- 4. Wraith: a fast enemy ray ----------------------------------------------------------------
const W_WING: Wing = Wing { root: 0.02, tip: 0.92, front: (0.62, -0.30), back: (-0.52, -0.52), z: (0.0, 0.20), thick: (0.095, 0.014), bow: -0.05, round: 0.12 };
fn wraith(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = ell(q, vec3(0.0, 0.10, 0.02), vec3(0.17, 0.60, 0.13));
    let horn = cone(m, vec3(0.10, 0.52, 0.0), vec3(0.20, 0.90, -0.05), 0.050, 0.010);
    let eye = ell(q, vec3(0.0, 0.44, 0.105), vec3(0.085, 0.13, 0.060));
    let tail = cone(q, vec3(0.0, -0.40, 0.02), vec3(0.0, -0.95, 0.09), 0.060, 0.012);
    let gun = ball(m, vec3(0.30, 0.22, -0.03), 0.060);
    let ridge = (0..4).fold(9.0f32, |a, i| a.min(ell(q, vec3(0.0, 0.14 - i as f32 * 0.16, 0.13 - i as f32 * 0.012), vec3(0.035, 0.085, 0.060))));
    best(&[(su(body, W_WING.d(m), 0.05), 1), (horn, 2), (eye, 3), (tail, 1), (gun, 3), (ridge, 2)])
}
fn wraith_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let (s, c) = W_WING.uv(vec3(q.x.abs(), q.y, q.z));
            let v = ((s * 5.0 - c * 1.6).rem_euclid(1.0) - 0.5).abs();
            if n.z > 0.1 && v < 0.045 && s > 0.16 && s < 0.93 && c > 0.10 && c < 0.88 {
                g(0xff4fb0, 0.60)
            } else if c > 0.93 && s > 0.1 {
                p(0x9a5cc8)
            } else {
                Paint { alb: hex(0x3a2358).lerp(hex(0x6d3f92), s), glow: 0.0 }
            }
        }
        2 => p(0xb98ae0),
        _ => g(0xff62b8, 1.0),
    }
}

// --- 5. Scarab: a slow, armoured enemy ----------------------------------------------------------
const S_WING: Wing = Wing { root: 0.20, tip: 0.95, front: (0.22, -0.02), back: (-0.22, -0.30), z: (0.10, 0.02), thick: (0.022, 0.010), bow: 0.05, round: 0.35 };
fn scarab(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let shell = ell(q, vec3(0.0, -0.14, 0.05), vec3(0.42, 0.62, 0.27)).max(-(q.z + 0.06));
    let groove = m.x - 0.016;
    let shell = shell.max(-(groove.max(-(q.y + 0.9)))).max(-((q.y - 0.26).abs() - 0.018));
    let belly = ell(q, vec3(0.0, -0.12, -0.02), vec3(0.34, 0.55, 0.17));
    let head = ell(q, vec3(0.0, 0.50, 0.03), vec3(0.24, 0.20, 0.15));
    let jaw = cone(m, vec3(0.13, 0.60, 0.0), vec3(0.16, 0.88, 0.0), 0.050, 0.018).min(cone(m, vec3(0.16, 0.88, 0.0), vec3(0.05, 0.97, 0.0), 0.022, 0.008));
    let eye = ball(m, vec3(0.150, 0.60, 0.085), 0.060);
    let gem = ell(q, vec3(0.0, 0.10, 0.285), vec3(0.075, 0.115, 0.060));
    let legs = [0.16f32, -0.12, -0.40].iter().fold(9.0f32, |a, &y| a.min(cone(m, vec3(0.30, y, -0.05), vec3(0.62, y - 0.10, -0.16), 0.032, 0.014)));
    best(&[(shell, 1), (belly, 2), (head, 3), (jaw, 4), (eye, 5), (gem, 5), (S_WING.d(m), 6), (legs, 4)])
}
fn scarab_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            let k = ((q.y * 7.0 + q.x.abs() * 2.2).rem_euclid(1.0) - 0.5).abs();
            if q.x.abs() < 0.035 {
                g(0xff7a3c, 0.8)
            } else if k < 0.05 {
                p(0x1c5a5e)
            } else {
                Paint { alb: hex(0x1f7a74).lerp(hex(0x7b4fb8), (q.x.abs() * 2.2 + 0.25 - q.y * 0.3).clamp(0.0, 1.0)), glow: 0.0 }
            }
        }
        2 => g(0xc6402a, 0.10),
        3 => p(0x255f6a),
        4 => p(0xd79a3a),
        5 => g(0xff8a3c, 1.0),
        _ => {
            let (s, c) = S_WING.uv(vec3(q.x.abs(), q.y, q.z));
            if ((s * 4.0 + c).rem_euclid(1.0)) < 0.12 || c > 0.9 { p(0xd79a3a) } else { g(0xffb27a, 0.22) }
        }
    }
}

// --- 6 and 7. Crawler: hull and gun -------------------------------------------------------------
fn crawler(q: Vec3) -> (f32, u8) {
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
    let hub = [-0.5f32, -0.17, 0.17, 0.5].iter().fold(9.0f32, |a, &y| a.min(ball(m, vec3(0.655, y, -0.05), 0.085)));
    let ringd = cyl_z(q, vec3(0.0, -0.02, 0.24), 0.27, 0.035, 0.02);
    let lamp = ball(m, vec3(0.28, 0.66, 0.10), 0.060);
    let pipe = cone(m, vec3(0.20, -0.62, 0.12), vec3(0.24, -0.78, 0.30), 0.052, 0.062);
    best(&[(hull, 1), (deck, 1), (ram, 2), (track, 3), (tooth, 4), (hub, 5), (ringd, 2), (lamp, 6), (pipe, 2)])
}
fn crawler_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if n.z > 0.7 && (line(q.x.abs() - 0.24, 0.018) || line(q.y + 0.47, 0.018)) {
                g(0xff7a4a, 0.55)
            } else if line((q.y * 3.0).rem_euclid(1.0) - 0.5, 0.03) {
                p(0x3a2a55)
            } else {
                p(0x5d4688)
            }
        }
        2 => p(0xcf9038),
        3 => p(0x2b2340),
        4 => p(0x8a7aa8),
        5 => g(0xff6a4a, 0.45),
        _ => g(0xffc27a, 1.0),
    }
}
fn cannon(q: Vec3) -> (f32, u8) {
    let base = cyl_z(q, vec3(0.0, 0.0, -0.20), 0.34, 0.09, 0.04);
    let orb = ball(q, vec3(0.0, 0.0, 0.02), 0.33);
    let cap = ball(q, vec3(0.0, 0.0, 0.02), 0.37).max(0.10 - q.z);
    let barrel = cone(q, vec3(0.0, 0.18, 0.05), vec3(0.0, 0.84, 0.10), 0.125, 0.085);
    let hoops = [0.42f32, 0.60].iter().fold(9.0f32, |a, &y| a.min(ring_y(q, vec3(0.0, y, 0.075), 0.115, 0.028)));
    let lip = ring_y(q, vec3(0.0, 0.86, 0.10), 0.090, 0.040);
    let shot = ball(q, vec3(0.0, 0.88, 0.10), 0.080);
    let m = vec3(q.x.abs(), q.y, q.z);
    let ear = cone(m, vec3(0.26, -0.10, 0.18), vec3(0.42, -0.42, 0.46), 0.075, 0.018);
    best(&[(base, 2), (orb, 3), (cap, 1), (barrel, 1), (hoops, 2), (lip, 2), (shot, 4), (ear, 2)])
}
fn cannon_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.03 && q.y < 0.2 { g(0xff7a4a, 0.6) } else { p(0x6b51a0) }
        }
        2 => p(0xd79a3a),
        3 => g(0xff5a6a, 0.35),
        _ => g(0xffb070, 1.0),
    }
}

// --- 8. Gunboat -----------------------------------------------------------------------------------
fn gunboat(q: Vec3) -> (f32, u8) {
    let (d, m) = gunboat_full(q * BOAT);
    (d / BOAT, m)
}
/// The hull is drawn a little longer than the unit ball,
/// then shrunk to fit.
const BOAT: f32 = 1.12;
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
        a.min(ell(m, vec3(w + 0.015, y, 0.045), vec3(0.030, 0.080, 0.080)))
    });
    let seat = cyl_z(q, vec3(0.0, 0.34, 0.06), 0.15, 0.05, 0.02);
    best(&[(deck, 1), (prow, 2), (stern, 2), (cabin, 3), (roof, 4), (mast, 2), (lamp, 5), (trim, 2), (shields, 6), (seat, 2)])
}
fn gunboat_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let q = q * BOAT;
    match m {
        1 => {
            if q.z < -0.035 {
                p(0x33204a)
            } else if n.z > 0.6 {
                if (q.x * 16.0).rem_euclid(1.0) < 0.12 { p(0x5a3a38) } else { p(0x94664e) }
            } else if line(q.z, 0.014) {
                g(0xff6aa0, 0.5)
            } else {
                p(0x4e3068)
            }
        }
        2 => p(0xd99c3c),
        3 => {
            if n.z < 0.5 && line((q.y * 7.0).rem_euclid(1.0) - 0.5, 0.18) && line(q.z - 0.12, 0.05) { g(0xffc070, 0.9) } else { p(0x6a4a7c) }
        }
        4 => p(0xb8354a),
        5 => g(0xff86c0, 1.0),
        _ => {
            if n.x.abs() > 0.93 { p(0xe9b14a) } else { p(0xb8354a) }
        }
    }
}

// --- 9. Mine ----------------------------------------------------------------------------------------
fn mine(q: Vec3) -> (f32, u8) {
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
    best(&[(core.max(-slot), 1), (ball(q, Vec3::ZERO, 0.41), 2), (spike, 3), (tip, 2), (knob, 2), (r, 3)])
}
fn mine_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => p(0x3b2c5c),
        2 => g(0xff4f8e, 1.0),
        _ => {
            if vec2(q.x, q.y).length() > 0.62 && (q.y.atan2(q.x) * 6.0).sin() > 0.55 { g(0xff8ab8, 0.6) } else { p(0xcf9038) }
        }
    }
}

// --- 10. Tower crystal -------------------------------------------------------------------------------
fn crystal(q: Vec3) -> (f32, u8) {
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
        acc.min(octa(q, vec3(a.cos() * 0.62, a.sin() * 0.62, 0.10), vec3(0.085, 0.085, 0.19)))
    });
    best(&[(c, 1), (core, 2), (halo, 3), (bits, 2)])
}
fn crystal_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let f = (n.x * 0.6 + n.y * 0.3 + n.z * 0.5).clamp(0.0, 1.0);
            let inner = (1.0 - vec2(q.x, q.y).length() * 2.2).clamp(0.0, 1.0);
            Paint { alb: hex(0xc02a86).lerp(hex(0xffb8ea), f * 0.75), glow: 0.35 + 0.35 * inner }
        }
        2 => g(0xffd0f2, 1.0),
        _ => p(0xe0a340),
    }
}

// --- 11 and 12. Broken stone and coins -----------------------------------------------------------------
fn rock(q: Vec3) -> (f32, u8) {
    let mut d = bx(q, Vec3::ZERO, vec3(0.52, 0.42, 0.36), 0.04);
    for (nx, off) in [(vec3(0.6, 0.5, 0.62), 0.48), (vec3(-0.7, 0.3, 0.65), 0.50), (vec3(0.2, -0.8, 0.56), 0.42), (vec3(-0.4, -0.5, -0.77), 0.40), (vec3(0.75, -0.2, -0.63), 0.46)] {
        d = d.max(q.dot(nx.normalize()) - off);
    }
    (d + (noise3(q * 5.0) - 0.5) * 0.06, 1)
}
fn rock_paint(_: u8, q: Vec3, n: Vec3) -> Paint {
    if (q.z * 2.1 + 0.4).rem_euclid(1.0) < 0.10 && n.z.abs() < 0.7 {
        g(0xffa050, 0.6)
    } else {
        Paint { alb: hex(0x6f5a96).lerp(hex(0x9a86bc), noise3(q * 7.0)), glow: 0.0 }
    }
}
fn coin(q: Vec3) -> (f32, u8) {
    // Stands upright, facing forward.
    let disc = cyl_y(q, Vec3::ZERO, 0.78, 0.115, 0.04);
    let rim = ring_y(q, Vec3::ZERO, 0.74, 0.115);
    let hole = bx(vec3(q.x * 0.707 + q.z * 0.707, q.y, q.z * 0.707 - q.x * 0.707), Vec3::ZERO, vec3(0.19, 0.5, 0.19), 0.02);
    best(&[(disc.min(rim).max(-hole), 1)])
}
fn coin_paint(_: u8, q: Vec3, n: Vec3) -> Paint {
    let r = vec2(q.x, q.z).length();
    let a = q.z.atan2(q.x);
    if n.y.abs() > 0.8 && (0.36..0.56).contains(&r) && (a * 8.0).sin() > 0.35 { g(0xfff0a0, 0.5) } else { g(0xf5b93a, 0.28) }
}

// --- 13. Prism: an eye in a ring, on top of an obelisk -------------------------------------------------
fn prism(q: Vec3) -> (f32, u8) {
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
    best(&[(ball_, 1), (lens, 2), (lid, 3), (hoop, 4), (hoop2, 5), (spoke, 4), (horn, 4), (gem, 5)])
}
fn prism_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let a = q.z.atan2(q.x);
            if (a * 9.0).sin().abs() < 0.18 && q.y > 0.0 { g(0xffd98a, 0.35) } else { p(0x2c1f4a) }
        }
        2 => {
            let r = vec2(q.x, q.z).length();
            if r < 0.075 { p(0x241433) } else if r < 0.17 { g(0xfff3c4, 1.0) } else { g(0xffb63e, 0.85) }
        }
        3 => p(0x7a5bb0),
        4 => {
            let a = q.z.atan2(q.x);
            if vec2(q.x, q.z).length() > 0.6 && ((a / std::f32::consts::TAU * 24.0).rem_euclid(1.0) - 0.5).abs() < 0.10 { p(0x6a4720) } else if n.y < -0.5 { p(0xa87830) } else { p(0xe0a340) }
        }
        _ => g(0xffd27a, 0.95),
    }
}

// --- 14. Golem: a walking giant with a mortar on its back ------------------------------------------------
fn golem(q: Vec3) -> (f32, u8) {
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
    let pot = pot.max(-(hollow - 0.0).min(0.2)).max(if along > 0.36 { 0.135 - r } else { -1.0 });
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
    best(&[(leg, 1), (knee, 3), (hip, 2), (chest, 1), (shoulder, 2), (arm, 1), (fist, 2), (band, 3), (head, 2), (brow, 3), (eye, 5), (core, 5), (ring_, 3), (pot, 4), (lip, 3), (melt, 5)])
}
fn golem_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let grain = noise3(q * 9.0);
    match m {
        1 => {
            // Cracks with fire inside.
            let c = (noise3(q * 5.0 + vec3(3.1, 7.7, 1.3)) - 0.5).abs();
            if c < 0.022 && n.z < 0.9 { g(0xff7a2c, 0.75) } else { Paint { alb: hex(0x4d4168).lerp(hex(0x7b6d98), grain), glow: 0.0 } }
        }
        2 => Paint { alb: hex(0x3a3052).lerp(hex(0x635580), grain), glow: 0.0 },
        3 => p(0xc98a35),
        4 => {
            if (q.z * 11.0 + q.y * 4.0).rem_euclid(1.0) < 0.16 { p(0xc98a35) } else { p(0x2e2744) }
        }
        _ => g(0xffa040, 1.0),
    }
}

// --- 15. Manta: a great ray that drops seekers ------------------------------------------------------------
const M_WING: Wing = Wing { root: 0.0, tip: 0.97, front: (0.50, 0.02), back: (-0.46, -0.20), z: (0.0, 0.12), thick: (0.125, 0.012), bow: 0.13, round: 0.10 };
fn manta(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = ell(q, vec3(0.0, 0.06, 0.02), vec3(0.24, 0.52, 0.155));
    let scoop = cone(m, vec3(0.13, 0.46, 0.0), vec3(0.19, 0.76, -0.03), 0.075, 0.030);
    let mouth = ell(q, vec3(0.0, 0.52, -0.01), vec3(0.120, 0.060, 0.045));
    let tail = cone(q, vec3(0.0, -0.40, 0.02), vec3(0.0, -0.97, 0.07), 0.055, 0.010);
    let sting = octa(q, vec3(0.0, -0.93, 0.07), vec3(0.028, 0.070, 0.028));
    let fin = cone(m, vec3(0.09, -0.40, 0.04), vec3(0.20, -0.64, 0.17), 0.040, 0.010);
    let pod = ell(m, vec3(0.42, 0.06, -0.10), vec3(0.085, 0.20, 0.085));
    let egg = ball(m, vec3(0.42, 0.215, -0.10), 0.058);
    let spine = (0..5).fold(9.0f32, |a, i| a.min(ell(q, vec3(0.0, 0.30 - i as f32 * 0.17, 0.165 - (i as f32 - 1.0).abs() * 0.014), vec3(0.040, 0.066, 0.046))));
    best(&[(su(body, M_WING.d(m), 0.07), 1), (scoop, 2), (mouth, 3), (tail, 2), (sting, 3), (fin, 2), (pod, 4), (egg, 3), (spine, 3)])
}
fn manta_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            let (s, c) = M_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // Rows of lights that follow the edge of the wing, and a pale rim.
            let row = [(0.30f32, 0.62f32, 0.040f32), (0.46, 0.60, 0.034), (0.61, 0.57, 0.028), (0.74, 0.53, 0.022), (0.85, 0.48, 0.016)];
            let spot = row.iter().any(|&(a, b, r)| vec2((s - a) * 0.97, (c - b) * 0.55).length() < r);
            if n.z > 0.0 && spot {
                g(0xc8ff5a, 0.9)
            } else if c > 0.92 {
                p(0x7fc9b8)
            } else if n.z < -0.2 {
                p(0x8fb8b4)
            } else if ((s * 7.0 + c * 2.2).rem_euclid(1.0)) < 0.09 && s > 0.2 {
                p(0x173a52)
            } else {
                Paint { alb: hex(0x12304a).lerp(hex(0x2a7384), (s * 0.9).clamp(0.0, 1.0)), glow: 0.0 }
            }
        }
        2 => p(0x1d4a60),
        3 => g(0xc8ff5a, 1.0),
        _ => {
            if (q.y * 14.0).rem_euclid(1.0) < 0.2 { p(0xd79a3a) } else { p(0x24566c) }
        }
    }
}

// --- 16. Seeker ----------------------------------------------------------------------------------------------
fn seeker(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = cone(q, vec3(0.0, 0.34, 0.0), vec3(0.0, -0.50, 0.0), 0.34, 0.12);
    let eye = ball(q, vec3(0.0, 0.46, 0.0), 0.29);
    let hoop = ring_y(q, vec3(0.0, 0.22, 0.0), 0.36, 0.055);
    let fin = cone(m, vec3(0.16, -0.20, 0.0), vec3(0.62, -0.72, 0.0), 0.100, 0.030).min(cone(q, vec3(0.0, -0.20, 0.10), vec3(0.0, -0.74, 0.55), 0.090, 0.030));
    let fire = ball(q, vec3(0.0, -0.62, 0.0), 0.13);
    best(&[(body, 1), (eye, 2), (hoop, 3), (fin, 4), (fire, 2)])
}
fn seeker_paint(m: u8, q: Vec3, _n: Vec3) -> Paint {
    match m {
        1 => p(0x1d4a60),
        2 => {
            if q.y > 0.60 && vec2(q.x, q.z).length() < 0.11 { p(0x16261c) } else { g(0xd2ff66, 1.0) }
        }
        3 => p(0xd79a3a),
        _ => p(0x2f7f88),
    }
}

pub fn all() -> Vec<Model> {
    use Views::*;
    let m = |name, shape, paint, views| Model { name, shape, paint, views };
    vec![
        m("kestrel", kestrel, kestrel_paint, Chase { cols: 9, rows: 7 }),
        m("tempest", tempest, tempest_paint, Chase { cols: 9, rows: 7 }),
        m("cinder", cinder, cinder_paint, Chase { cols: 9, rows: 7 }),
        m("anvil", anvil, anvil_paint, Chase { cols: 9, rows: 7 }),
        m("longbow", longbow, longbow_paint, Chase { cols: 9, rows: 7 }),
        m("scythe", scythe, scythe_paint, Chase { cols: 9, rows: 7 }),
        m("broadside", broadside, broadside_paint, Chase { cols: 9, rows: 7 }),
        m("falcon", falcon, falcon_paint, Chase { cols: 9, rows: 7 }),
        m("wraith", wraith, wraith_paint, Half { cols: 7, rows: 13 }),
        m("scarab", scarab, scarab_paint, Half { cols: 7, rows: 13 }),
        m("crawler", crawler, crawler_paint, Half { cols: 7, rows: 13 }),
        m("cannon", cannon, cannon_paint, Half { cols: 7, rows: 13 }),
        m("gunboat", gunboat, gunboat_paint, Half { cols: 7, rows: 13 }),
        m("mine", mine, mine_paint, Above { n: 7 }),
        m("crystal", crystal, crystal_paint, Above { n: 7 }),
        m("rock", rock, rock_paint, Above { n: 6 }),
        m("coin", coin, coin_paint, Above { n: 8 }),
        m("prism", prism, prism_paint, Half { cols: 7, rows: 13 }),
        m("golem", golem, golem_paint, Half { cols: 7, rows: 13 }),
        m("manta", manta, manta_paint, Half { cols: 7, rows: 13 }),
        m("seeker", seeker, seeker_paint, Half { cols: 4, rows: 7 }),
        // Your planes again, for the enemy: these also come at you nose first.
        m("rival_tempest", tempest, tempest_paint, Half { cols: 7, rows: 13 }),
        m("rival_cinder", cinder, cinder_paint, Half { cols: 7, rows: 13 }),
        m("rival_longbow", longbow, longbow_paint, Half { cols: 7, rows: 13 }),
        m("rival_scythe", scythe, scythe_paint, Half { cols: 7, rows: 13 }),
        m("rival_broadside", broadside, broadside_paint, Half { cols: 7, rows: 13 }),
        m("rival_falcon", falcon, falcon_paint, Half { cols: 7, rows: 13 }),
        m("missile", missile, missile_paint, Half { cols: 4, rows: 7 }),
        m("blade", blade, blade_paint, Above { n: 9 }),
    ]
}

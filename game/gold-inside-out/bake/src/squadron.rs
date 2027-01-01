//! The other five of your planes,
//! a swinging blade and a missile.
use crate::models::{Paint, best, g, hex, line, p};
use crate::sdf::*;
use glam::{Vec3, vec2, vec3};

// --- Anvil: a steel bomber, four engines, yellow stripes ----------------------------------------
const A_WING: Wing = Wing { root: 0.10, tip: 0.96, front: (0.36, 0.20), back: (-0.10, -0.06), z: (0.07, 0.10), thick: (0.062, 0.026), bow: 0.0, round: 0.10 };
const A_TAIL: Wing = Wing { root: 0.04, tip: 0.46, front: (-0.58, -0.66), back: (-0.82, -0.82), z: (0.05, 0.07), thick: (0.030, 0.014), bow: 0.0, round: 0.16 };
const A_ENG: [(f32, f32); 2] = [(0.33, 0.37), (0.62, 0.31)];
pub fn anvil(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(cone(q, vec3(0.0, 0.62, -0.02), vec3(0.0, -0.10, -0.02), 0.150, 0.165), cone(q, vec3(0.0, -0.10, -0.01), vec3(0.0, -0.84, 0.05), 0.160, 0.055), 0.10);
    let nose = ball(q, vec3(0.0, 0.68, -0.015), 0.142);
    let cage = (0..2).fold(ring_y(q, vec3(0.0, 0.72, -0.015), 0.135, 0.012), |a, i| a.min(ring_y(q, vec3(0.0, 0.79 - i as f32 * 0.02, -0.015), 0.085, 0.009)));
    let can = ell(q, vec3(0.0, 0.46, 0.125), vec3(0.085, 0.160, 0.080));
    // Doors along the belly, over bombs that look out.
    let belly = bx(m, vec3(0.085, 0.08, -0.155), vec3(0.030, 0.34, 0.045), 0.012);
    let bombs = (0..3).fold(9.0f32, |a, i| a.min(ell(q, vec3(0.0, 0.30 - i as f32 * 0.22, -0.185), vec3(0.052, 0.095, 0.052))));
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
    best(&[(body, 1), (A_WING.d(m), 2), (A_TAIL.d(m), 2), (nose, 4), (cage, 5), (can, 4), (belly, 6), (bombs, 8), (eng, 3), (hub, 5), (out, 7), (fin, 9)])
}
pub fn anvil_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    let stripe = |t: f32| if t.rem_euclid(1.0) < 0.5 { p(0xf2c230) } else { p(0x23262e) };
    match m {
        1 => {
            if line(q.y - 0.24, 0.007) || line(q.y + 0.20, 0.007) || line(q.y + 0.48, 0.006) {
                p(0x3b4552)
            } else if (-0.40..-0.30).contains(&q.y) {
                p(0xf2c230)
            } else if n.z < -0.2 {
                p(0xa7b4be)
            } else {
                p(0x5680a2)
            }
        }
        2 => {
            if q.y < -0.5 {
                return if q.y < -0.78 { p(0x3b4552) } else { p(0x6f97b6) };
            }
            let (s, c) = A_WING.uv(vec3(q.x.abs(), q.y, q.z));
            if s > 0.80 && s < 0.93 {
                stripe(s * 18.0 + c * 1.6)
            } else if c < 0.20 {
                if (s * 10.0).fract() < 0.05 { p(0x3b4552) } else { p(0x456a88) }
            } else if c > 0.90 {
                p(0xcfd8dd)
            } else if (s * 7.0).fract() < 0.030 || line(c - 0.20, 0.018) {
                p(0x34546e)
            } else {
                Paint { alb: hex(0x5a86a9).lerp(hex(0x86b0cc), c), glow: 0.0 }
            }
        }
        3 => {
            if (q.y - 0.20).abs() < 0.035 { p(0xf2c230) } else { p(0x34546e) }
        }
        4 => Paint { alb: hex(0x123a48).lerp(hex(0x8fe0dc), ((q.z - 0.02) * 5.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => p(0xc8923e),
        6 => stripe(q.y * 9.0),
        8 => {
            if q.y.rem_euclid(0.22) < 0.05 { p(0xf2c230) } else { p(0x2b3a36) }
        }
        9 => {
            if q.z > 0.16 { p(0xf2c230) } else { p(0x4b7494) }
        }
        _ => g(0xffd58a, 1.0),
    }
}

// --- Longbow: ivory and azure, a plane built around one long gun ---------------------------------
const L_WING: Wing = Wing { root: 0.05, tip: 0.90, front: (0.02, -0.46), back: (-0.24, -0.62), z: (0.0, 0.05), thick: (0.040, 0.014), bow: 0.17, round: 0.10 };
const L_CAN: Wing = Wing { root: 0.05, tip: 0.33, front: (0.44, 0.32), back: (0.30, 0.25), z: (0.02, 0.06), thick: (0.022, 0.010), bow: 0.02, round: 0.20 };
pub fn longbow(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, -0.18, 0.0), vec3(0.120, 0.72, 0.125)), ell(q, vec3(0.0, 0.18, 0.02), vec3(0.085, 0.42, 0.090)), 0.10);
    // The barrel runs under the whole plane and far out in front.
    let gun = cone(q, vec3(0.0, 0.92, -0.065), vec3(0.0, -0.30, -0.075), 0.036, 0.058);
    let brake = cyl_y(q, vec3(0.0, 0.915, -0.065), 0.058, 0.055, 0.012);
    let bands = [0.62f32, 0.44, 0.26].iter().fold(9.0f32, |a, &y| a.min(ring_y(q, vec3(0.0, y, -0.067), 0.046, 0.014)));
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
    best(&[(body, 1), (L_WING.d(m), 2), (L_CAN.d(m), 3), (gun, 5), (brake, 6), (bands, 6), (bore, 8), (can, 4), (string, 6), (tip, 9), (fin, 3), (eng, 5), (fire, 7)])
}
pub fn longbow_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.x.abs() < 0.018 && n.z > 0.2 || line(q.y + 0.42, 0.012) {
                p(0x2f8fd8)
            } else if n.z < -0.2 {
                p(0xc3cfd6)
            } else {
                p(0xf1f0e6)
            }
        }
        2 => {
            let (s, c) = L_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // Feathers of an arrow towards the tips.
            if c > 0.86 {
                p(0xd8a848)
            } else if s > 0.52 && ((s * 13.0 + c * 1.4).rem_euclid(1.0)) < 0.48 {
                p(0x1f6fc0)
            } else if s > 0.52 {
                p(0x54b4ee)
            } else if line(s - 0.50, 0.010) || c < 0.10 {
                p(0x7d98ab)
            } else {
                p(0xf1f0e6)
            }
        }
        3 => {
            if q.z > 0.26 || q.x.abs() > 0.27 { p(0xd8a848) } else { p(0x2f8fd8) }
        }
        4 => Paint { alb: hex(0x0c3050).lerp(hex(0x7ad0f0), ((q.z - 0.09) * 7.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => p(0x45566a),
        6 => p(0xd8a848),
        8 => p(0x10141c),
        9 => g(0x7fe0ff, 0.6),
        _ => g(0xbdeeff, 1.0),
    }
}

// --- Scythe: dark steel and silver, wings like a crescent moon, a folded arm on its back ---------------
const S_WING: Wing = Wing { root: 0.05, tip: 0.84, front: (0.30, 0.58), back: (-0.30, 0.30), z: (0.02, 0.07), thick: (0.050, 0.012), bow: -0.13, round: 0.06 };
const S_TAIL: Wing = Wing { root: 0.05, tip: 0.40, front: (-0.42, -0.80), back: (-0.66, -0.92), z: (0.02, 0.10), thick: (0.026, 0.010), bow: 0.03, round: 0.10 };
pub fn scythe(q: Vec3) -> (f32, u8) {
    let m = vec3(q.x.abs(), q.y, q.z);
    let body = su(ell(q, vec3(0.0, 0.10, 0.0), vec3(0.130, 0.66, 0.105)), ell(q, vec3(0.0, -0.46, 0.01), vec3(0.095, 0.42, 0.085)), 0.10);
    let beak = cone(q, vec3(0.0, 0.66, -0.01), vec3(0.0, 0.94, -0.05), 0.055, 0.010);
    let can = ell(q, vec3(0.0, 0.36, 0.085), vec3(0.070, 0.20, 0.066));
    // A turning ring on the back, and the root of the arm.
    let ring = ring_z(q, vec3(0.0, -0.04, 0.125), 0.105, 0.026);
    let post = cyl_z(q, vec3(0.0, -0.04, 0.12), 0.058, 0.075, 0.02);
    let eye = ball(q, vec3(0.0, -0.04, 0.185), 0.036);
    let ribs = (0..3).fold(9.0f32, |a, i| a.min(ell(q, vec3(0.0, -0.26 - i as f32 * 0.13, 0.085 - i as f32 * 0.008), vec3(0.030, 0.052, 0.042))));
    let eng = cyl_y(m, vec3(0.115, -0.62, 0.0), 0.054, 0.120, 0.025);
    let fire = ball(m, vec3(0.115, -0.735, 0.0), 0.042);
    best(&[(body, 1), (S_WING.d(m), 2), (S_TAIL.d(m), 3), (beak, 5), (can, 4), (ring, 5), (post, 6), (eye, 7), (ribs, 5), (eng, 6), (fire, 7)])
}
pub fn scythe_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y - 0.18, 0.010) || line(q.y + 0.30, 0.008) {
                p(0xc9ced8)
            } else if n.z < -0.2 {
                p(0x1d2130)
            } else {
                p(0x3a4260)
            }
        }
        2 => {
            let (s, c) = S_WING.uv(vec3(q.x.abs(), q.y, q.z));
            // A bright cutting edge in front, a thin glowing line behind it.
            if c > 0.80 {
                p(0xdfe4ea)
            } else if n.z > 0.0 && line(c - 0.70, 0.030) && s > 0.08 {
                g(0xff6ad0, 0.8)
            } else if c < 0.10 {
                p(0x191c29)
            } else if (s * 5.0 + c * 0.7).rem_euclid(1.0) < 0.05 {
                p(0x1f2333)
            } else {
                Paint { alb: hex(0x2f3650).lerp(hex(0x566189), s), glow: 0.0 }
            }
        }
        3 => {
            if q.x.abs() > 0.33 { p(0xdfe4ea) } else { p(0x3f4768) }
        }
        4 => Paint { alb: hex(0x2a0d3a).lerp(hex(0xff9fe0), ((q.z - 0.09) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => p(0xc9ced8),
        6 => p(0x7a2f66),
        _ => g(0xff9ae4, 1.0),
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
    best(&[(arm, 1), (fore, 1), (knee, 2), (root, 2), (grip, 2), (steel, 3)])
}
pub fn blade_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            if (q.x * 9.0).rem_euclid(1.0) < 0.22 { p(0xc9ced8) } else { p(0x59616e) }
        }
        2 => p(0xb8397f),
        _ => {
            let outer = 0.74 - vec2(q.x - 0.24, q.y + 0.62).length();
            if outer < 0.030 { g(0xffd6f4, 0.9) } else if outer < 0.050 { g(0xff6ad0, 0.8) } else { p(0xd5dbe3) }
        }
    }
}

// --- Broadside: a wooden gunship with rows of brass guns on both sides ---------------------------
const B_WING: Wing = Wing { root: 0.12, tip: 0.95, front: (0.16, 0.10), back: (-0.20, -0.14), z: (0.17, 0.20), thick: (0.040, 0.020), bow: 0.02, round: 0.26 };
const B_TAIL: Wing = Wing { root: 0.05, tip: 0.40, front: (-0.62, -0.72), back: (-0.86, -0.88), z: (0.12, 0.15), thick: (0.024, 0.012), bow: 0.0, round: 0.30 };
const B_GUNS: [f32; 4] = [0.44, 0.27, -0.30, -0.46];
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
    best(&[(hull, 1), (deck, 2), (rail, 5), (cabin, 4), (beak, 5), (gun, 6), (mouth, 5), (port, 8), (B_WING.d(m), 3), (B_TAIL.d(m), 3), (fan, 5), (hub, 6), (fire, 7), (fin, 9)])
}
pub fn broadside_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            // Planks, and a pale band along the gun ports.
            if q.z < 0.055 && q.z > -0.050 {
                p(0xefdcae)
            } else if (q.z * 22.0).rem_euclid(1.0) < 0.16 {
                p(0x54270f)
            } else {
                Paint { alb: hex(0x7a3d1a).lerp(hex(0x96562a), (q.y * 5.0).sin() * 0.5 + 0.5), glow: 0.0 }
            }
        }
        2 => {
            if (q.x * 20.0).rem_euclid(1.0) < 0.15 { p(0x8a5c30) } else { p(0xc08c50) }
        }
        3 => {
            let w = if q.y < -0.5 { &B_TAIL } else { &B_WING };
            let (s, c) = w.uv(vec3(q.x.abs(), q.y, q.z));
            // Sail cloth on ribs.
            if c > 0.90 || s > 0.94 {
                p(0xd29a3c)
            } else if (0.66..0.80).contains(&s) {
                p(0x1f8a86)
            } else if (s * 9.0).fract() < 0.07 {
                p(0xb49a70)
            } else {
                Paint { alb: hex(0xe6d3a6).lerp(hex(0xf8edcb), c), glow: 0.0 }
            }
        }
        4 => Paint { alb: hex(0x103c3c).lerp(hex(0x8ff0dc), ((q.z - 0.14) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => p(0xd29a3c),
        6 => p(0x3c4148),
        8 => p(0x1f8a86),
        9 => {
            if q.z > 0.30 { p(0xd29a3c) } else { p(0x1f8a86) }
        }
        _ => g(0xffe2a0, 1.0),
    }
}

// --- Falcon: emerald and white, a folded raptor with missiles under its wings ---------------------
const F_WING: Wing = Wing { root: 0.05, tip: 0.86, front: (0.34, -0.44), back: (-0.46, -0.72), z: (0.02, 0.0), thick: (0.046, 0.014), bow: 0.05, round: 0.05 };
const F_TAIL: Wing = Wing { root: 0.04, tip: 0.40, front: (-0.60, -0.84), back: (-0.84, -0.95), z: (0.01, 0.02), thick: (0.024, 0.010), bow: 0.0, round: 0.06 };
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
    best(&[(body, 1), (F_WING.d(m), 2), (F_TAIL.d(m), 2), (beak, 3), (eyes, 8), (can, 4), (rocket, 5), (head, 6), (rack, 9), (fin, 3), (eng, 9), (fire, 7)])
}
pub fn falcon_paint(m: u8, q: Vec3, n: Vec3) -> Paint {
    match m {
        1 => {
            if q.y > 0.52 {
                p(0xf4f1e2)
            } else if n.z < -0.2 {
                // Speckled below, like the bird.
                if ((q.y * 11.0).rem_euclid(1.0) < 0.35) ^ ((q.x * 14.0).rem_euclid(1.0) < 0.5) { p(0xb9c9a8) } else { p(0xf4f1e2) }
            } else if (q.y * 7.0 + q.x.abs() * 6.0).rem_euclid(1.0) < 0.10 {
                p(0x0c5a40)
            } else {
                p(0x159a68)
            }
        }
        2 => {
            let (s, c) = if q.y < -0.62 && q.x.abs() < 0.42 { F_TAIL.uv(vec3(q.x.abs(), q.y, q.z)) } else { F_WING.uv(vec3(q.x.abs(), q.y, q.z)) };
            // Long feathers along the back edge, small ones before them.
            if c > 0.93 {
                p(0xe9b14a)
            } else if n.z < -0.2 {
                p(0xe6e6d2)
            } else if c < 0.34 {
                if (s * 11.0).fract() < 0.12 { p(0x0c5a40) } else if c < 0.08 { p(0xf4f1e2) } else { p(0x24b981) }
            } else if c < 0.40 {
                p(0xf4f1e2)
            } else if ((s * 15.0).fract() - 0.5).abs() * 0.24 + (c * 6.0).fract() * 0.20 < 0.045 {
                p(0x0c5a40)
            } else {
                Paint { alb: hex(0x0f7f56).lerp(hex(0x1ea873), c), glow: 0.0 }
            }
        }
        3 => p(0xe9b14a),
        4 => Paint { alb: hex(0x3a2408).lerp(hex(0xffd070), ((q.z - 0.09) * 8.0).clamp(0.0, 1.0) * 0.8), glow: 0.0 },
        5 => p(0xf0efe8),
        6 => p(0xe0452f),
        8 => g(0xffd24a, 0.8),
        9 => p(0x4b5660),
        _ => g(0xc4ffe4, 1.0),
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
        (d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - 0.006) * 0.75
    };
    let up = vec3(q.z.abs(), q.y, q.x);
    let fins = plate(m, -0.62, 0.34, 0.30).min(plate(up, -0.62, 0.34, 0.30)).min(plate(m, 0.16, 0.18, 0.17)).min(plate(up, 0.16, 0.18, 0.17));
    let fire = ball(q, vec3(0.0, -0.74, 0.0), 0.100);
    best(&[(body, 1), (head, 2), (band, 3), (fins, 4), (fire, 7)])
}
pub fn missile_paint(m: u8, q: Vec3, _: Vec3) -> Paint {
    match m {
        1 => {
            if line(q.y + 0.10, 0.05) { p(0x159a68) } else { p(0xf0efe8) }
        }
        2 => p(0xe0452f),
        3 => p(0xe9b14a),
        4 => p(0x9aa6ae),
        _ => g(0xfff0c0, 1.0),
    }
}

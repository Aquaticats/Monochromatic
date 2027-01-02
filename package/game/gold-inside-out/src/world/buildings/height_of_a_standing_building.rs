//! The height of a standing building at a point.
//!
//! What:
//!     `height_of_a_standing_building.rs` holds the signed-distance helpers `inside`,
//!     `sd_box` and `sd_oct`,
//!     and `profile`,
//!     which gives the height of a standing building above its base at a point in its own axes.
//! Why:
//!     The terrain and the scars call `profile` to stamp each building into the height map,
//!     so every building is a formula over its kind,
//!     size and place rather than a model.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function inside(signedDistance: number): number;
//! function sdBox(p: Vec2, halfExtent: Vec2): number;
//! function sdOct(p: Vec2, r: number): number;
//! function profile(site: Site, p: Vec2): number;
//! ```

/// What:
///     `use super::*;` brings the parent `src/world/buildings.rs` names this part uses:
///     `Site`,
///     `Kind`,
///     `Vec2` with `vec2`,
///     `Same`,
///     and the noise helpers `lerp`,
///     `noise`,
///     `rand2` and `smoothstep`.
/// Why:
///     `profile` reads a site's kind,
///     size,
///     height and place,
///     does its vector arithmetic with `Vec2` and `vec2`,
///     takes sines and cosines through `Same`,
///     and shapes roofs with the noise and interpolation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Site } from './index';
/// import { Vec2, vec2 } from 'math';
/// import '../maths';
/// import { lerp, noise, rand2, smoothstep } from '../noise';
/// ```
use super::*;

/// 1 inside,
/// 0 outside,
/// with an edge about one map cell wide so walls stay smooth.
#[inline]
fn inside(sd: f32) -> f32 {
    return (0.5 - sd / 0.32).clamp(0.0, 1.0)
}

#[inline]
/// What:
///     `sd_box` returns the signed distance from point `p` to an axis-aligned box
///     centred at the origin with half extents `b`:
///     negative inside the box and positive outside.
///     It measures the length of the part of `p` outside the box plus the deepest amount `p` lies inside it.
///     The siblings a reader might expect are `sd_oct` for an octagon and a plain circle length for a round part.
/// Why:
///     Most parts of a building are boxes,
///     and one signed distance lets `put` raise every box with the same soft edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sdBox(p: Vec2, b: Vec2): number {
///   const d = p.abs().sub(b);
///   return Math.hypot(Math.max(d.x, 0), Math.max(d.y, 0)) + Math.min(Math.max(d.x, d.y), 0);
/// }
/// ```
fn sd_box(p: Vec2, b: Vec2) -> f32 {
    let d = p.abs() - b;
    return d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
}

/// What:
///     `sd_oct` returns the signed distance from point `p` to a regular octagon centred at the origin
///     with inradius `r`:
///     negative inside and positive outside.
///     It folds the point into one quarter,
///     takes the larger of its coordinates and its diagonal sum divided by the square root of two,
///     and subtracts `r`.
///     The sibling a reader might expect is `sd_box` for a rectangle and a plain length for a circle.
/// Why:
///     The dome,
///     the mine works and the pad's base are octagonal,
///     and one signed distance lets them use the same soft edge as the boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sdOct(p: Vec2, r: number): number {
///   const q = p.abs();
///   return Math.max(q.x, q.y, (q.x + q.y) / Math.SQRT2) - r;
/// }
/// ```
#[inline]
fn sd_oct(p: Vec2, r: f32) -> f32 {
    let q = p.abs();
    return (q.x.max(q.y)).max((q.x + q.y) * std::f32::consts::FRAC_1_SQRT_2) - r
}

/// Height above the base at a point given in the building's own axes.
/// Zero means bare ground.
pub fn profile(s: &Site, p: Vec2) -> f32 {
    let (r, t) = (s.r, s.tall);
    let d = p.length();
    let mut h: f32 = 0.0;
    // Raise the surface to `top` wherever the signed distance is negative.
    let mut put = |sd: f32, top: f32| {
        let k = inside(sd);
        if k > 0.0 {
            h = h.max(lerp(h, top, k));
        }
    };
    match s.kind {
        Kind::Spire => {
            let a = p.y.arctan2(p.x);
            // Eight buttresses run up the sides.
            let fin = ((a * 4.0).cosine().abs() - 0.86).max(0.0) * 4.0;
            put(d - r * (1.0 + 0.10 * fin.min(0.5) * 2.0), t * 0.07);
            for (i, (rr, hh)) in [(0.90, 0.30), (0.72, 0.55), (0.54, 0.76), (0.37, 0.92)].into_iter().enumerate() {
                let rad = r * rr;
                // Walls lean in a little, so light catches them.
                let lean = 0.045 * r;
                let lo = if i == 0 { t * 0.07 } else { t * [0.30, 0.30, 0.55, 0.76][i] };
                let hi = t * hh;
                let w = ((rad + lean - d) / lean).clamp(0.0, 1.0);
                if d < rad + lean {
                    put(d - rad - lean, lerp(lo + (hi - lo) * 0.0, hi, w));
                }
                // A parapet around each terrace, with gaps like teeth.
                let teeth = if ((a * (14.0 - 2.0 * i as f32)).sine()) > -0.25 { 0.024 } else { 0.008 };
                put((d - (rad - 0.45)).abs() - 0.45, hi + t * teeth);
                put(d - rad * (1.0 + 0.07 * fin.min(0.5) * 2.0), lerp(lo, hi, 0.72));
            }
            // The bowl that holds the crystal: three claws.
            let claw = (a * 1.5).cosine().abs();
            if claw > 0.80 {
                put((d - r * 0.27).abs() - r * 0.07, t);
            }
        }
        Kind::Ziggurat => {
            let q = p.abs().max_element();
            for (i, hh) in [0.17, 0.35, 0.52, 0.68].into_iter().enumerate() {
                let w = r * (1.0 - 0.19 * i as f32);
                put(sd_box(p, vec2(w, w)), t * hh);
                // Thin lip around each terrace.
                put((q - (w - 0.4)).abs() - 0.4, t * hh + 0.55);
            }
            // Stairs up the side that faces the camera.
            let along = (-p.y - r * 0.40) / (r * 0.72);
            if (0.0..=1.0).contains(&along) {
                let step = ((1.0 - along) * 14.0).ceil() / 14.0;
                put(p.x.abs() - r * 0.17, t * 0.68 * step);
                put((p.x.abs() - r * 0.20).abs() - 0.45, t * 0.68 * (1.0 - along) + 1.0);
            }
            // The shrine on top and four corner pylons.
            put(sd_box(p, Vec2::splat(r * 0.30)), t * 0.90);
            put(sd_box(p, Vec2::splat(r * 0.20)), t);
            put(sd_box(p.abs() - Vec2::splat(r * 0.92), Vec2::splat(r * 0.10)), t * 0.42);
            put(sd_box(p.abs() - Vec2::splat(r * 0.92), Vec2::splat(r * 0.055)), t * 0.50);
        }
        Kind::Obelisk => {
            let q = p.abs().max_element();
            put(sd_box(p, Vec2::splat(r * 1.7)), t * 0.05);
            put(sd_box(p, Vec2::splat(r * 1.35)), t * 0.09);
            // Leaning sides, then the pointed cap.
            let top = r * 0.55;
            if q < r {
                let w = ((r - q) / (r - top)).clamp(0.0, 1.0);
                put(q - r, lerp(t * 0.09, t * 0.90, w));
            }
            if q < top {
                put(q - top, t * (0.90 + 0.10 * (1.0 - q / top)));
            }
        }
        Kind::Dome => {
            put(sd_oct(p, r * 1.02), t * 0.10);
            put(sd_oct(p, r * 0.92), t * 0.34);
            put((sd_oct(p, r * 0.92) + 0.45).abs() - 0.45, t * 0.37);
            put(d - r * 0.74, t * 0.48);
            let dome = r * 0.68;
            if d < dome {
                let a = p.y.arctan2(p.x);
                let rib = 1.0 + 0.035 * smoothstep(0.86, 0.96, (a * 6.0).cosine().abs()) * (d / dome);
                let k = (1.0 - (d / dome) * (d / dome)).max(0.0).power(0.42);
                put(d - dome, t * (0.48 + 0.40 * k * rib));
            }
            put(d - r * 0.10, t * 0.93);
            put(d - r * 0.045, t);
            // Minarets.
            let m = (p.abs() - Vec2::splat(r * 0.86)).length();
            put(m - r * 0.155, t * 0.66);
            put(m - r * 0.115, t * 0.76);
            if m < r * 0.115 {
                put(m - r * 0.115, t * (0.76 + 0.16 * (1.0 - m / (r * 0.115))));
            }
        }
        Kind::Wall => {
            let thick = 2.6;
            let q = vec2(p.x, p.y);
            put(sd_box(q, vec2(r * 0.90, thick + 0.9)), t * 0.12);
            put(sd_box(q, vec2(r * 0.90, thick)), t * 0.66);
            // Battlements on both edges.
            let teeth = (q.x * 1.15).sine() > -0.2;
            if teeth {
                put(((q.y.abs() - (thick - 0.45)).abs() - 0.45).max(q.x.abs() - r * 0.90), t * 0.66 + 1.7);
            }
            // Buttresses.
            let bx = (q.x + 400.0 * 5.5).rem_euclid(11.0) - 5.5;
            put(sd_box(vec2(bx, q.y), vec2(1.0, thick + 1.3)).max(q.x.abs() - r * 0.86), t * 0.50);
            let e = vec2(q.x.abs() - r * 0.92, q.y).length();
            put(e - 5.4, t * 0.84);
            put((e - 5.0).abs() - 0.45, t * 0.89);
            put(e - 3.3, t * 0.97);
            put(e - 1.6, t);
        }
        Kind::Stones => {
            put(d - r, 0.7);
            let n = 9.0;
            let a = p.y.arctan2(p.x);
            let k = (a / std::f32::consts::TAU * n).round();
            let ac = k / n * std::f32::consts::TAU;
            let c = vec2(ac.cosine(), ac.sine());
            let rel = p - c * r * 0.86;
            let l = vec2(rel.dot(c), rel.dot(c.perp()));
            let tall = t * (0.68 + 0.32 * rand2(k.rem_euclid(n) as i32, (s.pos.x * 3.0) as i32, 77));
            let sd = sd_box(l, vec2(r * 0.075, r * 0.16));
            if sd < 0.2 {
                put(sd, tall * (1.0 - 0.10 * (l.y / (r * 0.16) + 1.0)));
            }
            put(d - r * 0.34, 1.6);
            put((d - r * 0.30).abs() - 0.5, 2.4);
        }
        Kind::Pad => {
            put(d - r * 1.10, t * 0.42);
            put(d - r, t);
            // Eight low lamps on the lower step.
            let a = p.y.arctan2(p.x);
            let k = (a / std::f32::consts::TAU * 8.0).round() / 8.0 * std::f32::consts::TAU;
            put((p - vec2(k.cosine(), k.sine()) * r * 1.055).length() - 0.55, t * 1.15);
        }
        Kind::Vault => {
            let q = p.abs().max_element();
            put(sd_box(p, Vec2::splat(r * 1.18)), t * 0.10);
            if q < r {
                let k = 1.0 - q / r;
                // Slightly stepped faces.
                let st = (k * 9.0).floor() / 9.0 + smoothstep(0.55, 1.0, (k * 9.0).fract()) / 9.0;
                put(q - r, t * (0.10 + 0.90 * lerp(k, st, 0.8)));
            }
            put(sd_box(p.abs() - Vec2::splat(r * 1.02), Vec2::splat(r * 0.12)), t * 0.36);
        }
        Kind::TankWorks => {
            put(sd_box(p, vec2(r * 1.10, r * 0.86)), t * 0.05);
            // The hall: four teeth, each with a steep glass side and a sloping one.
            let q = p - vec2(0.0, r * 0.14);
            let k = ((q.x / (r * 0.98) + 1.0) * 2.0).clamp(0.0, 3.999);
            put(sd_box(q, vec2(r * 0.98, r * 0.56)), t * (0.44 + 0.24 * (1.0 - k.fract())));
            put((sd_box(q, vec2(r * 0.98, r * 0.56)) + 0.4).abs() - 0.4, t * (0.47 + 0.24 * (1.0 - k.fract())));
            // The gate house at the front.
            put(sd_box(p + vec2(0.0, r * 0.52), vec2(r * 0.34, r * 0.24)), t * 0.52);
            put(sd_box(p + vec2(0.0, r * 0.52), vec2(r * 0.40, r * 0.13)), t * 0.57);
            // Chimneys.
            for (x, top) in [(-0.62, 1.0), (0.50, 0.88)] {
                let e = (p - vec2(r * x, r * 0.60)).length();
                put(e - r * 0.17, t * (top - 0.05));
                put((e - r * 0.16).abs() - 0.45, t * top);
            }
        }
        Kind::Hangar => {
            put(sd_box(p, vec2(r * 0.98, r * 1.02)), t * 0.04);
            // A round roof along the building, with ribs.
            let w = r * 0.80;
            let k = (1.0 - (p.x / w) * (p.x / w)).max(0.0).sqrt();
            let rib = if ((p.y / (r * 0.29)).rem_euclid(1.0) - 0.5).abs() < 0.10 { 0.035 } else { 0.0 };
            put(sd_box(p - vec2(0.0, r * 0.08), vec2(w, r * 0.86)), t * (0.06 + (0.74 + rib) * k));
            // The arch at the front stands higher.
            put(sd_box(p + vec2(0.0, r * 0.76), vec2(r * 0.88, r * 0.07)), t * (0.06 + 0.84 * (1.0 - (p.x / (r * 0.90)) * (p.x / (r * 0.90))).max(0.0).sqrt()));
            // A tower to watch the sky from.
            let e = p - vec2(r * 0.86, -r * 0.40);
            put(e.length() - r * 0.13, t * 0.86);
            put(e.length() - r * 0.19, if e.length() < r * 0.19 { t * 0.92 } else { 0.0 });
            put(e.length() - r * 0.05, t);
        }
        Kind::Shipyard => {
            put(sd_box(p, vec2(r * 0.98, r * 1.0)), t * 0.06);
            // Quays on both sides.
            put(sd_box(vec2(p.x.abs() - r * 0.74, p.y), vec2(r * 0.20, r * 0.96)), t * 0.24);
            // The boat on the slip, bow to the front.
            let bow = 1.0 - smoothstep(0.10, 0.86, -p.y / r);
            let half = r * 0.36 * bow.max(0.0).sqrt();
            if p.y < r * 0.72 && half > 0.3 {
                put(p.x.abs() - half, t * (0.30 + 0.07 * (p.y / r).abs()));
                put((p.x.abs() - half + 0.4).abs() - 0.4, t * (0.35 + 0.08 * (p.y / r).abs()));
                put(sd_box(p - vec2(0.0, r * 0.26), vec2(r * 0.18, r * 0.24)), t * 0.52);
                put((p - vec2(0.0, r * 0.22)).length() - r * 0.07, t * 0.70);
            }
            // Two cranes with their arms over it.
            for (x, y) in [(-0.74, 0.42), (0.74, -0.30)] {
                let e = p - vec2(r * x, r * y);
                put(sd_box(e, Vec2::splat(r * 0.12)), t * 0.90);
                put(sd_box(e, Vec2::splat(r * 0.16)), if e.abs().max_element() < r * 0.16 { t * 0.62 } else { 0.0 });
                put(e.length() - r * 0.05, t);
            }
        }
        Kind::MineWorks => {
            put(sd_oct(p, r * 1.0), t * 0.10);
            put((sd_oct(p, r * 1.0) + 0.4).abs() - 0.4, t * 0.15);
            let a = p.y.arctan2(p.x);
            // The great ball.
            let ball = r * 0.50;
            put(d - ball * 1.12, t * 0.20);
            if d < ball {
                put(d - ball, t * (0.36 + 0.50 * (1.0 - (d / ball) * (d / ball)).sqrt()));
            }
            put(d - r * 0.06, t);
            // Its spikes.
            let spike_angle = (a / std::f32::consts::TAU * 6.0).round() / 6.0 * std::f32::consts::TAU;
            let c = vec2(spike_angle.cosine(), spike_angle.sine());
            put((p - c * ball * 0.74).length() - r * 0.055, t * 0.86);
            // Small ones, ready to go.
            let small_spike_angle = ((a / std::f32::consts::TAU * 6.0 + 0.5).round() - 0.5) / 6.0 * std::f32::consts::TAU;
            let e = (p - vec2(small_spike_angle.cosine(), small_spike_angle.sine()) * r * 0.78).length() / (r * 0.17);
            if e < 1.0 {
                put((e - 1.0) * r * 0.17, t * (0.20 + 0.24 * (1.0 - e * e).sqrt()));
            }
        }
        Kind::Yard => {
            put(sd_box(p, Vec2::splat(r * 1.0)), t * 0.04);
            // Low walls with a gap at the front.
            let wall = (sd_box(p, Vec2::splat(r * 0.94)) + r * 0.05).abs() - r * 0.05;
            if p.y > -r * 0.5 || p.x.abs() > r * 0.34 {
                put(wall, t * 0.20);
            }
            put(sd_box(p.abs() - Vec2::splat(r * 0.90), Vec2::splat(r * 0.11)), t * 0.34);
            // The tower: round, broken off at the top while it is being built.
            let a = p.y.arctan2(p.x);
            let top = 0.56 + 0.13 * noise(a * 2.6 + 9.0, s.pos.x, 21) + 0.05 * noise(a * 9.0, s.pos.y, 22);
            put(d - r * 0.40, t * 0.16);
            put((d - r * 0.27).abs() - r * 0.06, t * top);
            put(d - r * 0.26, t * 0.40);
            // Scaffold around it, and a crane.
            put(sd_box(p.abs() - Vec2::splat(r * 0.40), Vec2::splat(r * 0.035)), t * 0.74);
            let c = p - vec2(r * 0.62, r * 0.50);
            put(sd_box(c, Vec2::splat(r * 0.075)), t * 0.95);
            put(c.length() - r * 0.03, t);
            // Blocks of stone, waiting.
            for (x, y, w, z) in [(-0.62, -0.60, 0.15, 0.13), (-0.66, -0.20, 0.12, 0.17), (0.62, -0.58, 0.14, 0.11), (0.66, -0.16, 0.10, 0.20), (-0.60, 0.58, 0.16, 0.15)] {
                put(sd_box(p - vec2(x, y) * r, Vec2::splat(w * r)), t * z);
            }
        }
        Kind::Turret => {
            put(d - r, t * 0.10);
            let lean = r * (0.80 - 0.26 * smoothstep(0.0, 1.0, 1.0 - d / r));
            let w = ((lean - d) / (r * 0.16)).clamp(0.0, 1.0);
            if d < lean {
                put(d - lean, lerp(t * 0.10, t * 0.80, w));
            }
            put((d - r * 0.62).abs() - r * 0.10, t * 0.86);
            // Three claws hold the crystal.
            let a = p.y.arctan2(p.x);
            if (a * 1.5).cosine().abs() > 0.78 {
                put((d - r * 0.58).abs() - r * 0.13, t);
            }
        }
    }
    return h
}

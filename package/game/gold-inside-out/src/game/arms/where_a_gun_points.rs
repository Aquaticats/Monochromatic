//! Where to point a gun that shoots straight on,
//! and what a bullet does after its first hit.
//!
//! What:
//!     `where_a_gun_points.rs` holds the small sums of a cone's cover:
//!     `edge` and `cover` for how much a spot lies in a cone,
//!     `line_up` for the nearest place that puts a target well inside one,
//!     `best_shot` for the best target there is from here,
//!     and `after_bounces` for what a bouncing bullet hits after its first hit.
//! Why:
//!     The guns of a Kestrel,
//!     a Broadside and a flamethrower all reach along a cone,
//!     so the sums that compare their targets stand in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function edge(far: number, wide: number): number;
//! function cover(d: Vec3, range: number, size: number, cone: number): number;
//! function lineUp(at: Vec3, x: Target, cone: number): Vec2;
//! function bestShot(l: Look, gun: Gun, power: number, bounce?: [number, number]): Vec3 | undefined;
//! function afterBounces(l: Look, from: Vec3, vel: Vec3, left: number, keep: number, want?: number): number;
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Look` and `Target` for what is in reach,
///     `Gun` for the cone of one weapon,
///     and `Shot` and `Sort` for the bullet `after_bounces` follows.
/// Why:
///     `best_shot` reads the enemies of `Look`,
///     weighs them with `value` and `looms`,
///     and `after_bounces` calls `glance` of `crate::game::weapons` for each bounce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// 1 inside,
/// falling to 0 over the last few units.
fn edge(far: f32, wide: f32) -> f32 {
    return (1.0 - (far - wide) / 6.0).clamp(0.0, 1.0)
}
/// How much a cone straight ahead covers a spot.
pub(crate) fn cover(d: Vec3, range: f32, size: f32, cone: f32) -> f32 {
    if !(2.0..range).contains(&d.y) { return 0.0 } else { return edge(Vec2::new(d.x, d.z).length(), size + d.y * cone.to_radians().tangent()) }
}
/// The nearest place to `at` that has the target well inside a cone straight ahead.
pub(crate) fn line_up(at: Vec3, x: &Target, cone: f32) -> Vec2 {
    let d = (x.at.y - at.y).max(0.0) * (cone * 0.6).to_radians().tangent();
    let w = x.r * 0.5 + d;
    return Vec2::new(at.x.clamp(x.at.x - w, x.at.x + w), at.z.clamp((x.low - d).min(x.top), x.top + d))
}
/// For guns whose shots fly straight on:
/// where to point them for the best shot there is now.
/// Bullets
/// that bounce (how often,
/// and what they keep) may reach something behind cover over the ground,
/// or go
/// on from one thing to the next.
pub(crate) fn best_shot(l: &Look, gun: &Gun, power: f32, bounce: Option<(u8, f32)>) -> Option<Vec3> {
    let mut all: Vec<(f32, Vec3)> = Vec::new();
    let mut hidden: Vec<(f32, Vec3, u32, u8, f32)> = Vec::new();
    let range = gun.range * if l.thrifty { 0.6 } else { 0.9 };
    for f in l.foes {
        // What burns up by itself needs no more shots.
        if f.at.y < l.at.y + 4.0 || f.doomed {
            continue;
        }
        let (way, time) = gun.lead(f.at, f.vel);
        let far = time * gun.speed;
        if !gun.reaches(way) || far > range || matches!(f.kind, FoeKind::Mine) && !looms(f, l.at, l.vel()) {
            continue;
        }
        // Enough is already on its way.
        if l.coming(f.at, f.vel, f.size) > f.hull * 1.3 {
            continue;
        }
        let score = value(f) / (0.35 + time + f.hull / power * 0.5);
        if clear(l.terrain, l.at, f.at, 6.0) {
            all.push((score, way));
        } else if let Some((left, keep)) = bounce {
            // Behind something.
            hidden.push((score, way, f.id, left, keep));
        }
    }
    for (i, s) in l.terrain.sites.iter().enumerate() {
        if !(0.0..gun.range + s.r).contains(&(s.pos.y - l.at.y)) || !l.site(i) {
            continue;
        }
        let Some((way, time)) = gun.at_site(l.terrain, l.sites, i) else { continue };
        let left = l.sites.list[i].hull - l.sites.list[i].burns.rest();
        if left <= 0.0 || l.coming(s.pos.extend(s.base + s.tall * 0.5), Vec3::ZERO, s.r) > left * 1.2 {
            continue;
        }
        all.push((0.8 * l.wants(i) / (0.35 + time + 0.8), way));
    }
    if all.is_empty() && l.p.gun_ready() && !hidden.is_empty() {
        // Nothing in the open. Try ways around the cover: off the ground before it, off a wall beside it,
        // or off something above.
        hidden.sort_by(|a, b| return b.0.total_cmp(&a.0));
        for &(score, way, id, left, keep) in hidden.iter().take(2) {
            let side = way.cross(Vec3::Z).normalize_or(Vec3::X);
            let mut best = (0.0, way);
            for i in 0..9 {
                for j in 0..7 {
                    // From well below the target to a little above it, and to both sides.
                    let (up, across) = (6.0 - i as f32 * 3.0, (j as f32 - 3.0) * 4.0);
                    let try_it = (way + Vec3::Z * up.to_radians().tangent() + side * across.to_radians().tangent()).normalize();
                    if gun.reaches(try_it) {
                        let harm = after_bounces(l, l.at, try_it * gun.speed + gun.own, left, keep, Some(id));
                        if harm > best.0 {
                            best = (harm, try_it);
                        }
                    }
                }
            }
            if best.0 > 0.0 {
                all.push((score * best.0, best.1));
            }
        }
    }
    all.sort_by(|a, b| return b.0.total_cmp(&a.0));
    if let Some((left, keep)) = bounce {
        // Of the best few, the one whose bullets do the most on their way after the first hit.
        for x in all.iter_mut().take(3) {
            x.0 *= 1.0 + 0.35 * after_bounces(l, l.at, x.1 * gun.speed + gun.own, left, keep, None);
        }
        all.sort_by(|a, b| return b.0.total_cmp(&a.0));
    }
    return all.first().map(|b| return b.1)
}

/// Follow a bullet through its bounces and add up what it hits after the first one:
/// 1 for a hit at
/// full force.
/// With `want` only that enemy counts.
fn after_bounces(l: &Look, from: Vec3, vel: Vec3, left: u8, keep: f32, want: Option<u32>) -> f32 {
    let mut s = Shot { sort: Sort::Bolt { left, done: 0, keep, last: 0 }, vel, damage: 1.0, life: 0.9, drop: 0.0, lead: true, foe: false };
    let mut p = from;
    let mut sum = 0.0;
    let mut first = true;
    let dt = 4.0 / vel.length().max(1.0);
    while s.life > 0.0 {
        s.life -= dt;
        let to = p + s.vel * dt;
        let id = if let Sort::Bolt { last, .. } = s.sort { last } else { 0 };
        if let Some(f) = l.foes.iter().find(|f| return f.id != id && f.at.distance_squared(to) < (f.size + 1.0) * (f.size + 1.0)) {
            if !first && want.is_none_or(|w| return w == f.id) {
                sum += s.damage;
            }
            first = false;
            if !super::weapons::glance(&mut s, (to - f.at).normalize_or(-Vec3::Y), f.vel, f.id) {
                break;
            }
        } else if to.z <= l.terrain.surface(to.truncate()) {
            if !first && want.is_none() && l.terrain.site_at(to.truncate()).is_some_and(|i| return l.site(i)) {
                sum += s.damage * 0.6;
            }
            first = false;
            if !super::weapons::glance(&mut s, l.terrain.slope(to.truncate()), Vec3::ZERO, 0) {
                break;
            }
            continue;
        }
        p = to;
    }
    return sum
}

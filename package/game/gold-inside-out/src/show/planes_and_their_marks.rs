//! What:
//!     The planes of both sides and the marks of the plane you fly:
//!     the pictures,
//!     engine flames,
//!     night lamps,
//!     smoke,
//!     fuel leaks and wing-tip trails of every plane,
//!     and the aiming ring,
//!     shot mark,
//!     impact mark and bomb mark of the lead plane.
//! Why:
//!     Every plane is drawn the same way from its body and kind,
//!     and the lead plane carries the aiming and height marks that are read against the same terrain and upgrades.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Draw every plane and its engines and trails, then the aiming marks of the lead plane.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the frame lists `Sprites`,
///     `Lamps` and `Bits`,
///     the planes `Plane`,
///     `Status` and `full_hull` and the leak helper,
///     the aiming types `Pilot`,
///     `Pointer`,
///     `Stance`,
///     between,
///     limit and `way_of`,
///     the tuning numbers `t` and the bomb helpers.
/// Why:
///     The plane painter reads the plane and marks its pictures,
///     adds engine lights and trails through the frame lists,
///     and needs the camera,
///     terrain,
///     sites and upgrades that the parent re-exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// What:
///     `use super::arms;` brings the `arms` module of the show folder,
///     which draws the Scythe's blade and gives the engine and muzzle places of a plane.
/// Why:
///     The plane painter asks `arms::engines` where a plane's engines burn and calls `arms::blade` for the Scythe's swing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './arms';
/// ```
use super::arms;
/// What:
///     `use super::what_a_frame_is_drawn_with::{FrameDraw, cast};` brings the borrowed frame record and the shadow caster helper.
/// Why:
///     Each plane adds its picture,
///     lights and trail through `FrameDraw`,
///     and casts its shadow through `cast` with the camera and caster list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cast, type FrameDraw } from './what_a_frame_is_drawn_with';
/// ```
use super::what_a_frame_is_drawn_with::{FrameDraw, cast};

/// What:
///     `planes` draws every plane that is not lost,
///     unless the title screen is showing:
///     its picture,
///     harm marks,
///     shadow,
///     engine flames,
///     pilot lights,
///     burning flames,
///     night lamps,
///     wing lights,
///     weak-hull smoke,
///     fuel leak,
///     wing-tip trail and the trail history kept in `bits`.
/// Why:
///     All planes share one pass so their sprites and lights appear in query order,
///     and the trail list is pruned to the planes that are still in the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planes(frame: FrameDraw, planes: Query<(Entity, Plane, Body)>): void {
///   // for each live plane: picture, engines, lights, smoke, leak, trail
///   // then drop trails of lost planes
/// }
/// ```
pub(super) fn planes(frame: &mut FrameDraw, planes: &Query<(Entity, &Plane, &Body)>) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;
    let casters = &mut *frame.casters;
    let view = frame.view;
    let up = frame.up;
    let title = frame.title;
    let k = frame.k;
    let live = frame.live;
    let dt = frame.dt;
    let now = frame.now;
    let night = frame.night;

    // Planes.
    for (e, p, b) in planes {
        if p.status == Status::Lost || title {
            continue;
        }
        let pos = b.prev.lerp(b.pos, k);
        let mut q = p.turn();
        let mut at = pos;
        if p.flying() {
            // A slow sway keeps a hovering plane alive.
            let s = if p.lead { 0.0 } else { 1.7 };
            at.z += (now * 1.9 + s).sin() * 0.28;
            q *= Quat::from_rotation_y((now * 1.3 + s).sin() * 0.025);
        }
        let blink = p.safe > 0.0 && live && (now * 11.0).sin() > 0.35 && !matches!(p.status, Status::Parked(_));
        let tint = if blink { Vec4::new(1.0, 1.0, 1.0, 0.55) } else { Vec4::ONE };
        let from = out.list.len();
        out.picture(plane_pic(p.kind), at, t::PLANE_SIZE, q, tint, p.flash * 0.7, 1.0);
        out.worn(from, 1.0 - p.hull / full_hull(p.kind, up), p.gold, b.id);
        cast(view, casters, plane_pic(p.kind), at, t::PLANE_SIZE, q, 0.80);
        // Engines.
        let v = p.air.vel;
        let dry = p.fuel <= 0.0;
        let power = if dry { 0.0 } else if p.flying() { (0.55 + v.y.max(0.0) / t::SPEED_MAX * 0.8 + v.z.max(0.0) * 0.012).max(0.3) } else { 0.18 };
        let flick = 0.88 + 0.12 * (now * 61.0 + e.index_u32() as f32).sin();
        let (ends, col) = arms::engines(p.kind);
        if p.kind == Kind::Scythe {
            let long = p.kind.arm().arc(up).map_or(20.0, |a| return a.1);
            arms::blade(out, lamps, &p.swing, if live { (k - 1.0) / 60.0 } else { 0.0 }, long, at, q, false, 0);
        }
        for end in ends.iter().filter(|_| return !dry) {
            let a = at + q * (*end * t::PLANE_SIZE);
            let tail = a - q * Vec3::Y * (2.5 + 8.0 * power) * flick;
            out.streak(tail, a, 0.70 + 0.45 * power, col, 0.95, 0.0);
            out.halo(a, 3.3 + power * 2.0, col, 0.55 * flick);
        }
        if p.flying() && !dry {
            lamps.add(at + q * (ends[0] * t::PLANE_SIZE) - Vec3::Z * 1.0, col * 1.1, 24.0, 4.0);
        }
        if p.kind == Kind::Cinder && !dry {
            // Its pilot lights.
            for x in [-0.34, 0.34] {
                out.halo(at + q * (Vec3::new(x, 0.53, -0.02) * t::PLANE_SIZE), 1.1, FIRE * 1.2, 0.6 + 0.4 * (now * 37.0 + x * 20.0).sin());
            }
        }
        if p.burns.on() {
            ablaze(out, bits, lamps, live, dt, at, t::PLANE_SIZE * 0.8, v, now);
        }
        // At night: a lamp in the nose, and a light on each wing.
        let on = lit(night, if p.lead { 0.05 } else { 0.18 });
        if on > 0.0 && p.flying() && !dry {
            lamps.beam(at + q * (Vec3::Y * t::PLANE_SIZE), q * Vec3::new(0.0, 0.945, -0.326), Vec3::new(2.3, 2.4, 2.75) * on, 200.0, 19.0);
        }
        for (side, lamp) in [(-1.0, Vec3::new(0.05, 1.05, 1.25)), (1.0, Vec3::new(1.30, 0.08, 0.90))] {
            let tip = at + q * (Vec3::new(0.95 * side, -0.18, 0.10) * t::PLANE_SIZE);
            if on > 0.0 {
                out.halo(tip, 2.0, lamp, 0.7 * on);
                lamps.add(tip + q * Vec3::new(side * 0.6, -1.5, 3.0), lamp * 0.75 * on, 13.0, 4.0);
                lamps.add(tip - Vec3::Z * 1.5, lamp * 0.45 * on, 21.0, 3.5);
            }
        }
        // Smoke when the hull is weak.
        let weak = 1.0 - p.hull / full_hull(p.kind, up);
        if live && p.flying() && weak > 0.55 && bits.roll() < dt * 34.0 * weak {
            let mut s = Bit::new(Look::Smoke { heat: if weak > 0.75 { 0.55 } else { 0.0 } }, at + q * Vec3::new(1.6, -4.0, 0.5), v * 0.35 + Vec3::Z * 3.0, 0.9, (0.9, 2.9), Vec3::new(0.07, 0.06, 0.09));
            s.alpha = 0.8;
            bits.add(s);
        }
        // Fuel that runs out through the holes: a pale trail, thicker the worse the leak.
        let out_of = leak(p, up);
        if live && p.flying() && !dry && out_of > 0.03 {
            let n = dt * (10.0 + 60.0 * out_of);
            let count = n as i32 + (bits.roll() < n.fract()) as i32;
            for _ in 0..count {
                let origin = at + q * Vec3::new(-1.7 + bits.within(-0.3, 0.3), -1.5 + bits.within(-1.5, 1.5), -0.5);
                let big = 0.4 + 0.6 * out_of.min(1.3);
                let mut s = Bit::new(Look::Smoke { heat: 0.0 }, origin, v * 0.12 - Vec3::Z * bits.within(1.5, 4.0), bits.within(0.7, 1.2), (big * 0.7, big * 2.6), Vec3::new(0.86, 0.74, 0.50));
                s.alpha = (0.28 + 0.4 * out_of).min(0.75);
                bits.add(s);
            }
        }
        // Wing tip trails in hard turns and climbs.
        let hard = ((p.bank.abs() / t::BANK.to_radians()).max(p.nose.abs() / t::NOSE.to_radians() * 0.9) - 0.45).max(0.0) * 1.8;
        let tips = (at + q * (Vec3::new(0.93, -0.20, 0.11) * t::PLANE_SIZE), at + q * (Vec3::new(-0.93, -0.20, 0.11) * t::PLANE_SIZE));
        let n = match bits.trails.iter().position(|x| return x.0 == e) {
            Some(n) => n,
            None => {
                bits.trails.push((e, Vec::new()));
                bits.trails.len() - 1
            }
        };
        let trail = &mut bits.trails[n].1;
        if live && dt > 0.0 {
            trail.insert(0, (tips.0, tips.1, if p.flying() { hard.min(1.0) } else { 0.0 }));
            trail.truncate((0.34 / dt.max(0.008)) as usize + 2);
        }
        let len = trail.len() as f32;
        for (i, w) in trail.windows(2).enumerate() {
            let a = w[0].2.min(w[1].2) * (1.0 - i as f32 / len) * 0.36;
            if a > 0.02 {
                out.streak(w[1].0, w[0].0, 0.22, Vec3::new(0.8, 0.85, 1.0), a, 1.0);
                out.streak(w[1].1, w[0].1, 0.22, Vec3::new(0.8, 0.85, 1.0), a, 1.0);
            }
        }
    }
    bits.trails.retain(|(e, _)| return planes.get(*e).is_ok_and(|(_, p, _)| return p.status != Status::Lost));
}

/// What:
///     `plane_marks` draws the aiming and height marks of the plane you fly while the game is in flight:
///     the ground mark under it,
///     the line down to the ground,
///     the ring of where the guns can reach,
///     the mouse mark outside that cone,
///     the shot path and its dots,
///     the impact mark,
///     and the bomb landing mark.
/// Why:
///     These marks show where the guns and bombs point,
///     so they need the lead plane,
///     the pilot's aim,
///     the mouse pointer,
///     the weapon's reach and the terrain together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planeMarks(frame: FrameDraw, planes: Query<(Entity, Plane, Body)>, pilot: Pilot, pointer: Pointer): void {
///   // if the lead plane flies and the game is live: draw ground, reach ring, aim path, impact and bomb marks
/// }
/// ```
pub(super) fn plane_marks(frame: &mut FrameDraw, planes: &Query<(Entity, &Plane, &Body)>, pilot: &Pilot, pointer: &Pointer) {
    let out = &mut *frame.out;
    let view = frame.view;
    let terrain = frame.terrain;
    let sites = frame.sites;
    let up = frame.up;
    let k = frame.k;
    let live = frame.live;
    let now = frame.now;

    // Marks for aiming and height, only for the plane you fly.
    if let Some((_, p, b)) = planes.iter().find(|(_, p, _)| return p.lead && p.flying())
        && live
    {
        let at = b.prev.lerp(b.pos, k);
        let below = terrain.surface(at.truncate());
        let room = at.z - below;
        let risk = 1.0 - ((room - 4.0) / 12.0).clamp(0.0, 1.0);
        let col = Vec3::new(0.35, 1.3, 1.1).lerp(Vec3::new(2.2, 0.35, 0.2), risk);
        out.mark(2, at.with_z(below + 0.5), 2.3 + room * 0.030, true, 0.0, col, 0.85, true);
        out.streak(at.with_z(below + 0.5), at - Vec3::Z * 1.5, 0.16, col, 0.30 + 0.35 * risk, 0.8);
        // Where shots arrive: they go where the guns point, and keep the movement of the plane.
        let v = p.air.vel;
        let arm = p.kind.arm();
        let cone = arm.cone(up);
        let to = pilot.aim.map(way_of);
        let mid = arm.mid(&Stance { terrain, at, vel: v, nose: Vec3::Y, to });
        let nose = to.map_or(mid, |a| return limit(a, mid, cone));
        // How far the guns can turn: a broken line on the land, around everything they can reach.
        let rim = arm.reach(up).1.min(150.0);
        let rim_of = |aim: Vec3| {
            let across = Vec3::Y.cross(Vec3::Z).lerp(aim.any_orthonormal_vector(), if aim.x.abs() > 0.9 { 1.0 } else { 0.0 });
            let side = (across - aim * across.dot(aim)).normalize_or(Vec3::X);
            return (side, side.cross(aim))
        };
        let (across, over) = rim_of(mid);
        let edge = |i: usize| {
            let a = i as f32 / 60.0 * std::f32::consts::TAU;
            let (sn, cs) = cone.to_radians().sin_cos();
            let way = mid * cs + (across * a.cos() + over * a.sin()) * sn;
            let mut far = 8.0;
            while far < rim {
                let q = at + way * far;
                if terrain.surface(q.truncate()) >= q.z {
                    break;
                }
                far += 2.0;
            }
            return (at + way * far.min(rim) + Vec3::Z * 0.6, far)
        };
        let ring: Vec<(Vec3, f32)> = (0..60).map(edge).collect();
        for i in (0..60).filter(|i| return i % 3 != 2) {
            let (this, next) = (ring[i], ring[(i + 1) % 60]);
            if (this.1 - next.1).abs() < 16.0 {
                let r = view.project(this.0).1 * view.k * 0.0016;
                out.streak(this.0, next.0, r, Vec3::new(0.45, 1.25, 1.15), 0.42, 1.0);
            }
        }
        // The same size on the screen however far away it is.
        let sized = |q: Vec3| return view.project(q).1 * view.k * 0.026;
        // The mouse itself, where the guns cannot follow it.
        if let Some(mouse_pos) = pointer.at
            && between((mouse_pos - at).normalize_or(Vec3::Y), mid) > cone
        {
            out.glow(mouse_pos - view.fwd * 3.0, 1.5, Vec3::new(1.6, 0.75, 0.5), 0.8, 0.4);
        }
        if arm.sight(up).is_none() {
            // Lightning has no place where it lands: show where it is pointed.
            let q = at + nose * rim;
            out.mark(0, q, sized(q), false, 0.0, Vec3::new(0.9, 1.2, 2.6), 1.0, true);
        }
        if let Some((fast, drop, range)) = arm.sight(up) {
            let mut way = nose * fast + v;
            let (mut q, mut end, mut dots) = (at, None, Vec::new());
            let (mut far, mut time) = (0.0, 0.0);
            while if arm.drag() > 0.0 { time < range / fast } else { far < range } {
                let step = 1.0 / way.length().max(40.0);
                far += 1.0;
                time += step;
                way *= 1.0 - arm.drag() * step;
                way.z -= drop * step;
                q += way * step;
                if terrain.surface(q.truncate()) >= q.z {
                    end = Some(q);
                    break;
                }
                if far >= 16.0 && (far - 16.0) % 13.0 < 0.5 && far < 130.0 {
                    dots.push((q, far));
                }
                if far > 130.0 && end.is_none() && far < 131.5 {
                    dots.push((q, -1.0));
                }
            }
            let open = dots.iter().find(|d| return d.1 < 0.0).map(|d| return d.0);
            let mark = end.or(open).unwrap_or(q);
            let site = end.and_then(|end_at| return terrain.site_at(end_at.truncate() + Vec2::Y * 0.8)).filter(|&i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad);
            let mark_col = if site.is_some() { Vec3::new(2.0, 1.15, 0.30) } else { Vec3::new(0.45, 1.25, 1.15) };
            out.mark(0, mark - Vec3::Y * 0.8, sized(mark), false, 0.0, mark_col * 1.4, 1.0, true);
            for (dot, d) in dots.iter().filter(|d| return d.1 > 0.0 && d.1 < far - 4.0) {
                out.glow(*dot, 0.45 + d * 0.002, mark_col * 0.7, 0.55, 0.0);
            }
        }
        // What you fly into if you do nothing.
        if v.y.abs() > 3.0 {
            let hit = (2..30).map(|i| return at + v * (i as f32 * 0.04)).find(|q| return terrain.surface(q.truncate()) >= q.z);
            let pad = hit.and_then(|q| return terrain.site_at(q.truncate())).is_some_and(|i| return terrain.sites[i].kind == Built::Pad);
            if let Some(q) = hit.filter(|_| return !pad) {
                out.mark(0, q - Vec3::Y * 0.8, 3.4, false, 0.0, Vec3::new(2.6, 0.30, 0.18) * (0.75 + 0.45 * (now * 17.0).sin()), 1.0, true);
            }
        }
        // Where a bomb would fall.
        let spot = bomb_spot(terrain, at - Vec3::Z * t::RACK, bomb_start(v), Vec2::ZERO);
        let ready = p.bomb_ready();
        out.mark(1, spot + Vec3::Z * 0.7, 4.2, true, now * 0.4, if ready { Vec3::new(2.0, 1.0, 0.25) } else { Vec3::new(0.6, 0.45, 0.5) }, if ready { 0.9 } else { 0.45 }, true);
    }
}

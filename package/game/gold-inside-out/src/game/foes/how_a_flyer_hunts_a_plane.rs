//! How wraiths,
//! scarabs,
//! mantas and rivals choose where to fly and fire from.
//!
//! What:
//!     `hunt` steers a flying machine to a place beside or ahead of your plane,
//!     keeps it clear of your guns while it loads and from the shots already on their way,
//!     and faces it the way its kind fires.
//! Why:
//!     A flyer moves through the same sky as your planes,
//!     so it must pick its places around their guns,
//!     their bombs and the valley walls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function hunt(foe, body, id, field, speed);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe`,
///     its body `Body` and its field `Field`,
///     the helpers `around`,
///     `ease_angle`,
///     the dangers `Danger`,
///     the marks `Mark` and the scoring `prefer`,
///     `risk`,
///     `in_sights`,
///     `clear`,
///     the targets `Aimed`,
///     `Gunner` and `Stance`,
///     the sites `Sites` and the weapons `Gun`,
///     `Shot`,
///     `Sort`,
///     and the tuning table `t`.
/// Why:
///     A flyer picks its place and fires by weighing the same planes and shots as the other machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// Flyers.
/// Wraiths and scarabs hold a place ahead of you,
/// to one side of your guns,
/// and come in
/// from both sides at once.
/// Mantas sweep across.
/// All of them slip away from shots.
pub(super) fn hunt(f: &mut Foe, b: &mut Body, id: u32, field: &Field, speed: f32) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    let at = b.pos;
    if f.rest > 0.0 {
        // On guard, in a slow circle, until the alarm comes or you do.
        let you = field.marks.iter().any(|m| return m.at.y > at.y - t::WAKE);
        f.rest = if you || f.hull < st.hull { 0.0 } else { f.rest - dt };
        let turn = f.rest * 0.8;
        f.vel = Vec3::new(turn.sine(), turn.cosine(), 0.0) * 7.0;
        b.pos += f.vel * dt;
        f.yaw = (-f.vel.x).arctan2(f.vel.y);
        return;
    }
    let Some(m) = field.marks.iter().max_by(|x, y| {
        let score = |m: &Mark| return prefer(m, at.distance(m.at) / 80.0, 10.0, f.mark == m.id);
        return score(x).total_cmp(&score(y))
    }) else {
        // Nobody to hunt: wait where it is, high up.
        f.vel = f.vel.lerp(Vec3::new(0.0, speed, 6.0), 1.0 - (-dt / 0.6).expo());
        b.pos += f.vel * dt;
        b.pos.z = b.pos.z.min(t::FOE_CEILING).max(terrain.surface(b.pos.truncate()) + 7.0);
        return;
    };
    if f.mark == 0 || f.kind != FoeKind::Manta {
        f.mark = m.id;
    }
    let floor = |p: Vec2| return around(terrain, p) + st.size * 0.55 + 3.0;
    let ready = f.cool < 0.7;
    // Those of the same kind that hunt the same plane share out its two sides.
    let mates: Vec<&Mate> = field.mates.iter().filter(|o| return o.kind == f.kind && o.mark == m.id).collect();
    let rank = mates.iter().filter(|o| return o.id < id).count();
    let target = match f.kind {
        FoeKind::Manta => {
            // Sweep from edge to edge, above or below the line of your guns.
            if at.x * f.side > 47.0 {
                f.side = -f.side;
            }
            let y = m.at.y + 58.0 + rank as f32 * 16.0;
            let high = m.at.z + 14.0;
            let z = if high <= t::FOE_CEILING { high } else { m.at.z - 15.0 };
            Vec3::new(f.side * 56.0, y, z)
        }
        _ => {
            let open = if m.at.x > 0.0 { -1.0 } else { 1.0 };
            let side = if rank % 2 == 0 { open } else { -open } * if matches!(f.kind, FoeKind::Rival(_)) { f.side } else { 1.0 };
            // To load it goes where your guns do not point.
            let safe = (m.cone + 4.0).min(30.0);
            // In close to fire, where there is little time to get away, and out again to load: how far
            // in front of you, and how far to the side in degrees.
            let haunt = if let FoeKind::Rival(k) = f.kind { k.arm().haunt(ready, st) } else { None };
            let (ahead, angle) = match (f.kind, ready) {
                (FoeKind::Wraith, true) => (50.0, st.cone * 0.8),
                (FoeKind::Wraith, false) => (88.0, safe),
                // Past the edge of your guns, and its own nose turned to you.
                (FoeKind::Rival(_), true) => (st.range * 0.62, (m.cone + 5.0).min(t::RIVAL_NOSE.0 - 6.0)),
                (FoeKind::Rival(_), false) => (92.0, safe.max(16.0)),
                (_, true) => (70.0, 16.0),
                (_, false) => (98.0, safe.max(16.0)),
            };
            let spread = angle + (rank / 2) as f32 * 6.0;
            let wide = ahead * spread.to_radians().tangent();
            let mut x = m.at.x + side * wide;
            if x.abs() > 50.0 {
                // No room on that side: farther out on the other.
                x = m.at.x - side * (wide + 9.0);
            }
            if let Some(h) = haunt {
                // A place that suits its weapon, on the side where there is room for it.
                // Next to you it keeps to the side that it is on.
                let beside = if (at.y - m.at.y).abs() < 40.0 { (at.x - m.at.x).signum() } else { side };
                // With less room there it comes closer, before it crosses over.
                let chosen_side = if (m.at.x + beside * h.x * 0.7).abs() > 52.0 { -beside } else { beside };
                Vec3::new((m.at.x + chosen_side * h.x).clamp(-52.0, 52.0), m.at.y + h.y, m.at.z + h.z)
            } else {
                Vec3::new(x.clamp(-50.0, 50.0), m.at.y + ahead, m.at.z + if matches!(f.kind, FoeKind::Rival(_)) { 0.0 } else if rank % 2 == 0 { 5.0 } else { 1.0 })
            }
        }
    };
    let mut goal = target.with_z(target.z.min(t::FOE_CEILING).max(floor(target.truncate()).min(t::CEILING)));
    if ready {
        // Nothing fires from off the screen, and you see less far high up.
        goal.y = goal.y.min(field.eye.x + t::seen(goal.z, field.eye.y).1 - 6.0);
        // With a rock in the way it comes closer, or crosses over to your other side.
        if matches!(f.kind, FoeKind::Rival(_)) {
            let d = goal - m.at;
            let spots = [(1.0, 1.0), (1.0, 0.72), (-1.0, 1.0), (-1.0, 0.72), (1.0, 0.5)].map(|(side, far)| return m.at + Vec3::new(d.x * side, d.y * far, d.z));
            let open = |g: &&Vec3| return g.x.abs() <= 52.0 && clear(terrain, **g, m.at, 5.5) && floor(g.truncate()) <= g.z + 0.5;
            goal = spots.iter().find(open).copied().unwrap_or(goal);
            // To your other side it goes over you, or under, never through.
            if (at.x - m.at.x) * (goal.x - m.at.x) < 0.0 && (at.y - m.at.y).abs() < 26.0 && (goal.y - m.at.y).abs() < 26.0 {
                goal.z = if m.at.z + 15.0 <= t::FOE_CEILING { m.at.z + 15.0 } else { m.at.z - 15.0 };
                if (at.z - m.at.z).abs() < 11.0 {
                    goal.x = m.at.x + (at.x - m.at.x).signum() * 24.0;
                }
            }
        }
    }

    let lag = st.lag;
    if (m.at.y - at.y).abs() > 190.0 {
        // Still far off: straight to you, over whatever is in between.
        let vy = ((goal.y - at.y) * 1.3).clamp(-(st.speed + 34.0), st.speed + 14.0);
        let over = floor(at.truncate() + Vec2::Y * vy * 0.6).max(floor(at.truncate()));
        let to = Vec3::new((goal.x - at.x).clamp(-st.speed, st.speed), vy, (goal.z.max(over) - at.z).clamp(-0.5, 0.8) * st.speed);
        f.vel = f.vel.lerp(to, 1.0 - (-dt / lag).expo());
        b.pos += f.vel * dt;
        b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 4.0);
        f.yaw = ease_angle(f.yaw, if vy < 0.0 { PI } else { 0.0 }, 0.3, dt);
        f.lean = f.lean.lerp(Vec2::ZERO, 1.0 - (-dt / 0.2).expo());
        return;
    }
    let room = Vec3::splat(st.size * st.hit + 2.2);
    let list: Vec<Danger> = field.shots.iter().map(|d| return Danger { room: d.room + room, ..*d }).collect();
    // A blade has to come closer than a gun.
    let near = if f.kind == FoeKind::Rival(Kind::Scythe) { Vec3::splat(st.size * st.hit + 3.0) } else { room + Vec3::new(9.0, 9.0, 5.0) };
    let touch = st.size * st.hit * 0.62 + t::PLANE_SIZE * 0.42;
    // Where it is at a few moments from now: how long, and how much of its present movement is left.
    let soon = [0.1f32, 0.22, 0.36, 0.52, 0.72, 0.95].map(|s| return (s, lag * (1.0 - (-s / lag).expo())));
    let vy = ((goal.y - at.y) * 1.3 + m.vel.y).clamp(-(st.speed + 34.0), st.speed + 14.0);
    let up = st.speed * 0.72;
    let mut best = (f32::MAX, Vec3::ZERO);
    // Straight to its place is one of the ways, so that it can close the last bit slowly.
    let ways = |most: f32, gap: f32| return [-most, -most * 0.5, 0.0, most * 0.5, most, (gap * 1.6).clamp(-most, most)];
    let (across, climb) = (ways(st.speed, goal.x - at.x), ways(up, goal.z - at.z));
    for vx in across {
        for vz in climb {
            let v = Vec3::new(vx, vy, vz);
            let start = at + (f.vel - v) * lag;
            let p = start + v * 0.55;
            let mut cost = ((p.x - goal.x) / st.speed).abs() + ((p.z - goal.z) / up).abs();
            cost += risk(start, v, &list, 0.95) * 0.12;
            // It keeps its distance from your planes, whatever they do next: hold their speed, or brake.
            for k in &field.marks {
                let mut least = at.distance(k.at);
                for slower in [0.0, 22.0] {
                    let gap = soon.map(|(s, left)| return at + v * s + (f.vel - v) * left - k.at - (k.vel - Vec3::Y * slower) * s);
                    let part = gap.map(|g| return (g / near).length());
                    let bad = |n: f32| if n < 1.0 { return 1.0 + 2.0 * (1.0 - n) } else { return ((1.7 - n) / 0.7).max(0.0) * 0.5 };
                    cost += 7.2 * (0.45 * bad(part.into_iter().fold(f32::MAX, f32::min)) + 0.55 * bad(part[3]));
                    if slower == 0.0 {
                        least = gap.map(Vec3::length).into_iter().fold(least, f32::min);
                    }
                }
                // Whatever comes its way, it never dodges through one.
                if least < at.distance(k.at) - 0.5 {
                    cost += (touch + 4.0 - least).max(0.0) * 1.5;
                }
            }
            // Your guns only matter while it is not about to fire itself.
            let q = start + v * 0.4;
            let bare: f32 = field.marks.iter().map(|k| return in_sights(&Mark { at: k.at + k.vel * 0.4, ..*k }, q, st.size * st.hit)).sum();
            cost += bare * if ready { 0.7 } else { 1.5 };
            for o in &field.mates {
                if o.id != id && (o.kind.flies() || matches!(o.kind, FoeKind::Crystal { .. } | FoeKind::Prism { .. } | FoeKind::Mine)) {
                    let nearness = p.distance(o.at) / (st.size + o.kind.stats().size + 4.0);
                    cost += (1.0 - nearness).max(0.0) * 2.5;
                }
            }
            for k in 1..=4 {
                let sample = start + v * 0.3 * k as f32;
                cost += (floor(sample.truncate()) - sample.z).max(0.0) * 0.9;
            }
            cost += (p.x.abs() - 54.0).max(0.0) * 0.4 + (p.z - t::FOE_CEILING).max(0.0) * 0.4;
            if cost < best.0 {
                best = (cost, v);
            }
        }
    }
    f.vel = f.vel.lerp(best.1, 1.0 - (-dt / lag).expo());
    b.pos += f.vel * dt;
    b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 4.0);
    f.goal = goal.truncate();
    // It faces you, and leans into its turns.
    let k = 1.0 - (-dt / 0.15).expo();
    if f.kind == FoeKind::Manta {
        let face = (-f.vel.x).arctan2(f.vel.y - m.vel.y - 18.0);
        f.yaw = ease_angle(f.yaw, face, 0.25, dt);
        f.lean = f.lean.lerp(Vec2::new(0.0, -((f.vel.x.abs() / st.speed * 0.35) * f.vel.x.signum())), k);
    } else if let FoeKind::Rival(kind) = f.kind
        && (ready || f.burst > 0)
    {
        // Loaded, it points its nose at you, or its row of guns: where you will be once it has turned.
        let to = m.at - at + (m.vel - f.vel) * t::RIVAL_TURN;
        let flat = if kind.arm().both() { if to.x < 0.0 { to.truncate().perp() } else { -to.truncate().perp() } } else { to.truncate() };
        let most = t::RIVAL_NOSE.0.to_radians();
        let off = ((-flat.x).arctan2(flat.y) - PI + PI).rem_euclid(TAU) - PI;
        f.yaw = ease_angle(f.yaw, PI + off.clamp(-most, most), t::RIVAL_TURN, dt);
        let lean_up = if kind.arm().both() { 0.06 } else { to.z.arctan2(flat.length()).clamp(-t::RIVAL_NOSE.1.to_radians(), t::RIVAL_NOSE.1.to_radians()) };
        f.lean = f.lean.lerp(Vec2::new(lean_up, -f.vel.x / st.speed * 0.45), k);
    } else {
        f.yaw = ease_angle(f.yaw, PI + f.vel.x * 0.010, 0.2, dt);
        f.lean = f.lean.lerp(Vec2::new(0.06, -f.vel.x / st.speed * 0.62), k);
    }
}

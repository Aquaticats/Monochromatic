//! What every machine and the second plane use to think:
//! where a shot meets its target,
//! what is
//! in the way,
//! what is about to hit,
//! and which way to move.
//! Nothing here is left to chance,
//! and
//! nobody sees what keys you press,
//! only where your planes are and how they move.
use super::ahead::{Ahead, LOOK, Path};
use super::flight::{Air, Frame};
use super::foes::Foe;
use super::planes::{Kind, Plane};
use super::weapons::{Shot, Sort};
use super::*;
use crate::maths::Same;
use crate::tuning as t;

/// One of your planes,
/// as the enemy sees it.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub who: Entity,
    pub id: u32,
    pub at: Vec3,
    pub vel: Vec3,
    pub hull: f32,
    pub kind: Kind,
    /// How far its guns can turn,
    /// in degrees.
    pub cone: f32,
    /// How far its weapon's upgrades are.
    pub level: [usize; 3],
    /// Seconds it takes to answer its stick,
    /// as anyone can see from how it flies.
    pub lag: f32,
    /// Machines that are busy with it right now.
    pub busy: u32,
    /// The one golden plane among others that are not.
    pub gold: bool,
}
/// Your planes in the air,
/// in order of arrival.
pub fn marks<'a>(planes: impl Iterator<Item = (Entity, &'a Plane, &'a Body)>, up: &Upgrades) -> Vec<Mark> {
    let mut v: Vec<Mark> =
        planes.filter(|(_, p, _)| p.flying()).map(|(who, p, b)| Mark { who, id: b.id, at: b.pos, vel: p.air.vel, hull: p.hull, kind: p.kind, cone: p.kind.arm().cone(up), level: up.of(p.kind), lag: Frame::of(p, up).lag(), busy: 0, gold: p.gold }).collect();
    v.sort_unstable_by_key(|m| m.id);
    // Gold only draws the eye next to something that is not.
    if v.iter().all(|m| m.gold) {
        v.iter_mut().for_each(|m| m.gold = false);
    }
    v
}

/// When and where a shot at `speed` from `from` meets something that keeps its course.
pub fn meet(from: Vec3, speed: f32, at: Vec3, vel: Vec3) -> Option<(f32, Vec3)> {
    let d = at - from;
    if speed.is_infinite() {
        return Some((0.0, at));
    }
    let (a, b, c) = (vel.length_squared() - speed * speed, d.dot(vel), d.length_squared());
    let time = if a.abs() < 1e-3 {
        if b >= 0.0 {
            return None;
        }
        -c / (2.0 * b)
    } else {
        let q = b * b - a * c;
        if q < 0.0 {
            return None;
        }
        let q = q.sqrt();
        let (one, two) = ((-b - q) / a, (-b + q) / a);
        let (lo, hi) = (one.min(two), one.max(two));
        if lo > 0.0 { lo } else { hi }
    };
    (time > 0.0).then(|| (time, at + vel * time))
}

/// The same for a mark that turns to a new course:
/// it takes a moment to answer its stick.
/// `own` is
/// the movement of whoever fires,
/// which the shot keeps.
/// Gives the time,
/// the place where they
/// meet,
/// and the way to fire as seen from the gun.
pub fn meet_turning(from: Vec3, speed: f32, own: Vec3, m: &Mark, course: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let mut time = 0.6;
    let mut out = None;
    for _ in 0..3 {
        // Where it would have started to be on that course now.
        let late = (m.vel - course) * m.lag * (1.0 - (-time / m.lag).expo());
        let (when, spot) = meet(from, speed, m.at + late, course - own)?;
        out = Some((when, spot + own * when, (spot - from).normalize_or(-Vec3::Y)));
        time = when;
    }
    out
}

/// Is the straight way from `a` to `b` free of land and walls?
/// The first `skip` units do not count.
pub fn clear(terrain: &Terrain, a: Vec3, b: Vec3, skip: f32) -> bool {
    let d = b - a;
    let long = d.length();
    let n = (long / 2.5).ceil().max(1.0);
    let mut k = (skip / long.max(0.01) * n).ceil();
    while k < n {
        let p = a + d * (k / n);
        if p.z < terrain.surface(p.truncate()) + 0.4 {
            return false;
        }
        k += 1.0;
    }
    true
}

/// Something that will hurt whatever it meets.
#[derive(Clone, Copy, Debug)]
pub struct Danger {
    pub at: Vec3,
    pub vel: Vec3,
    /// Room to keep on each side:
    /// across,
    /// along and up.
    pub room: Vec3,
    pub harm: f32,
    /// A machine that stays around,
    /// not a shot that is gone in a moment.
    pub body: bool,
    /// How uncomfortable it is just outside that room,
    /// from 0 to 1.
    pub shy: f32,
}
/// How badly a course goes:
/// for each danger,
/// how near it comes within `ahead` seconds.
pub fn risk(at: Vec3, vel: Vec3, list: &[Danger], ahead: f32) -> f32 {
    let mut sum = 0.0;
    for d in list {
        let p = (d.at - at) / d.room;
        let v = (d.vel - vel) / d.room;
        let time = (-p.dot(v) / v.length_squared().max(1e-6)).clamp(0.0, ahead);
        let near = (p + v * time).length();
        if d.body {
            // Being close already is no reason to cross its way: what counts is where this leads.
            let soon = (p + v * (ahead * 0.55)).length();
            let bad = |near: f32| if near < 1.0 { 1.0 + 2.0 * (1.0 - near) } else { ((1.7 - near) / 0.7).max(0.0) * d.shy };
            sum += d.harm * (0.45 * bad(near) + 0.55 * bad(soon));
            continue;
        }
        if near < 1.7 {
            // Inside the room it hits; just outside it is only uncomfortable.
            let bad = if near < 1.0 { 1.0 + (1.0 - near) } else { (1.7 - near) / 0.7 * d.shy };
            sum += d.harm * bad * (1.0 - 0.45 * time / ahead);
        }
    }
    sum
}

/// Shots of one side,
/// as dangers to the other.
/// `room` is the size of whoever must dodge.
pub fn dangers<'a>(shots: impl Iterator<Item = (&'a Shot, &'a Body)>, own: bool, room: Vec3) -> Vec<Danger> {
    let mut v: Vec<(u32, Danger)> = shots
        .filter(|(s, _)| s.foe != own)
        .map(|(s, b)| {
            let room = match s.sort {
                Sort::Shell { blast, .. } => Vec3::splat(blast) + room * 0.4,
                Sort::Bomb { blast, .. } => Vec3::splat(blast * 0.6) + room,
                // It follows, so it takes more room to get away from it.
                Sort::Missile { mark, .. } if mark != 0 => room * 1.5,
                Sort::Flame { .. } => Vec3::splat(t::FLAME_SIZE.1 * 0.7) + room,
                _ => room,
            };
            (b.id, Danger { at: b.pos, vel: s.vel - Vec3::Z * s.drop * 0.3, room, harm: s.damage, body: false, shy: 0.5 })
        })
        .collect();
    v.sort_unstable_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// How much a spot lies in the way of a plane's weapon,
/// from 0 to 1.
pub fn in_sights(m: &Mark, at: Vec3, size: f32) -> f32 {
    m.kind.arm().covers(m.at, at, size, m.cone, m.level)
}

/// A plane on its way.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub at: Vec3,
    pub air: Air,
    pub frame: Frame,
}
impl Flight {
    pub fn of(p: &Plane, b: &Body, up: &Upgrades) -> Self {
        Flight { at: b.pos, air: p.air, frame: Frame::of(p, up) }
    }
}
/// Closest a plane flown by the computer goes to the land.
pub const ROOM: f32 = 3.4;
/// Cost of a course that ends in the land.
const CRASH: f32 = 400.0;

/// The throttle that brings the plane to a speed and keeps it there.
pub fn throttle(f: &Flight, speed: f32) -> f32 {
    throttle_to(&f.air, speed)
}
pub fn throttle_to(air: &Air, speed: f32) -> f32 {
    let gap = speed - air.vel.y;
    if (air.hold - speed).abs() < 1.5 && gap.abs() < 9.0 {
        // The engine sees to the rest.
        0.0
    } else if gap >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// What a point of harm costs,
/// next to the seconds it takes to get to the goal.
const HURT: f32 = 0.5;
/// The best way to hold the stick:
/// towards `goal` (x and z) at a speed,
/// around what would hit,
/// and never into anything that could not be climbed over in time.
/// Each way is tried out with
/// the plane's own rules of flight,
/// and with a second move after the first where one is not enough.
/// `bodies` is what to keep away from,
/// `ahead` what is on its way,
/// and `fear` how much this pilot minds that.
/// Also says how good the way is.
pub fn steer(f: &Flight, land: &Terrain, goal: Vec2, speed: f32, bodies: &[Danger], ahead: &Ahead, fear: f32, extra: impl Fn(Vec3) -> f32) -> (Pilot, f32) {
    let th = throttle(f, speed);
    let t = Trial { f, land, goal, bodies, ahead, hurt: HURT * fear, extra: &extra };
    let mut best = t.best(th, None);
    if !f.frame.engine {
        return (best.0, best.1);
    }
    if best.1 > CRASH * 0.5 {
        // Too fast to get over what is coming: brake.
        let other = if f.air.vel.y >= 0.0 { -1.0 } else { 1.0 };
        if other != th {
            let b = t.best(other, None);
            if b.1 < best.1 {
                best = b;
            }
        }
    }
    // When every way ends in harm, or beside another machine, there is a third way out: faster or slower.
    let beside = |d: &Danger| d.harm >= RAM && (d.at - f.at).abs().cmplt(d.room + Vec3::new(4.0, 16.0, 4.0)).all();
    if best.2 * t.hurt > 0.6 || bodies.iter().any(beside) {
        let usual = best.3;
        for other in [-1.0, 0.0, 1.0] {
            if other != th && other != best.0.throttle {
                let b = t.best(other, Some(usual));
                if b.1 + 0.3 < best.1 {
                    best = (b.0, b.1 + 0.3, b.2, b.3);
                }
            }
        }
    }
    (best.0, best.1)
}
/// The harm of flying into something:
/// the whole plane.
const RAM: f32 = 100.0;
/// Moments until a second move,
/// and how many ways with one are tried out.
const TURN: usize = 3;
const SECOND: usize = 14;
struct Trial<'a, E: Fn(Vec3) -> f32> {
    f: &'a Flight,
    land: &'a Terrain,
    goal: Vec2,
    bodies: &'a [Danger],
    ahead: &'a Ahead,
    hurt: f32,
    extra: &'a E,
}
impl<E: Fn(Vec3) -> f32> Trial<'_, E> {
    /// The best stick with this throttle:
    /// how to hold it,
    /// what that costs,
    /// the harm in it,
    /// and how far along it
    /// leads.
    /// `usual` is how far the throttle that was asked for would have led.
    fn best(&self, th: f32, usual: Option<f32>) -> (Pilot, f32, f32, f32) {
        let (f, land, goal) = (self.f, self.land, self.goal);
        let (lag, side, climb) = (f.frame.lag(), f.frame.side(), f.frame.climb());
        const DT: f32 = super::ahead::TICK;
        let pace = f.frame.pace(DT);
        let glides = !f.frame.engine;
        let edge = |p: Vec3| {
            // The screen is narrower for a high plane.
            let side = t::edge(p.z);
            Vec3::new(p.x.clamp(-side, side), p.y, p.z.min(t::CEILING))
        };
        let calm = self.ahead.clear();
        let far = if calm { 9 } else { LOOK };
        // What each way costs apart from harm, its harm, and the stick.
        let mut ways: Vec<(f32, f32, Pilot, f32)> = Vec::with_capacity(49);
        let mut turns: Vec<(Vec3, Air, Path)> = Vec::with_capacity(49);
        for i in 0..7 {
            for j in 0..7 {
                let stick = Pilot { steer: (i as f32 - 3.0) / 3.0, climb: (j as f32 - 3.0) / 3.0, throttle: th, ..default() };
                let mut cost = 0.0;
                // Fly this way for a while: how close does it come to the land, and to the goal?
                let (mut p, mut a) = (f.at, f.air);
                let mut turn = (p, a);
                let mut mid = p;
                let (mut low, mut close, mut hit) = (f32::MAX, f32::MAX, 9.0);
                let mut path: Path = [(p, a.vel); LOOK + 1];
                for k in 1..=far {
                    let was = a.vel;
                    f.frame.step(&mut a, &stick, &pace);
                    p = edge(p + (was + a.vel) * 0.5 * DT);
                    path[k] = (p, a.vel);
                    if k > 9 {
                        continue;
                    }
                    let room = p.z - land.top(p.x, p.y);
                    close = close.min(room);
                    if k <= TURN {
                        low = low.min(room);
                        turn = (p, a);
                    }
                    if k == 5 {
                        mid = p;
                    }
                }
                // Then pull up as hard as it goes, or glide on. Still clear?
                let out = Pilot { climb: if glides { 0.0 } else { 1.0 }, throttle: th, ..default() };
                let (mut p, mut a) = turn;
                for k in TURN + 1..=26 {
                    let was = a.vel;
                    f.frame.step(&mut a, &out, &pace);
                    p = edge(p + (was + a.vel) * 0.5 * DT);
                    let room = p.z - land.top(p.x, p.y);
                    if room < ROOM && hit > 8.0 {
                        hit = k as f32 * DT;
                    }
                    low = low.min(room);
                    if (p.y - f.at.y).abs() > 150.0 {
                        break;
                    }
                }
                if glides {
                    // It comes down in the end: the later, the better.
                    if hit < 8.0 {
                        cost += (2.7 - hit) * 60.0;
                    }
                } else {
                    if low < ROOM {
                        cost += CRASH + (ROOM - low) * 60.0;
                    }
                    if close < ROOM + 2.0 {
                        cost += (ROOM + 2.0 - close) * 1.2;
                    }
                }
                // It takes a moment to answer the stick: as if it started a little to the side.
                let v = Vec3::new(stick.steer * side, (mid.y - f.at.y) / (5.0 * DT), stick.climb * if stick.climb > 0.0 { climb.0 } else { climb.1 });
                cost += risk(f.at + (f.air.vel - v) * lag, v, self.bodies, 1.3) * 0.35;
                cost += (mid.x - goal.x).abs() / side * 1.3 + if glides { 0.0 } else { (mid.z - goal.y).abs() / climb.1 };
                cost += (self.extra)(mid);
                // Of two equal ways, the calmer one.
                cost += (stick.steer.abs() + stick.climb.abs()) * if glides { 0.06 } else { 0.012 };
                if let Some(y) = usual {
                    cost += (path[9].0.y - y).abs() / 45.0;
                }
                ways.push((cost, 0.0, stick, path[9].0.y));
                turns.push((turn.0, turn.1, path));
            }
        }
        let ahead = if calm { default() } else { self.ahead.near(turns.iter().map(|x| &x.2)) };
        if !ahead.clear() {
            for (w, turn) in ways.iter_mut().zip(&turns).filter(|(w, _)| w.0 <= CRASH) {
                w.1 = ahead.harm(&turn.2, land);
            }
        }
        let all = |w: &(f32, f32, Pilot, f32)| w.0 + w.1 * self.hurt;
        let mut best = ways.iter().copied().reduce(|a, b| if all(&b) < all(&a) { b } else { a }).unwrap();
        if best.1 > 0.0 || ways.iter().any(|w| w.1 > 0.0 && w.0 + 0.4 < all(&best)) {
            // Would another way do, with a second move after it? The cheapest ones first.
            let mut order: Vec<usize> = (0..ways.len()).filter(|&i| ways[i].1 > 0.0 && ways[i].0 < all(&best)).collect();
            order.sort_by(|&a, &b| ways[a].0.total_cmp(&ways[b].0).then(a.cmp(&b)));
            for i in order.into_iter().take(SECOND) {
                if ways[i].0 >= all(&best) {
                    break;
                }
                let (p0, a0, was_path) = &turns[i];
                for m in 0..9 {
                    let stick = Pilot { steer: (m % 3) as f32 - 1.0, climb: (m / 3) as f32 - 1.0, throttle: th, ..default() };
                    let (mut p, mut a) = (*p0, *a0);
                    let mut path = *was_path;
                    for x in path.iter_mut().skip(TURN + 1) {
                        let was = a.vel;
                        f.frame.step(&mut a, &stick, &pace);
                        p = edge(p + (was + a.vel) * 0.5 * DT);
                        *x = (p, a.vel);
                    }
                    let harm = ahead.harm(&path, land);
                    // A way that needs a second move is worth a little less than one that does not.
                    let w = (ways[i].0 + 0.15, harm, ways[i].2, ways[i].3);
                    if all(&w) < all(&best) {
                        best = w;
                    }
                }
            }
        }
        (best.2, all(&best), best.1, best.3)
    }
}

/// How fast a plane may still be when it is this far from where it wants to stand still.
pub fn stop_at(f: &Flight, far: f32) -> f32 {
    let b = f.frame.brake() * if far < 0.0 { 0.45 } else { 0.62 };
    let v = (2.0 * b * far.abs()).sqrt();
    v * far.signum()
}

/// Where a machine on the ground should go:
/// the best of the spots around it that it can reach.
pub fn best_spot(here: Vec2, step: f32, can: impl Fn(Vec2, Vec2) -> bool, worth: impl Fn(Vec2) -> f32) -> Vec2 {
    let mut best = (worth(here) + 0.05, here);
    for ring in 1..=2 {
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            let q = here + Vec2::new(a.cosine(), a.sine()) * step * ring as f32;
            let w = worth(q) - 0.04 * ring as f32;
            if w > best.0 && can(here, q) {
                best = (w, q);
            }
        }
    }
    best.1
}

/// The moves a plane may make next.
pub const MOVES: usize = 10;
/// What one of your planes may do next,
/// and how open each of those moves still is:
/// a move that a
/// shot on its way already takes care of needs no second one.
/// This way the machines cover for each
/// other without a word,
/// and leave as little room as they can.
#[derive(Clone, Copy, Debug)]
pub struct Moves {
    way: [Vec3; MOVES],
    open: [f32; MOVES],
}
impl Moves {
    pub fn of(m: &Mark, shots: &[Danger], terrain: &Terrain) -> Moves {
        let mut it = Moves { way: [m.vel; MOVES], open: [0.0; MOVES] };
        let half = hull_half();
        for k in 0..MOVES {
            // Going on as now is the likeliest. Then every mix of left, straight, right and up, level, down.
            let mut w = 2.0;
            if k > 0 {
                let (x, z) = ((k as i32 - 1) % 3 - 1, (k as i32 - 1) / 3 - 1);
                it.way[k] = Vec3::new(x as f32 * t::STEER_SPEED * 0.8, m.vel.y, z as f32 * t::CLIMB_SPEED * 0.8);
                w = if x == 0 && z == 0 { 1.2 } else { 0.8 };
            }
            let p = m.at + it.way[k] * 0.7;
            if p.x.abs() > t::EDGE + 4.0 || p.z > t::CEILING + 4.0 || p.z < terrain.surface(p.truncate()) + 2.0 {
                // There is no room for that.
                w *= 0.2;
            }
            let at = m.at + (m.vel - it.way[k]) * m.lag;
            for s in shots {
                let d = (s.at - at) / (half + s.room);
                let v = (s.vel - it.way[k]) / (half + s.room);
                let time = (-d.dot(v) / v.length_squared().max(1e-6)).clamp(0.0, 1.8);
                w *= 1.0 - 0.8 * near(d + v * time);
            }
            it.open[k] = w;
        }
        it
    }
    /// Where the plane is after that long if it makes this move.
    fn place(&self, m: &Mark, k: usize, time: f32) -> Vec3 {
        let p = m.at + self.way[k] * time + (m.vel - self.way[k]) * m.lag * (1.0 - (-time / m.lag).expo());
        let side = t::edge(p.z);
        Vec3::new(p.x.clamp(-side, side), p.y, p.z.min(t::CEILING))
    }
    /// Where a burst after that long catches the most moves:
    /// a place,
    /// and the share it catches.
    pub fn burst(&self, m: &Mark, time: f32, reach: f32) -> Vec3 {
        let spots: [Vec3; MOVES] = std::array::from_fn(|k| self.place(m, k, time));
        let worth = |p: Vec3| (0..MOVES).map(|k| self.open[k] * near((spots[k] - p) / reach)).sum::<f32>();
        let mut best = (f32::MIN, m.at);
        for p in spots {
            let w = worth(p);
            if w > best.0 {
                best = (w, p);
            }
        }
        best.1
    }
    /// Ways to fire,
    /// best first:
    /// how much of the moves the load catches,
    /// when it meets the plane,
    /// where,
    /// and which way
    /// to point the gun.
    /// `fan` is how many shots leave side by side.
    pub fn ways(&self, from: Vec3, speed: f32, own: Vec3, m: &Mark, fan: u32) -> Vec<(f32, f32, Vec3, Vec3)> {
        let half = hull_half();
        let meets: [Option<(f32, Vec3, Vec3)>; MOVES] = std::array::from_fn(|k| meet_turning(from, speed, own, m, self.way[k]));
        let all: f32 = self.open.iter().sum::<f32>().max(1e-3);
        let mut list: Vec<(f32, f32, Vec3, Vec3)> = Vec::with_capacity(MOVES);
        // Where the plane is when a shot at each of its moves gets there.
        let there: [Option<(f32, Vec3)>; MOVES] = std::array::from_fn(|k| meets[k].map(|(time, ..)| (time, self.place(m, k, time))));
        let fan = fan.max(1);
        for (when, spot, way) in meets.iter().flatten() {
            let side = |i: u32| {
                let a = (i as f32 - (fan - 1) as f32 * 0.5) * t::FAN.to_radians();
                if a == 0.0 { *way } else { Quat::from_xyzw(0.0, 0.0, (a * 0.5).sine(), (a * 0.5).cosine()) * *way }
            };
            let mut most = [0.0f32; MOVES];
            for i in 0..fan {
                let go = side(i) * speed + own;
                for (most, there) in most.iter_mut().zip(&there) {
                    if let Some((time, at)) = there {
                        *most = most.max(near((from + go * *time - *at) / half));
                    }
                }
            }
            let sum: f32 = (0..MOVES).filter(|&k| there[k].is_some()).map(|k| self.open[k] * most[k]).fold(0.0, |a, b| a + b);
            list.push((sum / all, *when, *spot, *way));
        }
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        list
    }
}
/// Half the size of the part of a plane that shots can hit.
fn hull_half() -> Vec3 {
    Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE
}
/// 1 in the middle,
/// 0 at the edge and outside.
fn near(p: Vec3) -> f32 {
    (1.15 - p.length_squared()).clamp(0.0, 1.0)
}

/// Shots per hull of a mark that a machine could take,
/// and how soon:
/// who to shoot at first.
pub fn prefer(m: &Mark, time: f32, harm: f32, now: bool) -> f32 {
    let bite = (harm / m.hull.max(1.0)).min(1.0);
    // Close targets have less time to get away; a target under fire from others has less room.
    (0.35 + bite) / (0.45 + time) * (1.0 + 0.12 * m.busy.min(3) as f32) * if now { 1.12 } else { 1.0 } * if m.gold && time < t::GOLD_SOON { t::GOLD_LURE } else { 1.0 }
}

/// Everything a brain on your side wants to know about the enemy's machines.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub who: Entity,
    pub id: u32,
    pub kind: super::foes::FoeKind,
    pub at: Vec3,
    pub vel: Vec3,
    pub size: f32,
    pub hull: f32,
    /// It is on fire,
    /// and will burn up without another shot.
    pub doomed: bool,
    /// What it pays when it breaks.
    pub gold: u32,
    /// The plane it is after.
    pub mark: u32,
    /// Where a rival's weapon reaches right now,
    /// as `Foe::front` says.
    pub front: Option<(Kind, f32, f32, f32)>,
}
pub fn seen<'a>(foes: impl Iterator<Item = (Entity, &'a Foe, &'a Body)>, scroll: f32) -> Vec<Seen> {
    let mut v: Vec<Seen> = foes
        .filter(|(_, f, b)| f.hull > 0.0 && (-60.0..230.0).contains(&(b.pos.y - scroll)))
        .map(|(who, f, b)| Seen { who, id: b.id, kind: f.kind, at: b.pos, vel: f.vel, size: f.stats().size, hull: f.hull, doomed: f.burns.rest() >= f.hull, gold: f.gold(), mark: f.mark, front: f.front() })
        .collect();
    v.sort_unstable_by_key(|x| x.id);
    v
}

/// Machines that a plane of yours should keep away from.
/// What flies at it is in `Ahead`.
pub fn bodies(foes: &[Seen]) -> Vec<Danger> {
    use super::foes::FoeKind;
    let mut v = Vec::new();
    for f in foes {
        let (room, harm) = match f.kind {
            FoeKind::Mine => (Vec3::splat(t::MINE_NEAR + 3.0), t::MINE.shot_damage),
            FoeKind::Seeker => continue,
            k => (Vec3::splat(k.stats().size * k.stats().hit * 0.62 + t::PLANE_SIZE * 0.42 + 4.0), RAM),
        };
        // Past a mine there is always room, as long as it is not too close: nobody waits for them to go away.
        v.push(Danger { at: f.at, vel: f.vel, room, harm, body: true, shy: if f.kind == FoeKind::Mine { t::MINE_SHY } else { 0.5 } });
        if let FoeKind::Rival(k) = f.kind {
            if let Some((_, long)) = k.arm().arc(&super::Upgrades::default()) {
                // A blade: stay out of its reach, or above or below it.
                v.push(Danger { at: f.at, vel: f.vel, room: Vec3::new(long + 4.0, long + 4.0, 11.0), harm: f.kind.stats().shot_damage, body: true, shy: 0.5 });
            }
        }
    }
    v
}
/// Cost of being where a rival's weapon reaches.
pub fn glare(foes: &[Seen], p: Vec3) -> f32 {
    let mut sum = 0.0;
    for f in foes {
        if let Some((kind, yaw, cone, reach)) = f.front {
            // As seen from its seat.
            let d = Quat::from_rotation_z(-yaw) * (p - f.at);
            let near = (1.0 - (d.length() - reach) / 9.0).clamp(0.0, 1.0);
            if near > 0.0 {
                sum += kind.arm().covers(Vec3::ZERO, d, t::PLANE_SIZE * 0.7, cone, [0; 3]) * near * 1.6;
            }
        }
    }
    sum
}

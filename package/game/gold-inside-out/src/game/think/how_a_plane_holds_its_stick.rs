//! How a plane holds its stick:
//! flying each way,
//! scoring it,
//! and picking the best.
//!
//! What:
//!     `Flight` holds the place,
//!     air state and frame of a plane on its way,
//!     `ROOM` and `CRASH` name the closest the computer flies to the land and the cost of ending in it,
//!     `throttle` and `throttle_to` choose the throttle for a speed,
//!     `steer` tries each stick with the plane's own flight rules and returns the best one,
//!     `stop_at` gives the speed to brake down to for a distance,
//!     and `best_spot` picks the best reachable spot for a ground machine.
//! Why:
//!     The second plane and the bot fly your planes by the same rules you do,
//!     and their choices must be the same from one step to the next.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Flight = { at, air, frame }; function steer(...): [Pilot, number]; ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/think.rs` into this file:
///     the plane `Plane`,
///     the air state `Air`,
///     the frame `Frame`,
///     the pilot `Pilot`,
///     the body `Body`,
///     the upgrades `Upgrades`,
///     the land `Terrain` and the ahead `Ahead`,
///     `LOOK`,
///     `Path`,
///     the danger `Danger` and the scoring `risk`,
///     `RAM`,
///     and the tuning table `t`.
/// Why:
///     Trying a stick steps the real flight rules over the real land with the real dangers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from './index';
/// ```
use super::*;

/// A plane on its way.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// Where the plane is now.
    pub at: Vec3,
    /// Its air state,
    /// its speed and the stick it holds.
    pub air: Air,
    /// The flight numbers of this step,
    /// from the plane and its upgrades.
    pub frame: Frame,
}

/// What:
///     The `impl Flight` block makes a flight view from one of your planes,
///     its body and its upgrades.
/// Why:
///     The bot,
///     the wingman and landing all read a plane the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Flight.of(plane, body, up)
/// ```
impl Flight {
    /// What:
    ///     `of(p, b, up)` returns the flight view of plane `p` at the place of body `b`.
    /// Why:
    ///     The flight view takes the plane's air state and its frame from one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flightOf(p: Plane, b: Body, up: Upgrades): Flight;
    /// ```
    pub fn of(p: &Plane, b: &Body, up: &Upgrades) -> Self {
        return Flight { at: b.pos, air: p.air, frame: Frame::of(p, up) }
    }
}

/// Closest a plane flown by the computer goes to the land.
pub const ROOM: f32 = 3.4;

/// Cost of a course that ends in the land.
const CRASH: f32 = 400.0;

/// The throttle that brings the plane to a speed and keeps it there.
pub fn throttle(f: &Flight, speed: f32) -> f32 {
    return throttle_to(&f.air, speed)
}

/// What:
///     `throttle_to(air, speed)` returns the stick for the throttle:
///     0 when the engine already holds the speed,
///     1 when the plane is slower than the speed,
///     and -1 when it is faster.
/// Why:
///     A plane that needs no change of throttle flies calmer and cheaper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function throttleTo(air: Air, speed: number): number;
/// ```
pub fn throttle_to(air: &Air, speed: f32) -> f32 {
    let gap = speed - air.vel.y;
    if (air.hold - speed).abs() < 1.5 && gap.abs() < 9.0 {
        // The engine sees to the rest.
        return 0.0
    } else if gap >= 0.0 {
        return 1.0
    } else {
        return -1.0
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
    let beside = |d: &Danger| return d.harm >= RAM && (d.at - f.at).abs().cmplt(d.room + Vec3::new(4.0, 16.0, 4.0)).all();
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
    return (best.0, best.1)
}

/// Moments until a second move,
/// and how many ways with one are tried out.
const TURN: usize = 3;

/// How many of the cheapest ways are tried again with a second move after them.
const SECOND: usize = 14;

/// What:
///     `struct Trial` holds what one search for a stick is scored against:
///     the flight,
///     the land,
///     the goal,
///     the bodies to keep from,
///     what is ahead,
///     the cost of harm and any extra cost the caller adds.
/// Why:
///     One search tries many sticks against the same fixed conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trial = { f: Flight; land: Terrain; goal: Vec2; bodies: Danger[]; ahead: Ahead; hurt: number; extra: (p: Vec3) => number };
/// ```
struct Trial<'a, E: Fn(Vec3) -> f32> {
    /// The flight being steered.
    f: &'a Flight,
    /// The land it flies over.
    land: &'a Terrain,
    /// Where it wants to go,
    /// in x and z.
    goal: Vec2,
    /// What it must keep away from.
    bodies: &'a [Danger],
    /// What is on its way to hit it.
    ahead: &'a Ahead,
    /// What one point of harm costs in this search.
    hurt: f32,
    /// Extra cost the caller adds for a place along the way.
    extra: &'a E,
}

/// What:
///     The `impl Trial` block scores every stick with one throttle:
///     flying it for a while,
///     pulling up,
///     weighing the land,
///     the goal,
///     the harm and the extra cost,
///     and trying a second move where one is not enough.
/// Why:
///     Every stick is judged by the same cost,
///     so the choice is repeatable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Trial.prototype.best(throttle, usual)
/// ```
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
        /// The length of one trial step,
        /// the tick of what is ahead.
        const DT: f32 = super::ahead::TICK;
        let pace = f.frame.pace(DT);
        let glides = !f.frame.engine;
        let edge = |p: Vec3| {
            // The screen is narrower for a high plane.
            let half_width = t::edge(p.z);
            return Vec3::new(p.x.clamp(-half_width, half_width), p.y, p.z.min(t::CEILING))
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
                for (k, slot) in path.iter_mut().enumerate().skip(1).take(far) {
                    let was = a.vel;
                    f.frame.step(&mut a, &stick, &pace);
                    p = edge(p + (was + a.vel) * 0.5 * DT);
                    *slot = (p, a.vel);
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
                let (mut pulled_at, mut pulled_air) = turn;
                for k in TURN + 1..=26 {
                    let was = pulled_air.vel;
                    f.frame.step(&mut pulled_air, &out, &pace);
                    pulled_at = edge(pulled_at + (was + pulled_air.vel) * 0.5 * DT);
                    let room = pulled_at.z - land.top(pulled_at.x, pulled_at.y);
                    if room < ROOM && hit > 8.0 {
                        hit = k as f32 * DT;
                    }
                    low = low.min(room);
                    if (pulled_at.y - f.at.y).abs() > 150.0 {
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
        let ahead = if calm { default() } else { self.ahead.near(turns.iter().map(|x| return &x.2)) };
        if !ahead.clear() {
            for (w, turn) in ways.iter_mut().zip(&turns).filter(|(w, _)| return w.0 <= CRASH) {
                w.1 = ahead.harm(&turn.2, land);
            }
        }
        let all = |w: &(f32, f32, Pilot, f32)| return w.0 + w.1 * self.hurt;
        let mut best = ways.iter().copied().reduce(|a, b| if all(&b) < all(&a) { return b } else { return a }).unwrap();
        if best.1 > 0.0 || ways.iter().any(|w| return w.1 > 0.0 && w.0 + 0.4 < all(&best)) {
            // Would another way do, with a second move after it? The cheapest ones first.
            let mut order: Vec<usize> = (0..ways.len()).filter(|&i| return ways[i].1 > 0.0 && ways[i].0 < all(&best)).collect();
            order.sort_by(|&a, &b| return ways[a].0.total_cmp(&ways[b].0).then(a.cmp(&b)));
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
        return (best.2, all(&best), best.1, best.3)
    }
}

/// How fast a plane may still be when it is this far from where it wants to stand still.
pub fn stop_at(f: &Flight, far: f32) -> f32 {
    let b = f.frame.brake() * if far < 0.0 { 0.45 } else { 0.62 };
    let v = (2.0 * b * far.abs()).sqrt();
    return v * far.signum()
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
    return best.1
}

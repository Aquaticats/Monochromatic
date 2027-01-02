//! What a pilot who looks sees coming:
//! every shot,
//! beam,
//! missile and mine around it,
//! followed from
//! moment to moment for as long as it matters.
//! Each way to fly on is held against that,
//! so a plane
//! slips between two shots,
//! turns back when a beam has led it,
//! or brakes and lets one pass in front.
//! It knows only what is on the screen,
//! and how the enemy's weapons work.
/// What:
///     `use super::foes::{Foe, FoeKind, turn_to};` brings three names from `src/game/foes.rs`.
///     `Foe` is the Bevy component of one enemy machine,
///     `FoeKind` is the enum that names its kind,
///     and `turn_to` turns one direction towards another by at most an angle,
///     saying how far it still is.
/// Why:
///     `Ahead::see` reads the position and aim of every enemy machine,
///     and `What::meets` turns a missile or a prism's aim with `turn_to`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Foe, FoeKind, turnTo } from './foes';
/// ```
use super::foes::{Foe, FoeKind, turn_to};
/// What:
///     `use super::weapons::{Shot, Sort};` brings two names from `src/game/weapons.rs`.
///     `Shot` is the Bevy component of one projectile with its sort,
///     movement,
///     harm and lifetime.
///     `Sort` is the enum that says how that projectile moves and bursts.
/// Why:
///     `Ahead::see` follows each enemy shot by its sort,
///     so its path matches the real one,
///     and dies when the rules would remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shot, Sort } from './weapons';
/// ```
use super::weapons::{Shot, Sort};
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the `Body` component with a thing's place and number,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     and the names imported there from Bevy's prelude,
///     such as `Entity` and `Vec3`.
/// Why:
///     The look ahead reads bodies and terrain to test whether a shot crosses the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::maths::Same;` brings the `Same` trait from `src/maths.rs`,
///     which gives `f32` the deterministic `sine`,
///     `cosine` and other curve functions of the game.
/// Why:
///     `from_plane` banks the plane with `sine` and `cosine`,
///     so the hit test gives the same answer on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Same } from '../maths';
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     The look ahead sizes its trails and hit tests from those shared numbers,
///     such as the plane's width,
///     the bank on a turn and the prism's reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;

/// How far ahead it thinks:
/// this many moments of this many seconds.
pub const TICK: f32 = 0.1;
/// What:
///     `LOOK` is how many moments ahead a pilot follows what is coming,
///     14 moments of `TICK` seconds each,
///     which is 1.4 seconds.
/// Why:
///     A path and every threat trail are fixed arrays of `LOOK + 1` places,
///     so the pilot can look a fixed short time ahead without growing memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK = 14; // moments, TICK seconds each
/// ```
pub const LOOK: usize = 14;
/// Where the plane is and how it moves,
/// now and after each moment.
pub type Path = [(Vec3, Vec3); LOOK + 1];
/// How far behind its plane a pilot sees:
/// the lower edge of the screen,
/// about.
const BEHIND: f32 = 70.0;
/// Room that a pilot leaves between a shot and its plane.
const SPARE: f32 = 0.9;

/// What:
///     `What` says how one threat of the enemy moves and how it hurts a plane.
/// Why:
///     Each kind of weapon needs its own prediction,
///     so `What` tells apart a shot that flies straight,
///     one that bursts after a time,
///     one that follows a plane,
///     a prism's beam and a floating mine,
///     and `What::meets` asks each one how sure a hit is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type What =
///   | { kind: 'Flies'; at: Vec3[]; last: number }
///   | { kind: 'Bursts'; at: Vec3[]; last: number; blast: number }
///   | { kind: 'Follows'; at: Vec3; way: Vec3; speed: number; top: number; turn: number; last: number }
///   | { kind: 'Burns'; eye: Vec3; aim: Vec3; left: number }
///   | { kind: 'Floats'; at: Vec3; vel: Vec3; near: number };
/// ```
#[derive(Clone, Debug)]
enum What {
    /// Goes its way whatever you do:
    /// where it is after each moment,
    /// and for how many of them it lasts.
    Flies { /** Where it is now and after each moment in game units */ at: [Vec3; LOOK + 1], /** How many moments it lasts up to LOOK */ last: usize },
    /// Bursts after some moments,
    /// or when you come close.
    Bursts { /** Where it is now and after each moment in game units */ at: [Vec3; LOOK + 1], /** How many moments it lasts up to LOOK */ last: usize, /** How far its blast reaches in game units */ blast: f32 },
    /// Follows you:
    /// its nose,
    /// its speed and how that grows,
    /// how fast it turns (in radians a second),
    /// and how
    /// many moments it lasts.
    Follows { /** Where it is now in game units */ at: Vec3, /** Which way its nose points */ way: Vec3, /** How fast it goes now in game units a second */ speed: f32, /** The speed it gets as fast as in game units a second */ top: f32, /** How fast it turns in radians a second */ turn: f32, /** How many moments it lasts up to LOOK */ last: usize },
    /// A prism:
    /// its eye,
    /// where it looks,
    /// and the seconds until everything along that line burns.
    Burns { /** Where the prism's eye is in game units */ eye: Vec3, /** Which way the prism looks now */ aim: Vec3, /** Seconds until the beam burns */ left: f32 },
    /// Goes off when you come this close.
    Floats { /** Where the mine is in game units */ at: Vec3, /** How it moves in game units a second */ vel: Vec3, /** How close a plane has to come for it to go off in game units */ near: f32 },
}
/// What:
///     `Threat` is one danger that the enemy has on its way,
///     with the harm it would do if it hit.
/// Why:
///     The pilot ranks and sums everything coming at it by one harm number,
///     while `What` keeps the movement needed to test a hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Threat = { what: What; harm: number };
/// ```
#[derive(Clone, Debug)]
struct Threat {
    /// How it moves and what kind of hit it is.
    what: What,
    /// The harm it would do on a hit,
    /// as the rules count harm.
    harm: f32,
}
/// Everything of the enemy's that is on its way.
#[derive(Clone, Default, Debug)]
pub struct Ahead {
    /// The threats in sight now,
    /// in order of the body number of what made each one.
    list: Vec<Threat>,
}

/// What:
///     The `Ahead` methods build the list of threats a pilot can see,
///     narrow it to what comes near a way,
///     and measure the harm along a path.
/// Why:
///     A pilot calls these for every way it tries,
///     so the work here stays small and ordered the same everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Ahead {
///   static see(at: Vec3, terrain: Terrain, shots: Shot[], foes: Foe[]): Ahead { ... }
///   near(paths: Path[]): Ahead { ... }
///   clear(): boolean { ... }
///   harm(path: Path, terrain: Terrain): number { ... }
/// }
/// ```
impl Ahead {
    /// What there is to see for a plane that is here.
    pub fn see<'a>(at: Vec3, terrain: &Terrain, shots: impl Iterator<Item = (&'a Shot, &'a Body)>, foes: impl Iterator<Item = (&'a Foe, &'a Body)>) -> Ahead {
        let mut v: Vec<(u32, Threat)> = Vec::new();
        for (s, b) in shots.filter(|(s, _)| return s.foe) {
            if b.pos.distance_squared(at) > 170.0 * 170.0 || b.pos.y < at.y - BEHIND {
                continue;
            }
            let what = match s.sort {
                Sort::Missile { mark, fins, top, .. } if mark != 0 => What::Follows { at: b.pos, way: s.vel.normalize_or(-Vec3::Y), speed: s.vel.length(), top, turn: fins.to_radians(), last: moments(s.life) },
                _ => {
                    // Until its time is up, or it meets the land.
                    let (life, blast) = if let Sort::Shell { fuse, blast } = s.sort { (fuse, blast) } else { (s.life, 0.0) };
                    let drag = if matches!(s.sort, Sort::Flame { .. }) { t::FLAME_DRAG } else { 0.0 };
                    let (mut place, mut velocity) = (b.pos, s.vel);
                    let mut list = [place; LOOK + 1];
                    let mut last = moments(life);
                    for (k, slot) in list.iter_mut().enumerate().skip(1) {
                        let was = velocity;
                        velocity.z -= s.drop * TICK;
                        velocity *= 1.0 - drag * TICK;
                        place += (was + velocity) * 0.5 * TICK;
                        *slot = place;
                        if k <= last && place.z < terrain.surface(place.truncate()) {
                            last = k;
                        }
                    }
                    if blast > 0.0 { What::Bursts { at: list, last, blast } } else { What::Flies { at: list, last } }
                }
            };
            // A puff of flame lights the plane, and it burns on.
            let harm = if let Sort::Flame { burn, .. } = s.sort { s.damage + burn * 0.25 } else { s.damage };
            v.push((b.id, Threat { what, harm }));
        }
        for (f, b) in foes {
            if b.pos.distance_squared(at) > 190.0 * 190.0 || b.pos.y < at.y - BEHIND {
                continue;
            }
            let threat = match f.kind {
                FoeKind::Prism { .. } if f.charge > 0.0 => Threat { what: What::Burns { eye: b.pos, aim: f.aim, left: t::BEAM_CHARGE - f.charge }, harm: t::PRISM.shot_damage },
                FoeKind::Seeker => Threat { what: What::Follows { at: b.pos, way: f.aim, speed: t::SEEKER.speed, top: t::SEEKER.speed, turn: t::SEEKER.turn.to_radians(), last: moments(t::SEEKER_TIME - f.age) }, harm: t::SEEKER.shot_damage },
                FoeKind::Mine => Threat { what: What::Floats { at: b.pos, vel: f.vel, near: t::MINE_NEAR + 1.5 }, harm: t::MINE.shot_damage * 0.7 },
                _ => continue,
            };
            v.push((b.id, threat));
        }
        // In order of arrival, so that sums come out the same everywhere.
        v.sort_unstable_by_key(|x| return x.0);
        return Ahead { list: v.into_iter().map(|x| return x.1).collect() }
    }
    /// Only what comes near one of these ways,
    /// or near anything between them.
    /// The rest does no harm.
    pub fn near<'a>(&self, paths: impl Iterator<Item = &'a Path>) -> Ahead {
        let mut room = [(Vec3::MAX, Vec3::MIN); LOOK + 1];
        for path in paths {
            for (r, (p, _)) in room.iter_mut().zip(path) {
                *r = (r.0.min(*p), r.1.max(*p));
            }
        }
        // How far something is from all of it at one moment.
        let off = |k: usize, p: Vec3| return (p - p.clamp(room[k].0, room[k].1)).length();
        let wide = Vec3::from(t::SHOT_HIT).max_element() * t::PLANE_SIZE + SPARE;
        let comes = |x: &Threat| match &x.what {
            What::Flies { at, last } => return (1..=*last).any(|k| {
                let step = (at[k] - at[k - 1]).length();
                return off(k, at[k]) < wide * 1.4 + step + 14.0
            }),
            What::Bursts { at, last, blast } => return (1..=*last).any(|k| return off(k, at[k]) < blast + 6.0),
            What::Floats { at, vel, near } => return (1..=LOOK).any(|k| return off(k, *at + *vel * (k as f32 * TICK)) < near + 7.0),
            What::Follows { .. } | What::Burns { .. } => return true,
        };
        return Ahead { list: self.list.iter().filter(|x| return comes(x)).cloned().collect() }
    }
    /// What:
    ///     `clear` says whether nothing is coming at the plane at all.
    /// Why:
    ///     A pilot that sees no threat can fly straight to where it wants to be,
    ///     without the work of dodging.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clear(): boolean { return this.list.length === 0; }
    /// ```
    pub fn clear(&self) -> bool {
        return self.list.is_empty()
    }
    /// The harm on a way:
    /// what hits,
    /// and a little for what nearly does.
    /// What is still far off counts less:
    /// there is time to think again.
    pub fn harm(&self, path: &Path, terrain: &Terrain) -> f32 {
        return self.list.iter().map(|x| return x.harm * x.what.meets(path, terrain)).sum()
    }
}

/// What:
///     `moments` turns a time in seconds into the number of `TICK` moments it covers,
///     rounded up,
///     and at most `LOOK`.
/// Why:
///     Every threat stores how long it lasts as a count of moments,
///     so the count fits the fixed path arrays and never runs past the look ahead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moments(seconds: number): number {
///   return Math.min(Math.ceil(seconds / TICK), LOOK);
/// }
/// ```
fn moments(seconds: f32) -> usize {
    return ((seconds / TICK).ceil().max(0.0) as usize).min(LOOK)
}
/// How sure a hit after so many moments is.
fn sure(k: usize) -> f32 {
    return 1.0 - 0.5 * k as f32 / LOOK as f32
}
/// 1 for a hit,
/// less for a near miss.
/// `near` is the distance as a share of the size of what is hit.
fn close(near: f32) -> f32 {
    if near < 1.0 { return 1.0 } else { return (1.0 - (near - 1.0) / 0.35).max(0.0) * 0.4 }
}
/// Seen from a plane that leans into its turn,
/// as shares of its size.
fn from_plane(d: Vec3, vel: Vec3, more: f32) -> Vec3 {
    let bank = (vel.x / t::STEER_SPEED).clamp(-1.0, 1.0) * t::BANK.to_radians();
    let (s, c) = (bank.sine(), bank.cosine());
    return Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c) / (Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE + more)
}
/// The least distance between two moments,
/// when what is at `a` first is at `b` after.
fn least(a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let k = (-a.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    return (a + d * k).length()
}

/// What:
///     The `What` methods say how surely a threat hits a plane that flies a path.
/// Why:
///     The pilot tries several ways to fly,
///     and each threat must give a hit score for every path so the ways can be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface What {
///   meets(path: Path, terrain: Terrain): number;
/// }
/// ```
impl What {
    /// How surely it hits a plane that flies this way,
    /// from 0 to 1.
    fn meets(&self, path: &Path, terrain: &Terrain) -> f32 {
        let mut most = 0.0f32;
        match self {
            What::Flies { at, last } => {
                let mut a = from_plane(at[0] - path[0].0, path[0].1, SPARE);
                for k in 1..=*last {
                    let b = from_plane(at[k] - path[k].0, path[k].1, SPARE);
                    let near = least(a, b);
                    if near < 1.35 {
                        most = most.max(close(near) * sure(k));
                    }
                    a = b;
                }
            }
            What::Bursts { at, last, blast } => {
                for k in 1..=*last {
                    let d = at[k].distance(path[k].0);
                    if d < blast * 0.5 || k == *last {
                        most = ((blast + 2.0 - d) / 3.0).clamp(0.0, 1.0) * (1.0 - 0.6 * d / blast).max(0.4) * sure(k);
                        break;
                    }
                }
            }
            What::Follows { at, way, speed, top, turn, last } => {
                let (mut place, mut heading, mut pace) = (*at, *way, *speed);
                let mut a = from_plane(place - path[0].0, path[0].1, SPARE);
                for (k, &(to, own)) in path.iter().enumerate().take(*last + 1).skip(1) {
                    let time = (to.distance(place) / pace.max(30.0)).min(1.6);
                    heading = turn_to(heading, (to + own * time - place).normalize_or(heading), turn * TICK).0;
                    pace += (top - pace).clamp(-60.0, t::MISSILE_PUSH) * TICK;
                    place += heading * pace * TICK;
                    let b = from_plane(place - to, own, SPARE);
                    let near = least(a, b);
                    if near < 1.35 {
                        most = most.max(close(near) * sure(k));
                    }
                    a = b;
                    if place.z < terrain.surface(place.truncate()) {
                        break;
                    }
                }
            }
            What::Burns { eye, aim, left } => {
                // It leads you, as fast as its eye can turn, up to the moment it burns.
                let (mut looking, mut seconds_left) = (*aim, *left);
                let mut k = 0;
                while seconds_left > 0.0 && k < LOOK {
                    let dt = seconds_left.min(TICK);
                    k += 1;
                    let (p, v) = path[k];
                    seconds_left -= dt;
                    let lead = p + v * seconds_left;
                    let spot = lead.with_x(lead.x.clamp(-t::EDGE, t::EDGE)).with_z(lead.z.min(t::CEILING));
                    looking = turn_to(looking, (spot - *eye).normalize_or(-Vec3::Y), (t::PRISM.turn * dt).to_radians()).0;
                }
                if seconds_left <= 0.0 {
                    let (p, v) = path[k];
                    let d = p - *eye;
                    let along = d.dot(looking);
                    if (0.0..t::PRISM.range * 1.15).contains(&along) {
                        let near = from_plane(*eye + looking * along - p, v, t::BEAM_WIDE * 0.5 + SPARE).length();
                        if near < 1.6 && super::think::clear(terrain, *eye + looking * 5.0, p, 0.0) {
                            // What it does at the last moment nobody can take back: more room for that.
                            most = if near < 1.0 { 1.0 } else { (1.6 - near) / 0.6 * 0.6 };
                        }
                    }
                }
            }
            What::Floats { at, vel, near } => {
                for (k, &(place, _)) in path.iter().enumerate().skip(1) {
                    let far = (*at + *vel * (k as f32 * TICK)).distance(place);
                    if far < near + 3.0 {
                        most = most.max(if far < *near { 1.0 } else { (near + 3.0 - far) / 3.0 * 0.5 } * sure(k));
                    }
                }
            }
        }
        return most
    }
}

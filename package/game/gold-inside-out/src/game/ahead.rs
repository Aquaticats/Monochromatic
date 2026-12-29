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
use super::foes::{Foe, FoeKind, turn_to};
use super::weapons::{Shot, Sort};
use super::*;
use crate::maths::Same;
use crate::tuning as t;

/// How far ahead it thinks:
/// this many moments of this many seconds.
pub const TICK: f32 = 0.1;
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

#[derive(Clone, Debug)]
enum What {
    /// Goes its way whatever you do:
    /// where it is after each moment,
    /// and for how many of them it lasts.
    Flies { at: [Vec3; LOOK + 1], last: usize },
    /// Bursts after some moments,
    /// or when you come close.
    Bursts { at: [Vec3; LOOK + 1], last: usize, blast: f32 },
    /// Follows you:
    /// its nose,
    /// its speed and how that grows,
    /// how fast it turns (in radians a second),
    /// and how
    /// many moments it lasts.
    Follows { at: Vec3, way: Vec3, speed: f32, top: f32, turn: f32, last: usize },
    /// A prism:
    /// its eye,
    /// where it looks,
    /// and the seconds until everything along that line burns.
    Burns { eye: Vec3, aim: Vec3, left: f32 },
    /// Goes off when you come this close.
    Floats { at: Vec3, vel: Vec3, near: f32 },
}
#[derive(Clone, Debug)]
struct Threat {
    what: What,
    harm: f32,
}
/// Everything of the enemy's that is on its way.
#[derive(Clone, Default, Debug)]
pub struct Ahead {
    list: Vec<Threat>,
}

impl Ahead {
    /// What there is to see for a plane that is here.
    pub fn see<'a>(at: Vec3, terrain: &Terrain, shots: impl Iterator<Item = (&'a Shot, &'a Body)>, foes: impl Iterator<Item = (&'a Foe, &'a Body)>) -> Ahead {
        let mut v: Vec<(u32, Threat)> = Vec::new();
        for (s, b) in shots.filter(|(s, _)| s.foe) {
            if b.pos.distance_squared(at) > 170.0 * 170.0 || b.pos.y < at.y - BEHIND {
                continue;
            }
            let what = match s.sort {
                Sort::Missile { mark, fins, top, .. } if mark != 0 => What::Follows { at: b.pos, way: s.vel.normalize_or(-Vec3::Y), speed: s.vel.length(), top, turn: fins.to_radians(), last: moments(s.life) },
                _ => {
                    // Until its time is up, or it meets the land.
                    let (life, blast) = if let Sort::Shell { fuse, blast } = s.sort { (fuse, blast) } else { (s.life, 0.0) };
                    let drag = if matches!(s.sort, Sort::Flame { .. }) { t::FLAME_DRAG } else { 0.0 };
                    let (mut p, mut v) = (b.pos, s.vel);
                    let mut list = [p; LOOK + 1];
                    let mut last = moments(life);
                    for k in 1..=LOOK {
                        let was = v;
                        v.z -= s.drop * TICK;
                        v *= 1.0 - drag * TICK;
                        p += (was + v) * 0.5 * TICK;
                        list[k] = p;
                        if k <= last && p.z < terrain.surface(p.truncate()) {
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
        v.sort_unstable_by_key(|x| x.0);
        Ahead { list: v.into_iter().map(|x| x.1).collect() }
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
        let off = |k: usize, p: Vec3| (p - p.clamp(room[k].0, room[k].1)).length();
        let wide = Vec3::from(t::SHOT_HIT).max_element() * t::PLANE_SIZE + SPARE;
        let comes = |x: &Threat| match &x.what {
            What::Flies { at, last } => (1..=*last).any(|k| {
                let step = (at[k] - at[k - 1]).length();
                off(k, at[k]) < wide * 1.4 + step + 14.0
            }),
            What::Bursts { at, last, blast } => (1..=*last).any(|k| off(k, at[k]) < blast + 6.0),
            What::Floats { at, vel, near } => (1..=LOOK).any(|k| off(k, *at + *vel * (k as f32 * TICK)) < near + 7.0),
            What::Follows { .. } | What::Burns { .. } => true,
        };
        Ahead { list: self.list.iter().filter(|x| comes(x)).cloned().collect() }
    }
    pub fn clear(&self) -> bool {
        self.list.is_empty()
    }
    /// The harm on a way:
    /// what hits,
    /// and a little for what nearly does.
    /// What is still far off counts less:
    /// there is time to think again.
    pub fn harm(&self, path: &Path, terrain: &Terrain) -> f32 {
        self.list.iter().map(|x| x.harm * x.what.meets(path, terrain)).sum()
    }
}

fn moments(seconds: f32) -> usize {
    ((seconds / TICK).ceil().max(0.0) as usize).min(LOOK)
}
/// How sure a hit after so many moments is.
fn sure(k: usize) -> f32 {
    1.0 - 0.5 * k as f32 / LOOK as f32
}
/// 1 for a hit,
/// less for a near miss.
/// `near` is the distance as a share of the size of what is hit.
fn close(near: f32) -> f32 {
    if near < 1.0 { 1.0 } else { (1.0 - (near - 1.0) / 0.35).max(0.0) * 0.4 }
}
/// Seen from a plane that leans into its turn,
/// as shares of its size.
fn from_plane(d: Vec3, vel: Vec3, more: f32) -> Vec3 {
    let bank = (vel.x / t::STEER_SPEED).clamp(-1.0, 1.0) * t::BANK.to_radians();
    let (s, c) = (bank.sine(), bank.cosine());
    Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c) / (Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE + more)
}
/// The least distance between two moments,
/// when what is at `a` first is at `b` after.
fn least(a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let k = (-a.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + d * k).length()
}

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
                let (mut p, mut way, mut speed) = (*at, *way, *speed);
                let mut a = from_plane(p - path[0].0, path[0].1, SPARE);
                for k in 1..=*last {
                    let (to, own) = path[k];
                    let time = (to.distance(p) / speed.max(30.0)).min(1.6);
                    way = turn_to(way, (to + own * time - p).normalize_or(way), turn * TICK).0;
                    speed += (top - speed).clamp(-60.0, t::MISSILE_PUSH) * TICK;
                    p += way * speed * TICK;
                    let b = from_plane(p - path[k].0, path[k].1, SPARE);
                    let near = least(a, b);
                    if near < 1.35 {
                        most = most.max(close(near) * sure(k));
                    }
                    a = b;
                    if p.z < terrain.surface(p.truncate()) {
                        break;
                    }
                }
            }
            What::Burns { eye, aim, left } => {
                // It leads you, as fast as its eye can turn, up to the moment it burns.
                let (mut aim, mut left) = (*aim, *left);
                let mut k = 0;
                while left > 0.0 && k < LOOK {
                    let dt = left.min(TICK);
                    k += 1;
                    let (p, v) = path[k];
                    left -= dt;
                    let spot = p + v * left;
                    let spot = spot.with_x(spot.x.clamp(-t::EDGE, t::EDGE)).with_z(spot.z.min(t::CEILING));
                    aim = turn_to(aim, (spot - *eye).normalize_or(-Vec3::Y), (t::PRISM.turn * dt).to_radians()).0;
                }
                if left <= 0.0 {
                    let (p, v) = path[k];
                    let d = p - *eye;
                    let along = d.dot(aim);
                    if (0.0..t::PRISM.range * 1.15).contains(&along) {
                        let near = from_plane(*eye + aim * along - p, v, t::BEAM_WIDE * 0.5 + SPARE).length();
                        if near < 1.6 && super::think::clear(terrain, *eye + aim * 5.0, p, 0.0) {
                            // What it does at the last moment nobody can take back: more room for that.
                            most = if near < 1.0 { 1.0 } else { (1.6 - near) / 0.6 * 0.6 };
                        }
                    }
                }
            }
            What::Floats { at, vel, near } => {
                for k in 1..=LOOK {
                    let far = (*at + *vel * (k as f32 * TICK)).distance(path[k].0);
                    if far < near + 3.0 {
                        most = most.max(if far < *near { 1.0 } else { (near + 3.0 - far) / 3.0 * 0.5 } * sure(k));
                    }
                }
            }
        }
        most
    }
}

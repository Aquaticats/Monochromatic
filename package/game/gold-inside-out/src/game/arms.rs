//! What each kind of plane fights with.
//! Everything that differs between them is here:
//! what
//! pulling the trigger does,
//! and how a plane of that kind fights when it flies itself.
mod blade;
mod bombs;
mod cannon;
mod gunship;
mod missiles;

pub use blade::{Blade, Swing};
pub use bombs::Bombs;
pub use cannon::Cannon;
pub use gunship::SideGuns;
pub use missiles::{Missiles, SITES, chase};

use super::foes::FoeKind;
use super::planes::{Kind, Plane};
use super::scars::Scar;
use super::sites::Sites;
use super::sights::{Gun, between, limit};
use super::think::{Seen, clear};
use super::weapons::{Shot, Sort};
use super::*;
use crate::maths::Same;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;

/// Something a weapon may be aimed at.
#[derive(Clone, Copy, Debug)]
pub struct Aimed {
    pub who: Entity,
    pub at: Vec3,
    pub vel: Vec3,
    pub size: f32,
    /// Its number and what is left of its hull.
    pub id: u32,
    pub hull: f32,
}
impl From<&Seen> for Aimed {
    fn from(f: &Seen) -> Self {
        Aimed { who: f.who, at: f.at, vel: f.vel, size: f.size, id: f.id, hull: f.hull }
    }
}

/// What a weapon works with when the trigger is pulled,
/// in a plane of yours or in the enemy's copy of it.
pub struct Gunner<'a> {
    pub terrain: &'a Terrain,
    pub sites: &'a Sites,
    pub list: &'a [Aimed],
    pub at: Vec3,
    /// How the plane moves and lies in the air,
    /// and which way is straight ahead.
    pub vel: Vec3,
    pub turn: Quat,
    pub mid: Vec3,
    /// Shots fired before this one.
    pub barrel: u32,
    /// The plane's number,
    /// and its shots left before this one.
    pub id: u32,
    pub left: u32,
    /// How far "Bombs" is,
    /// which every plane has.
    pub racks: usize,
    /// The plane you fly fires it.
    pub lead: bool,
    /// An enemy fires it,
    /// and it does this share of the harm that yours does.
    pub foe: bool,
    pub force: f32,
    /// Where the pilot points the guns,
    /// if anywhere.
    pub aim: Option<Vec3>,
    /// How far they can turn,
    /// in degrees.
    pub cone: f32,
    /// How far each of its three upgrades is,
    /// from 0.
    pub level: [usize; 3],
    pub dt: f32,
    /// What the plane weighs,
    /// where 1 is an empty one.
    pub weight: f32,
    /// What comes of it:
    /// shots on their way and where they start,
    /// harm done at once,
    /// and things
    /// to show.
    /// `struck` says that something was hit at once.
    pub shots: Vec<(Shot, Vec3)>,
    pub hits: Vec<Hit>,
    pub fx: Vec<Fx>,
    pub scars: Vec<Scar>,
    pub struck: bool,
    /// A blade that starts to swing.
    pub swing: Option<Swing>,
}
/// What firing once takes:
/// the time until the next shot,
/// shots and fuel from the load,
/// and a kick
/// that changes the plane's movement.
#[derive(Clone, Copy, Default, Debug)]
pub struct Spent {
    pub cool: f32,
    pub shots: u32,
    pub bombs: u32,
    pub fuel: f32,
    pub kick: Vec3,
}
impl Gunner<'_> {
    /// The way for a shot that flies straight on.
    fn line(&self, speed: f32, drop: f32, drag: f32, range: f32) -> Vec3 {
        Gun { at: self.at, own: self.vel, speed, drop, drag, range, mid: self.mid, half: self.cone }.point(self.aim, self.list)
    }
    /// A shot that leaves the plane at `way` and keeps the plane's own movement.
    fn shoot(&mut self, from: Vec3, way: Vec3, sort: Sort, damage: f32, life: f32, drop: f32) {
        self.shots.push((Shot { sort, vel: way + self.vel, damage: damage * self.force, life, drop, lead: self.lead, foe: self.foe }, from));
    }
    /// Harm something in the air at once.
    fn strike(&mut self, who: Entity, amount: f32, at: Vec3) {
        let amount = amount * self.force;
        self.hits.push(if self.foe { Hit::Plane { who, amount, cause: Cause::Shots } } else { Hit::Foe { who, amount, at, lead: self.lead } });
    }
}

/// What a plane that flies itself knows when it thinks about its weapon.
pub struct Look<'a> {
    pub p: &'a Plane,
    pub at: Vec3,
    pub up: &'a Upgrades,
    pub terrain: &'a Terrain,
    pub sites: &'a Sites,
    pub foes: &'a [Seen],
    /// This plane's shots that are on their way already:
    /// place,
    /// movement and harm.
    pub flying: Vec<(Vec3, Vec3, f32)>,
    /// Bombs of both planes:
    /// where they will land,
    /// and their harm.
    /// And missiles:
    /// after what,
    /// and theirs.
    pub falling: Vec<(Vec3, f32)>,
    pub chased: Vec<(u32, f32)>,
    /// Keep the last shots for machines that are close.
    pub thrifty: bool,
    /// There is more fuel on board than the way to a pad takes.
    pub spare: bool,
    /// The building that is to fall next.
    pub prime: Option<usize>,
    /// Where a weapon that has to touch a building gets at the walls of that one.
    pub grip: Option<Grip>,
    /// The other plane,
    /// which wants a side of its own.
    pub mate: Option<Vec3>,
}
/// How a building can be reached from its left and from its right:
/// how far from its middle the plane
/// has to be,
/// how high,
/// and how much room there is around that height.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grip {
    pub site: usize,
    pub kind: Kind,
    pub level: [usize; 3],
    pub sides: [Option<(f32, f32, f32)>; 2],
}
impl Look<'_> {
    /// Left (-1) or right (1) of a target:
    /// the side it is on already,
    /// unless the other plane is
    /// there or the valley ends.
    fn side_of(&self, x: &Target, away: f32) -> f32 {
        let room = |s: f32| (x.at.x + s * away).abs() <= t::EDGE - 4.0;
        let taken = |s: f32| self.mate.is_some_and(|m| (m.y - x.at.y).abs() < x.r + 30.0 && (m.x - x.at.x) * s > 0.0);
        let s = if self.at.x < x.at.x { -1.0 } else { 1.0 };
        if !room(s) && room(-s) || room(-s) && taken(s) && !taken(-s) { -s } else { s }
    }
    pub fn vel(&self) -> Vec3 {
        self.p.air.vel
    }
    /// Harm that will arrive at something of this size without another shot.
    fn coming(&self, at: Vec3, vel: Vec3, size: f32) -> f32 {
        let close = |s: &&(Vec3, Vec3, f32)| {
            let (d, v) = (at - s.0, vel - s.1);
            let time = (-d.dot(v) / v.length_squared().max(1e-3)).max(0.0);
            time > 0.0 && (d + v * time).length() < size + 1.5
        };
        self.flying.iter().filter(close).map(|s| s.2).sum()
    }
    fn gun(&self, speed: f32, drop: f32, range: f32, cone: f32) -> Gun {
        Gun { at: self.at, own: self.vel(), speed, drop, drag: 0.0, range, mid: Vec3::Y, half: cone }
    }
    /// How much a building matters,
    /// most of all the one that is to fall next.
    pub fn wants(&self, i: usize) -> f32 {
        worth_site(self.terrain.sites[i].kind) * if self.prime == Some(i) { PRIME } else { 1.0 }
    }
    /// Is this building worth a shot?
    fn site(&self, i: usize) -> bool {
        !self.thrifty && worth_site(self.terrain.sites[i].kind) > 0.0 && self.sites.standing(i)
    }
}

/// How much more the building matters that is to fall next.
pub const PRIME: f32 = 6.0;

/// Something to shoot at.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub at: Vec3,
    /// Half its width.
    pub r: f32,
    /// Lowest and highest place to hit it.
    pub low: f32,
    pub top: f32,
    pub building: bool,
}

/// How much it matters to get rid of something.
pub fn worth(k: FoeKind) -> f32 {
    match k {
        FoeKind::Crystal { .. } => 1.2,
        FoeKind::Tank => 1.0,
        FoeKind::Boat => 1.1,
        FoeKind::Wraith => 1.0,
        FoeKind::Scarab => 1.3,
        FoeKind::Mine => 1.2,
        FoeKind::Prism { .. } => 1.7,
        FoeKind::Golem => 1.5,
        FoeKind::Manta => 1.5,
        FoeKind::Seeker => 1.6,
        FoeKind::Rival(_) => 5.0,
    }
}
/// Is a mine close enough,
/// or so much in the way,
/// that it is time to shoot it?
pub fn looms(f: &Seen, at: Vec3, vel: Vec3) -> bool {
    let (d, v) = (f.at - at, f.vel - vel);
    let time = (-d.dot(v) / v.length_squared().max(1.0)).clamp(0.0, 2.5);
    (d + v * time).length() < t::MINE_NEAR * 2.6 || d.length() < 42.0
}
/// How much a pilot wants one gone:
/// for the harm it does,
/// and for the gold it pays,
/// if any.
pub fn value(f: &Seen) -> f32 {
    worth(f.kind) + f.gold as f32 / 120.0
}
pub fn worth_site(k: Built) -> f32 {
    let s = t::site_stats(k);
    if s.goal { 0.9 + s.gold as f32 / 400.0 } else if k == Built::Obelisk { 0.45 } else { 0.0 }
}

/// What a weapon uses up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feed {
    /// Its own shots,
    /// bought at the pads.
    Shots,
    /// The fuel in the tank.
    Fuel,
    /// The bombs on the rack.
    Bombs,
    /// Nothing at all.
    Nothing,
}

/// How a plane flies,
/// for finding out where its weapon can point.
pub struct Stance<'a> {
    pub terrain: &'a Terrain,
    pub at: Vec3,
    pub vel: Vec3,
    /// Which way is straight ahead,
    /// and where the pilot points.
    pub nose: Vec3,
    pub to: Option<Vec3>,
}

/// A weapon.
pub trait Arm: Sync {
    /// Its name on the screen.
    fn name(&self) -> &'static str;
    /// What it does,
    /// in a few words for the shop.
    fn note(&self) -> &'static str;
    /// Its three upgrades:
    /// a name,
    /// and what it changes.
    fn steps(&self) -> [(&'static str, &'static str); 3];
    /// The order in which the computer buys them.
    fn order(&self) -> [u8; 3] {
        [0, 1, 2]
    }
    fn feed(&self) -> Feed {
        Feed::Shots
    }
    /// The share of their speed that its shots lose to the air in a second.
    fn drag(&self) -> f32 {
        0.0
    }
    /// Fire once.
    /// Asked only when the weapon is ready and has something left to use up.
    fn fire(&self, g: &mut Gunner) -> Spent;
    /// Where its shots start,
    /// for judging what it can hit.
    fn muzzle(&self, _: Quat, at: Vec3) -> Vec3 {
        at
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32;
    /// The middle of what it can reach:
    /// straight ahead for most.
    fn mid(&self, s: &Stance) -> Vec3 {
        s.nose
    }
    /// It has such a middle on both sides.
    fn both(&self) -> bool {
        false
    }
    /// For a blade:
    /// how far to each side it swings,
    /// in degrees,
    /// and how long it is.
    fn arc(&self, _: &Upgrades) -> Option<(f32, f32)> {
        None
    }
    /// Can it hurt this at all?
    fn fits(&self, _: FoeKind) -> bool {
        true
    }
    /// How far in front of something that stands still it is best used,
    /// when it reaches this far.
    fn stand(&self, reach: f32) -> f32 {
        (reach * 0.62).min(45.0)
    }
    /// Where an enemy who has it wants to be while it is loaded,
    /// and while it loads:
    /// to the side of
    /// your plane,
    /// ahead of it,
    /// and above it.
    /// Without an answer it stays in front.
    fn haunt(&self, _ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        None
    }
    /// How far from its middle it can point,
    /// in degrees.
    fn cone(&self, up: &Upgrades) -> f32;
    /// Speed,
    /// drop and range of its shots,
    /// to show where they arrive.
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        None
    }
    /// Nearest and farthest that a target may be in front.
    fn reach(&self, up: &Upgrades) -> (f32, f32);
    /// Harm in a second to something in its sights.
    fn power(&self, up: &Upgrades) -> f32;
    /// How well a target is in its sights from some place,
    /// from 0 to 1.
    /// For planning ahead:
    /// quick,
    /// and
    /// blind to what is in the way.
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        let (near, far) = self.reach(l.up);
        let d = x.at.y - q.y;
        if d < near + x.r * 0.5 || d > far + x.r * 0.6 {
            return 0.0;
        }
        let give = d * (self.cone(l.up) * 0.8).to_radians().tangent();
        let across = ((x.at.x - q.x).abs() - x.r * 0.5 - give).max(0.0);
        let up = (q.z - x.top - give).max(0.0) + (x.low - give - q.z).max(0.0);
        (1.0 - (across + up) / 9.0).max(0.0)
    }
    /// Where the plane should be,
    /// across and up,
    /// to have a target in its sights.
    fn post(&self, l: &Look, x: &Target) -> Vec2;
    /// Where to be to bring a building down from here on,
    /// if the weapon can do that at all.
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let (speed, drop, range) = self.sight(l.up)?;
        let cone = self.cone(l.up);
        let good = |p: Vec2| Gun { at: Vec3::new(p.x, l.at.y, p.y), drag: self.drag(), ..l.gun(speed, drop, range, cone) }.at_site(l.terrain, l.sites, i).is_some();
        let here = Vec2::new(l.at.x, l.at.z);
        let post = self.post(l, &super::wing::target_site(&l.terrain.sites[i]));
        if let Some(p) = [here, post].into_iter().find(|&p| good(p)) {
            return Some(p);
        }
        // Right in front of it, as high as its walls allow.
        let s = &l.terrain.sites[i];
        let x = l.at.x.clamp(s.pos.x - s.r * 0.5, s.pos.x + s.r * 0.5);
        let mut z = s.base + s.tall + 6.0;
        while z > s.base + 3.0 {
            if good(Vec2::new(x, z)) {
                return Some(Vec2::new(x, z));
            }
            z -= 3.0;
        }
        None
    }
    /// For a weapon that has to touch a building:
    /// where it can,
    /// on both sides.
    fn grip(&self, _: &Terrain, _: &Sites, _: &Upgrades, _: usize) -> Option<[Option<(f32, f32, f32)>; 2]> {
        None
    }
    /// Where to point it now to hit something worth it,
    /// if there is anything.
    fn pick(&self, l: &Look) -> Option<Vec3>;
    /// How much a spot lies in the way of the weapon,
    /// from 0 to 1.
    /// Enemies keep away from there.
    /// `level` says how far its three upgrades are.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32;
}

/// 1 inside,
/// falling to 0 over the last few units.
fn edge(far: f32, wide: f32) -> f32 {
    (1.0 - (far - wide) / 6.0).clamp(0.0, 1.0)
}
/// How much a cone straight ahead covers a spot.
fn cover(d: Vec3, range: f32, size: f32, cone: f32) -> f32 {
    if !(2.0..range).contains(&d.y) { 0.0 } else { edge(Vec2::new(d.x, d.z).length(), size + d.y * cone.to_radians().tangent()) }
}
/// The nearest place to `at` that has the target well inside a cone straight ahead.
fn line_up(at: Vec3, x: &Target, cone: f32) -> Vec2 {
    let d = (x.at.y - at.y).max(0.0) * (cone * 0.6).to_radians().tangent();
    let w = x.r * 0.5 + d;
    Vec2::new(at.x.clamp(x.at.x - w, x.at.x + w), at.z.clamp((x.low - d).min(x.top), x.top + d))
}
/// For guns whose shots fly straight on:
/// where to point them for the best shot there is now.
/// Bullets
/// that bounce (how often,
/// and what they keep) may reach something behind cover over the ground,
/// or go
/// on from one thing to the next.
fn best_shot(l: &Look, gun: &Gun, power: f32, bounce: Option<(u8, f32)>) -> Option<Vec3> {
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
        hidden.sort_by(|a, b| b.0.total_cmp(&a.0));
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
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some((left, keep)) = bounce {
        // Of the best few, the one whose bullets do the most on their way after the first hit.
        for x in all.iter_mut().take(3) {
            x.0 *= 1.0 + 0.35 * after_bounces(l, l.at, x.1 * gun.speed + gun.own, left, keep, None);
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
    }
    all.first().map(|b| b.1)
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
        if let Some(f) = l.foes.iter().find(|f| f.id != id && f.at.distance_squared(to) < (f.size + 1.0) * (f.size + 1.0)) {
            if !first && want.is_none_or(|w| w == f.id) {
                sum += s.damage;
            }
            first = false;
            if !super::weapons::glance(&mut s, (to - f.at).normalize_or(-Vec3::Y), f.vel, f.id) {
                break;
            }
        } else if to.z <= l.terrain.surface(to.truncate()) {
            if !first && want.is_none() && l.terrain.site_at(to.truncate()).is_some_and(|i| l.site(i)) {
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
    sum
}

/// What a shot fired now would hit first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meets {
    Nothing,
    Land,
    Site(usize),
}
/// Follow a shot of your own through the air.
/// `drag` is what the air takes from its speed.
pub fn first_hit(terrain: &Terrain, sites: &Sites, from: Vec3, mut vel: Vec3, drop: f32, drag: f32, range: f32) -> Meets {
    let speed = vel.length().max(1.0);
    let mut p = from;
    let mut time = 0.0;
    while if drag > 0.0 { time < t::FLAME_LIFE } else { p.distance_squared(from) < range * range } {
        let dt = 3.0 / if drag > 0.0 { vel.length().max(30.0) } else { speed };
        time += dt;
        vel.z -= drop * dt;
        vel *= 1.0 - drag * dt;
        p += vel * dt;
        if p.z <= terrain.surface(p.truncate()) {
            return match terrain.site_at(p.truncate()) {
                Some(i) if sites.standing(i) && terrain.sites[i].kind != Built::Pad => Meets::Site(i),
                _ => Meets::Land,
            };
        }
    }
    Meets::Nothing
}

/// Kestrel:
/// guns in the wings.
pub struct Bolts;
impl Arm for Bolts {
    fn name(&self) -> &'static str {
        "Twin guns"
    }
    fn note(&self) -> &'static str {
        "Twin guns, and their bullets bounce"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("More guns", "One more on each wing"), ("More bounces", "Bullets glance off land, walls and armour once more"), ("Heavy bullets", "They hit harder and lose less in a bounce")]
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [guns, more, heavy] = g.level;
        let side = if g.barrel % 2 == 0 { 1.0 } else { -1.0 };
        let turn = g.turn;
        let dir = g.line(t::BOLT_SPEED, 0.0, 0.0, t::BOLT_RANGE);
        // The guns fire left and right by turns, more of them at higher levels.
        for i in 0..t::BOLT_GUNS[guns] {
            let x = side * (0.44 + i as f32 * 0.15);
            let from = g.at + turn * (Vec3::new(x, 0.40 - i as f32 * 0.10, 0.0) * t::PLANE_SIZE);
            // Both sides meet at the target.
            let toe = Vec3::new((g.at.x - from.x) * 0.0025, 0.0, (g.at.z - from.z) * 0.004);
            let sort = Sort::Bolt { left: t::BOLT_BOUNCES[more], done: 0, keep: t::BOLT_KEEP[heavy], last: 0 };
            g.shoot(from, (dir + toe) * t::BOLT_SPEED, sort, t::BOLT_DAMAGE[guns] * t::BOLT_HEAVY[heavy], t::BOLT_RANGE / t::BOLT_SPEED, 0.0);
            g.fx.push(Fx::Muzzle { at: from, vel: g.vel, col: Vec3::new(1.0, 0.72, 0.25) });
        }
        Spent { cool: t::BOLT_GAP, shots: 1, ..default() }
    }
    fn harm(&self) -> f32 {
        t::BOLT_DAMAGE[0]
    }
    fn cone(&self, _: &Upgrades) -> f32 {
        t::KESTREL.aim.0
    }
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        Some((t::BOLT_SPEED, 0.0, t::BOLT_RANGE))
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (14.0, 160.0)
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [guns, _, heavy] = up.of(Kind::Kestrel);
        t::BOLT_DAMAGE[guns] * t::BOLT_HEAVY[heavy] * t::BOLT_GUNS[guns] as f32 / t::BOLT_GAP
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        line_up(l.at, x, self.cone(l.up))
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let [_, more, heavy] = l.up.of(Kind::Kestrel);
        best_shot(l, &l.gun(t::BOLT_SPEED, 0.0, t::BOLT_RANGE, self.cone(l.up)), self.power(l.up), Some((t::BOLT_BOUNCES[more], t::BOLT_KEEP[heavy])))
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        cover(at - from, t::BOLT_RANGE, size, cone)
    }
}

/// Tempest:
/// lightning that jumps from one enemy to the next.
pub struct Lightning;
impl Lightning {
    /// Can a strike from the nose start with something here?
    fn starts(d: Vec3, mid: Vec3, r: f32, range: f32, cone: f32) -> bool {
        let far = d.length();
        d.dot(mid) > 1.0 && far - r < range && between(d / far, mid) <= cone + (r / far).min(1.0).arctan().to_degrees()
    }
    /// The part of a building nearest to the line of a strike.
    fn wall(nose: Vec3, s: &crate::world::buildings::Site) -> Vec3 {
        s.pos.extend(nose.z.clamp(s.base + s.tall * 0.35, s.base + s.tall * 0.92))
    }
    fn nose(turn: Quat, at: Vec3) -> Vec3 {
        at + turn * (Vec3::Y * 0.88 * t::PLANE_SIZE)
    }
}
impl Arm for Lightning {
    fn name(&self) -> &'static str {
        "Lightning"
    }
    fn note(&self) -> &'static str {
        "Lightning that jumps from enemy to enemy"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("More jumps", "One strike hits more enemies"), ("Faster strikes", "Less time between two strikes"), ("Longer reach", "Farther, wider, and longer jumps")]
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        #[derive(Clone, Copy)]
        enum What {
            Foe(Entity),
            Site(usize),
        }
        let [jumps, fast, long] = g.level;
        let nose = Self::nose(g.turn, g.at);
        let mut list: Vec<(Vec3, What, f32)> = Vec::new();
        for f in g.list {
            list.push((f.at, What::Foe(f.who), 0.0));
        }
        for (i, s) in g.terrain.sites.iter().enumerate() {
            if s.kind != Built::Pad && g.sites.standing(i) && !g.foe {
                list.push((Self::wall(nose, s), What::Site(i), s.r * 0.6));
            }
        }
        let aim = g.aim.map(|a| limit(a, g.mid, g.cone));
        let mut from = nose;
        let mut points = vec![nose];
        let mut power = t::ARC_DAMAGE;
        for jump in 0..t::ARC_JUMPS[jumps] {
            let pick = list
                .iter()
                .enumerate()
                .filter_map(|(i, (q, _, r))| {
                    let d = *q - from;
                    let near = d.length() - r;
                    let ok = if jump == 0 { Self::starts(d, g.mid, *r, t::ARC_RANGE[long], g.cone) } else { near < t::ARC_JUMP_RANGE[long] };
                    // The first jump goes where it is pointed, the others to whatever is nearest.
                    let off = aim.filter(|_| jump == 0).map_or(0.0, |a| (between(d.normalize_or(g.mid), a) - (r / d.length().max(r + 0.1)).arctan().to_degrees()).max(0.0) * 4.0);
                    ok.then_some((i, near + off))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((i, _)) = pick else { break };
            let (q, what, r) = list.remove(i);
            // Hit the near side of a building.
            let at = if r > 0.0 { q - Vec3::Y * r } else { q };
            match what {
                What::Foe(who) => g.strike(who, power, at),
                What::Site(site) => g.hits.push(Hit::Site { site, amount: power, at, way: (at - from).normalize_or(Vec3::Y), lead: g.lead }),
            };
            points.push(at);
            from = at;
            power *= t::ARC_LOSS;
        }
        if points.len() > 1 {
            g.struck = true;
        } else {
            // Nothing in reach: a short spark that dies in the air.
            let a = g.barrel as f32 * 2.4;
            points.push(nose + aim.unwrap_or(g.mid) * 26.0 + Vec3::new(a.sine() * 5.0, 0.0, a.cosine() * 4.0));
        }
        g.fx.push(Fx::Arc { points, level: g.level, foe: g.foe });
        Spent { cool: t::ARC_GAP[fast], shots: 1, ..default() }
    }
    fn muzzle(&self, turn: Quat, at: Vec3) -> Vec3 {
        Self::nose(turn, at)
    }
    fn harm(&self) -> f32 {
        t::ARC_DAMAGE
    }
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::TEMPEST.aim;
        a + (b - a) * up.of(Kind::Tempest)[2] as f32 / 3.0
    }
    fn reach(&self, up: &Upgrades) -> (f32, f32) {
        (6.0, t::ARC_RANGE[up.of(Kind::Tempest)[2]] + 6.0)
    }
    fn power(&self, up: &Upgrades) -> f32 {
        t::ARC_DAMAGE / t::ARC_GAP[up.of(Kind::Tempest)[1]]
    }
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        Some(self.post(l, &super::wing::target_site(&l.terrain.sites[i])))
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        line_up(l.at, x, self.cone(l.up))
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let nose = Self::nose(l.p.turn(), l.at);
        let [jumps, _, long] = l.up.of(Kind::Tempest);
        let (range, cone) = (t::ARC_RANGE[long], self.cone(l.up));
        // Where the strike would jump on to counts as well.
        let rest = |from: Vec3| {
            let mut near: Vec<(f32, f32)> = l.foes.iter().filter(|f| !matches!(f.kind, FoeKind::Mine)).map(|f| (f.at.distance(from), value(f) / (0.4 + f.hull / self.power(l.up)))).filter(|x| x.0 > 0.1 && x.0 < t::ARC_JUMP_RANGE[long]).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            near.iter().take(t::ARC_JUMPS[jumps] as usize - 1).map(|x| x.1 * 0.5).sum::<f32>()
        };
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, r: f32, worth: f32| {
            let d = to - nose;
            if worth > 0.0 && Self::starts(d, Vec3::Y, r, range, cone) && best.is_none_or(|b| worth > b.0) {
                best = Some((worth, limit(d.normalize_or(Vec3::Y), Vec3::Y, cone)));
            }
        };
        let power = self.power(l.up);
        for f in l.foes.iter().filter(|f| !matches!(f.kind, FoeKind::Mine) || looms(f, l.at, l.vel())) {
            offer(f.at, 0.0, value(f) / (0.4 + f.hull / power) + rest(f.at));
        }
        for (i, s) in l.terrain.sites.iter().enumerate() {
            if l.site(i) {
                offer(Self::wall(nose, s), s.r * 0.6, 0.35 * l.wants(i));
            }
        }
        best.map(|b| b.1)
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32 {
        cover(at - from, t::ARC_RANGE[level[2]] + t::PLANE_SIZE, size * 0.5, cone)
    }
}

/// Cinder:
/// a flamethrower that burns the fuel of its own engine.
pub struct Flames;
impl Flames {
    /// The two nozzles,
    /// as shares of the plane's size.
    const NOZZLE: Vec3 = Vec3::new(0.34, 0.50, -0.02);
}
impl Arm for Flames {
    fn name(&self) -> &'static str {
        "Flamethrower"
    }
    fn note(&self) -> &'static str {
        "Short flames that keep burning, out of the plane's own fuel"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("Longer flame", "It leaves faster and reaches farther"), ("Hotter flame", "More harm, at once and afterwards"), ("Sticky fire", "What it lights burns longer, and fire on the ground spreads farther")]
    }
    fn feed(&self) -> Feed {
        Feed::Fuel
    }
    fn drag(&self) -> f32 {
        t::FLAME_DRAG
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [long, hot, sticky] = g.level;
        let jet = (g.barrel % 2) as u8;
        let side = if jet == 0 { 1.0 } else { -1.0 };
        let from = g.at + g.turn * (Self::NOZZLE * Vec3::new(side, 1.0, 1.0) * t::PLANE_SIZE);
        let speed = t::FLAME_SPEED[long];
        let way = g.line(speed, 0.0, t::FLAME_DRAG, speed * t::FLAME_LIFE);
        // The two jets meet, and burning fuel never flies in one straight line.
        let a = g.barrel as f32 * 2.4;
        let right = g.mid.cross(Vec3::Z);
        let way = limit((way + right * (a.sine() * 0.035 - side * 0.05) + Vec3::Z * a.cosine() * 0.03).normalize(), g.mid, g.cone);
        g.shoot(from, way * speed, Sort::Flame { age: 0.0, burn: t::FLAME_BURN[hot] * g.force, stay: t::FLAME_STAY[sticky], hot: hot as u8, jet }, t::FLAME_DAMAGE[hot], t::FLAME_LIFE, 0.0);
        Spent { cool: t::FLAME_GAP, fuel: t::FLAME_FUEL * t::FLAME_GAP, ..default() }
    }
    fn harm(&self) -> f32 {
        t::FLAME_DAMAGE[0]
    }
    fn cone(&self, _: &Upgrades) -> f32 {
        t::CINDER.aim.0
    }
    fn sight(&self, up: &Upgrades) -> Option<(f32, f32, f32)> {
        let speed = t::FLAME_SPEED[up.of(Kind::Cinder)[0]];
        Some((speed, 0.0, speed * t::FLAME_LIFE))
    }
    fn reach(&self, up: &Upgrades) -> (f32, f32) {
        // How far ahead of a plane at an easy speed a puff still gets.
        let speed = t::FLAME_SPEED[up.of(Kind::Cinder)[0]];
        let glide = (1.0 - (-t::FLAME_DRAG * t::FLAME_LIFE).expo()) / t::FLAME_DRAG;
        (8.0, speed * glide - 25.0 * (t::FLAME_LIFE - glide) + t::PLANE_SIZE * 0.5)
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let hot = up.of(Kind::Cinder)[1];
        t::FLAME_DAMAGE[hot] * 0.7 * 30.0 + t::FLAME_BURN[hot]
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Low, where the land hides it, and with the target well inside the short cone.
        let p = line_up(l.at, x, self.cone(l.up));
        Vec2::new(p.x, p.y.min(x.low + (x.top - x.low) * 0.6))
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.spare {
            return None;
        }
        let speed = t::FLAME_SPEED[l.up.of(Kind::Cinder)[0]];
        let gun = Gun { drag: t::FLAME_DRAG, ..l.gun(speed, 0.0, speed * t::FLAME_LIFE / 0.9, self.cone(l.up)) };
        best_shot(l, &gun, self.power(l.up), None)
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32 {
        cover(at - from, t::FLAME_SPEED[level[0]] * 0.33 + t::PLANE_SIZE, size + 2.0, cone)
    }
}

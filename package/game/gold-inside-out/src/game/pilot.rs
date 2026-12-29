//! How a pilot fights who flies by itself:
//! the one of your second plane,
//! and the one that takes over
//! your first when you let the computer fly.
//! Both think the same way.
//! They bring a building down in as
//! few seconds as they can,
//! with guns from the front and bombs from above,
//! and shoot the machines that
//! come before their guns on the way.
//! Neither knows anything that you can't see.
use super::arms::{Grip, Look, value};
use super::foes::FoeKind;
use super::planes::{Kind, Plane};
use super::think::{Flight, clear};
use super::wing::target_foe;
use super::*;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;

/// How a pilot flies one kind of plane.
/// All of them follow the same thoughts;
/// what differs is how close they
/// go,
/// how long they stay,
/// and what they count on.
/// Found by playing many whole games.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    /// How far in front of the walls a run with the gun begins,
    /// and where it ends.
    /// There the plane stays
    /// until they are down.
    pub from: f32,
    pub hold: f32,
    /// The slowest it gets on such a run.
    pub slow: f32,
    /// The share of its weapon's full power that it counts on.
    pub trust: f32,
    /// What a second over the target costs,
    /// next to a second in front of it.
    pub over: f32,
    /// How much it matters to keep the target in its sights while it dodges.
    pub keep: f32,
    /// How much machines matter next to the building it is at.
    pub hunt: f32,
    /// How much it fears shots,
    /// next to a Kestrel's pilot.
    pub fear: f32,
    /// The same for the share of its hull at which it goes home.
    pub home: f32,
    /// Seconds at a building that suffers nothing,
    /// until something else comes first.
    pub patience: f32,
    /// What gear for its weapon seems to cost,
    /// next to gear for all planes:
    /// with less it buys that first.
    pub gear: f32,
    /// The same for bigger tanks,
    /// next to other gear for all planes:
    /// who works slowly runs dry first.
    pub tanks: f32,
}
/// A Kestrel's,
/// and what the others start from.
const PLAIN: Style = Style { from: 150.0, hold: 14.0, slow: 24.0, trust: 0.8, over: 1.0, keep: 0.0, hunt: 1.0, fear: 1.0, home: 1.0, patience: 4.0, gear: 1.0, tanks: 1.0 };
/// One for each kind of plane,
/// by `Kind::number`.
pub const STYLES: [Style; super::planes::MOST_KINDS] = [
    PLAIN,
    Style { from: 56.0, hold: 34.0, slow: 0.0, keep: 1.0, ..PLAIN },
    Style { from: 50.0, hold: 24.0, slow: 0.0, keep: 1.0, ..PLAIN },
    Style { keep: 1.0, fear: 1.8, gear: 0.8, ..PLAIN },
    Style { from: 200.0, hold: 80.0, slow: 0.0, keep: 1.0, ..PLAIN },
    Style { keep: 4.0, tanks: 0.6, ..PLAIN },
    Style { keep: 1.0, ..PLAIN },
    Style { from: 130.0, hold: 60.0, slow: 0.0, keep: 1.0, ..PLAIN },
];
#[derive(Resource, Clone, Debug)]
pub struct Styles(pub [Style; super::planes::MOST_KINDS]);
impl Default for Styles {
    fn default() -> Self {
        Styles(STYLES)
    }
}

/// What a pilot has in mind from one moment to the next.
#[derive(Clone, Default, Debug)]
pub struct Mind {
    /// The building it is after.
    pub site: Option<usize>,
    /// Flying back for another run until this far along.
    pub back_to: Option<f32>,
    /// The machine it is after,
    /// by number.
    pub after: u32,
    /// Seconds since that one last suffered,
    /// and its hull then.
    /// And machines it gave up on,
    /// and for how long.
    chased: (u32, f32, f32),
    bored: Vec<(u32, f32)>,
    /// Seconds since the building last suffered,
    /// and its hull then.
    pub spent: (f32, f32),
    /// It goes over the building with bombs,
    /// though its weapon works from the side.
    pub over: bool,
    /// Buildings it has lost patience with,
    /// and for how long.
    pub shy: Vec<(usize, f32)>,
    /// How its weapon gets at the buildings it has thought about.
    grips: Vec<Grip>,
}
impl Mind {
    /// Go for another building,
    /// or for none.
    pub fn turn_to(&mut self, i: Option<usize>, sites: &sites::Sites) {
        if self.site != i {
            self.site = i;
            self.back_to = None;
            self.over = false;
            self.spent = (0.0, i.map_or(0.0, |i| sites.list[i].hull));
        }
    }
    /// Is it getting anywhere with its building?
    /// If not,
    /// something else comes first for a while.
    pub fn patience(&mut self, at: Vec3, terrain: &Terrain, sites: &sites::Sites, slow: bool, most: f32, dt: f32) {
        self.shy.retain_mut(|s| {
            s.1 -= dt;
            s.1 > 0.0
        });
        let Some(i) = self.site else { return };
        let (hull, full) = (sites.list[i].hull, t::site_stats(terrain.sites[i].kind).hull);
        if hull < self.spent.1 - full * 0.02 {
            self.spent = (0.0, hull);
        } else if (terrain.sites[i].pos.y - at.y).abs() < if slow { 130.0 } else { 70.0 } {
            self.spent.0 += dt;
            if self.spent.0 > most {
                self.shy.push((i, t::SHY));
                self.turn_to(None, sites);
            }
        }
    }
    /// Is it getting anywhere with the machine it is after?
    /// If not,
    /// it leaves that one alone for a while.
    pub fn chase(&mut self, foes: &[super::think::Seen], most: f32, dt: f32) {
        self.bored.retain_mut(|s| {
            s.1 -= dt;
            s.1 > 0.0
        });
        let hull = foes.iter().find(|f| f.id == self.after).map_or(0.0, |f| f.hull);
        if self.after != self.chased.0 || hull != self.chased.2 {
            self.chased = (self.after, 0.0, hull);
        } else if self.after != 0 {
            self.chased.1 += dt;
            if self.chased.1 > most {
                self.bored.push((self.after, t::SHY));
                self.after = 0;
            }
        }
    }
    /// How a weapon that has to touch it gets at a building.
    /// Worked out once for each,
    /// and again when
    /// the weapon gets better.
    pub fn grip(&mut self, k: Kind, terrain: &Terrain, sites: &sites::Sites, up: &Upgrades, i: usize) -> Option<Grip> {
        let level = up.of(k);
        self.grips.retain(|g| g.level == level && g.kind == k);
        if let Some(g) = self.grips.iter().find(|g| g.site == i) {
            return Some(*g);
        }
        let g = Grip { site: i, kind: k, level, sides: k.arm().grip(terrain, sites, up, i)? };
        self.grips.push(g);
        Some(g)
    }
    /// Is there no way at all for the weapon to touch this building,
    /// as far as is known?
    pub fn barred(&self, i: usize) -> bool {
        self.grips.iter().any(|g| g.site == i && g.sides == [None; 2])
    }
    /// Think about one more building that it does not know yet.
    pub fn learn(&mut self, k: Kind, terrain: &Terrain, sites: &sites::Sites, up: &Upgrades, goal: impl Fn(usize) -> bool) {
        if let Some(i) = (0..terrain.sites.len()).find(|&i| goal(i) && !self.grips.iter().any(|g| g.site == i)) {
            self.grip(k, terrain, sites, up, i);
        }
    }
    pub fn shuns(&self, i: usize) -> bool {
        self.shy.iter().any(|s| s.0 == i)
    }
}
/// Where it wants to be,
/// across and up,
/// how fast,
/// and how much that place matters next to shooting
/// machines on the way.
#[derive(Clone, Copy, Debug)]
pub struct Wish {
    pub x: f32,
    pub z: f32,
    pub speed: f32,
    pub pull: f32,
}

/// What one bomb does to a building right below,
/// the seconds to the next one,
/// and the blast.
pub fn heavy_bomb(p: &Plane, up: &Upgrades) -> (f32, f32, f32) {
    if p.kind == Kind::Anvil {
        let [quick, heavy, _] = up.of(Kind::Anvil);
        (t::BOMB_DAMAGE[up.bombs] * t::HEAVY_HARM[heavy] * 0.85, t::RACK_GAP[quick], t::BOMB_BLAST[up.bombs] * t::HEAVY_BLAST[heavy])
    } else {
        (t::BOMB_DAMAGE[up.bombs] * 0.85, t::BOMB_GAP[up.bombs], t::BOMB_BLAST[up.bombs])
    }
}
/// Hull of a building that no fire will take by itself.
pub fn left(sites: &sites::Sites, i: usize) -> f32 {
    sites.list[i].hull - sites.list[i].burns.rest()
}
/// The fastest a plane may still be this far from a place that wants a lower speed.
pub fn ease_to(f: &Flight, v: f32, far: f32) -> f32 {
    let brake = f.frame.brake() * 0.6;
    (v * v + 2.0 * brake * (far - v.max(0.0) * 0.25).max(0.0)).sqrt()
}

/// Mines that float close to a place,
/// and how many of them make it a bad one.
pub fn swarm(foes: &[super::think::Seen], at: Vec2) -> usize {
    foes.iter().filter(|f| f.kind == FoeKind::Mine && f.at.truncate().distance(at) < 46.0).count()
}
pub const SWARM: usize = 4;

/// Bring a building down:
/// where to be,
/// and how fast to come in.
pub fn raid(l: &Look, f: &Flight, st: &Style, mind: &mut Mind, i: usize, wish: &mut Wish) {
    let (p, at, arm) = (l.p, l.at, l.p.kind.arm());
    let reach = arm.reach(l.up).1;
    let close = arm.stand(reach) < 5.0;
    let beside = arm.both() || arm.arc(l.up).is_some();
    let s = l.terrain.sites[i];
    let d = s.pos.y - at.y;
    let left = left(l.sites, i);
    let top = s.base + s.tall;
    let armed = p.has_shots() && !l.thrifty;
    let post = if armed { arm.siege(l, i) } else { None };
    let power = arm.power(l.up) * st.trust;
    let (blow, gap, blast) = heavy_bomb(p, l.up);
    wish.x = s.pos.x.clamp(at.x - 40.0, at.x + 40.0);
    if beside {
        // From its side with the weapon, or over it with bombs.
        let n = (left / blow).ceil().max(1.0);
        let above = if p.bombs as f32 >= n { (0.9 + (n - 1.0) * gap) * st.over } else { f32::INFINITY };
        let along = if post.is_some() { left / power + 0.6 } else { f32::INFINITY };
        // It keeps to what it has begun.
        mind.over = above < along * if mind.over { 1.5 } else { 1.0 };
        if !mind.over && let Some(q) = post {
            // Up to its side, and along with it until it is down.
            let kill = left / power;
            if d < -s.r - 16.0 {
                mind.back_to = mind.back_to.or(Some(s.pos.y));
            }
            wish.speed = if d < s.r + 6.0 { (d * 1.4).clamp(-14.0, 30.0) } else { ease_to(f, ((d + 8.0) / kill.max(0.4)).clamp(12.0, 46.0), d - s.r - 12.0).min(72.0) };
            if d < 130.0 {
                (wish.x, wish.z, wish.pull) = (q.x, q.y, 3.0);
            }
            return;
        }
    }
    // From the front with the guns, over it with bombs, or both: whatever is over soonest.
    let from = reach.min(st.from) + s.r;
    // Mines rise from their works by the dozen: near many of them is no place to stay.
    let mines = s.kind == Built::MineWorks || swarm(l.foes, s.pos) >= SWARM;
    let end = s.r + if close { 0.0 } else { st.hold };
    let gun = armed && !close && d > s.r + 14.0f32.min(st.hold) + 4.0 && (post.is_some() || d > from * 0.8);
    let mut best: Option<(f32, f32, u32)> = None;
    // With a crystal on top that reaches up to where planes can't climb any more, a slow plane never gets over it.
    let capped = st.slow < 12.0 && l.foes.iter().any(|e| matches!(e.kind, FoeKind::Crystal { .. }) && e.at.truncate().distance(s.pos) < s.r && e.at.z + 10.0 > t::CEILING);
    let bombs = if capped { 0 } else { p.bombs };
    for n in 0..=bombs.min(12) {
        let rest = (left - n as f32 * blow).max(0.0);
        if rest > 0.0 && !gun {
            continue;
        }
        let way = (d.min(from) - end).max(0.0);
        let fire = if gun { rest / power } else { 0.0 };
        let time = (d - from).max(0.0) / 70.0 + fire.max(way / 70.0) + (if n > 0 { 0.9 + p.bomb_cool.min(gap) * 0.5 + (n - 1) as f32 * gap } else { 0.0 } + n as f32 * 0.04) * st.over;
        if best.is_none_or(|b| time < b.0) {
            best = Some((time, if fire > 0.0 { (way / fire).clamp(if p.bombs > 0 { st.slow } else { st.slow.min(12.0) }, 70.0) } else { 70.0 }, n));
        }
    }
    // Too close for the gun: is it sooner over with a few steps back? Not when something is in the way of it: that
    // is no better from there.
    let off = end + 16.0 - d;
    if armed && !close && !gun && d <= s.r + 14.0f32.min(st.hold) + 4.0 && off > 0.0 && best.is_none_or(|b| b.0 > off / 26.0 + 0.8 + left / power) {
        mind.back_to = mind.back_to.or(Some(at.y - off));
        return;
    }
    let Some((_, v, n)) = best else {
        // Something is in the way of the guns: on, until it is not.
        wish.speed = 45.0;
        return;
    };
    let over = ((s.r + blast * 0.30) * 1.6 / (n.max(1) as f32 * gap)).clamp(if mines { 26.0 } else { 6.0 }, 28.0);
    wish.speed = if n > 0 && !mines && d < s.r * 0.3 && d > -s.r * 1.2 {
        // Right above it: stay until it is down.
        (d * 1.2).clamp(-14.0, over)
    } else if n > 0 {
        v.min(ease_to(f, over, d - s.r))
    } else if d > from {
        ease_to(f, v, d - from)
    } else if st.slow < 12.0 && d < end + 12.0 {
        // Close enough: it stays there, guns on the walls.
        ((d - end) * 1.5).clamp(-14.0, v.max(12.0))
    } else {
        v
    };
    if d < from + 20.0 {
        wish.pull = 3.0;
        if n > 0 && d < (at.z - top - 11.0).abs().max(20.0) * 1.6 + s.r + 14.0 {
            // Up over it in time.
            (wish.x, wish.z) = (at.x.clamp(s.pos.x - s.r * 0.3, s.pos.x + s.r * 0.3), top + 11.0);
        } else if let Some(q) = post {
            (wish.x, wish.z) = (q.x, q.y);
        }
    }
    if d < -s.r * 1.2 && n > 0 && left <= n as f32 * blow {
        // Tail first over it: the bombs do it from this side as well.
        wish.speed = (-ease_to(f, 14.0, -d - s.r)).max(t::SPEED_MIN);
        (wish.x, wish.z, wish.pull) = (at.x.clamp(s.pos.x - s.r * 0.3, s.pos.x + s.r * 0.3), if d > -90.0 { top + 11.0 } else { wish.z }, 3.0);
    } else if d < -s.r * 1.2 || n == 0 && d < 0.0 {
        // Not down yet: back for another run, only as far as that takes.
        mind.back_to = mind.back_to.or(Some(s.pos.y - if n > 0 && left <= n as f32 * blow { s.r + 26.0 } else { (from * 0.7).min(95.0) }));
    }
}
/// How well the plane has what it is after in its sights from some place,
/// from 0 to 1:
/// the building it
/// is at,
/// or the machine it hunts.
pub fn keeps(l: &Look, mind: &Mind, q: Vec3) -> f32 {
    if !l.p.has_shots() || mind.over || mind.back_to.is_some() {
        return 0.0;
    }
    let arm = l.p.kind.arm();
    let site = mind.site.filter(|_| !l.thrifty).map_or(0.0, |i| arm.bears(l, q, &super::wing::target_site(&l.terrain.sites[i])));
    let foe = l.foes.iter().find(|e| e.id == mind.after).map_or(0.0, |e| arm.bears(l, q, &target_foe(e)));
    site.max(foe)
}

/// Machines that the weapon can deal with on the way.
/// `weigh` says how much one of them matters to this
/// pilot,
/// next to its own worth.
pub fn hunt(l: &Look, f: &Flight, st: &Style, mind: &mut Mind, wish: &mut Wish, weigh: impl Fn(&super::think::Seen) -> f32) {
    let (p, at, arm) = (l.p, l.at, l.p.kind.arm());
    if !p.has_shots() {
        return;
    }
    let (near, reach) = arm.reach(l.up);
    let beside = arm.both() || arm.arc(l.up).is_some();
    let power = arm.power(l.up);
    let v = p.air.vel;
    // (worth now, place, distance, number)
    let mut best: Option<(f32, Vec2, f32, u32)> = None;
    for e in l.foes {
        let d = e.at - at;
        if e.doomed || beside && mind.bored.iter().any(|b| b.0 == e.id) || !arm.fits(e.kind) || !(near.min(12.0)..reach).contains(&d.y) || d.x.abs() > 75.0 || matches!(e.kind, FoeKind::Mine) && !super::arms::looms(e, at, v) {
            continue;
        }
        let post = arm.post(l, &target_foe(e));
        if !clear(l.terrain, Vec3::new(post.x, at.y, post.y), e.at, 6.0) {
            continue;
        }
        let shift = ((post.x - at.x).abs() / f.frame.side()).max((post.y - at.z).abs() / f.frame.climb().0);
        // It has to be in the sights before it is passed.
        let there = (d.y - near.max(0.0)) / (v.y.max(10.0) - e.vel.y).max(4.0);
        if !beside && shift > there {
            continue;
        }
        let score = value(e) * weigh(e) / (0.5 + (e.hull / power).min(3.0) + shift) / (1.0 + d.y * 0.006) * if mind.after == e.id { 1.35 } else { 1.0 };
        if best.is_none_or(|b| score > b.0) {
            best = Some((score, post, d.y, e.id));
        }
    }
    let Some((score, post, far, id)) = best else {
        mind.after = 0;
        return;
    };
    if score * st.hunt <= wish.pull {
        return;
    }
    mind.after = id;
    (wish.x, wish.z) = (post.x, post.y);
    if beside && far < 85.0 && wish.pull < 3.0 {
        wish.speed = match l.foes.iter().find(|e| e.id == id) {
            Some(e) if e.kind.flies() => (e.vel.y + (far - arm.stand(reach)) * 1.5).clamp(12.0, t::SPEED_MAX),
            _ => (far * 0.9).clamp(20.0, 60.0),
        };
    }
}

/// While flying back for another run.
pub fn fall_back(at: Vec3, mind: &mut Mind, wish: &mut Wish) {
    if let Some(y) = mind.back_to {
        if at.y <= y + 4.0 {
            mind.back_to = None;
        } else {
            wish.speed = t::SPEED_MIN;
            wish.z = wish.z.max(34.0);
        }
    }
}

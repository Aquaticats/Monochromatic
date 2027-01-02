//! Anvil:
//! no gun at all,
//! but more and heavier bombs than any other plane,
//! with fins that steer them.
/// Import the two helpers that say where a bomb starts and where it lands.
/// What:
///     `bomb_start` gives the movement a bomb leaves a plane with,
///     and `bomb_spot` follows a bomb until it meets the land,
///     returning the place where it comes down.
/// Why:
///     The Anvil's aiming needs to know where a bomb lands before it drops it,
///     and both the fins and the every-plane bombs fall by the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bombSpot, bombStart } from '../weapons';
/// ```
use super::super::weapons::{bomb_spot, bomb_start};
/// Import everything the arms module shares.
/// What:
///     This brings the shared types of the arms module into scope,
///     such as `Arm`,
///     `Gunner`,
///     `Spent`,
///     `Feed`,
///     `Sort`,
///     `Fx`,
///     `Look`,
///     `Target`,
///     `Upgrades` and `t`.
/// Why:
///     Bombs are one `Arm` among the others,
/// and a drop is a falling shot of a `Sort` of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './mod';
/// ```
use super::*;

/// The weapon of the Anvil:
/// its bomb bay.
/// What:
///     `struct Bombs` is a marker type with no fields,
///     one value of which stands for this weapon in the game's list of arms.
/// Why:
///     The game keeps one value of each kind of weapon,
///     and this one says the weapon is the Anvil's bombs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Bombs {}
/// ```
pub struct Bombs;
/// The arithmetic of a falling bomb that the Anvil's firing and planning share.
/// What:
///     The `impl Bombs` block works out where a bomb leaves the plane and comes down,
///     how long it falls,
///     and where a line from the plane meets the land.
/// Why:
///     Both the fins' pull and the computer's choice of where to bomb start from the same natural fall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Bombs {
///   export function natural(terrain: Terrain, at: Vec3, vel: Vec3): [Vec3, Vec3];
///   export function fall(from: Vec3, to: Vec3, vel: Vec3): number;
///   export function ground(terrain: Terrain, from: Vec3, way: Vec3): Vec3;
/// }
/// ```
impl Bombs {
    /// Where the next bomb leaves the plane,
    /// and where it comes down if nothing steers it.
    /// What:
    ///     `fn natural` returns the release point a little under the plane,
    ///     and the spot on the ground the bomb reaches with no fins at work.
    /// Why:
    ///     A bomb dropped straight falls short of the point below the plane,
    ///     since it keeps the plane's movement;
    ///     this is the mark the fins then move it away from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function natural(terrain: Terrain, at: Vec3, vel: Vec3): [Vec3, Vec3] {
    ///   const from = sub(at, scale(Vec3.Z, RACK));
    ///   return [from, bombSpot(terrain, from, bombStart(vel), [0, 0])];
    /// }
    /// ```
    fn natural(terrain: &Terrain, at: Vec3, vel: Vec3) -> (Vec3, Vec3) {
        let from = at - Vec3::Z * t::RACK;
        return (from, bomb_spot(terrain, from, bomb_start(vel), Vec2::ZERO))
    }
    /// Seconds until a bomb has fallen this far.
    /// What:
    ///     `fn fall` solves the fall under gravity for the time it takes to drop from the height of `from` to the height of `to`,
    ///     starting with the upward speed the plane gave the bomb.
    /// Why:
    ///     The fins move the bomb sideways while it falls,
    ///     so how long it falls decides how far sideways they can pull it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fall(from: Vec3, to: Vec3, vel: Vec3): number {
    ///   const v = bombStart(vel).z, h = Math.max(from.z - to.z, 1);
    ///   return (Math.sqrt(v * v + 2 * GRAVITY * h) + v) / GRAVITY;
    /// }
    /// ```
    fn fall(from: Vec3, to: Vec3, vel: Vec3) -> f32 {
        let (v, h) = (bomb_start(vel).z, (from.z - to.z).max(1.0));
        return ((v * v + 2.0 * t::GRAVITY * h).sqrt() + v) / t::GRAVITY
    }
    /// The place where a line from the plane meets the land.
    /// What:
    ///     `fn ground` walks along the line in growing steps until it dips under the land,
    ///     and returns the last point it found.
    /// Why:
    ///     The fins pull the bomb towards where the pilot points,
    ///     and this gives the point on the ground the pilot is pointing at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ground(terrain: Terrain, from: Vec3, way: Vec3): Vec3
    /// ```
    fn ground(terrain: &Terrain, from: Vec3, way: Vec3) -> Vec3 {
        let mut far = 4.0;
        while far < 160.0 {
            let p = from + way * far;
            let over = p.z - terrain.surface(p.truncate());
            if over <= 0.0 {
                return p;
            }
            far += (over * 0.5).clamp(0.5, 6.0);
        }
        return from + way * far
    }
}
/// The Anvil's bomb bay as one of the game's weapons.
/// What:
///     `impl Arm for Bombs` is a trait implementation:
///     it fills in what the `Arm` trait asks of every weapon,
///     its name,
///     its upgrades,
///     its firing and its aiming.
/// Why:
///     The game holds every weapon behind the same `Arm` trait,
///     so a plane fires its own kind without knowing which weapon that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bombs implements the Arm interface.
/// ```
impl Arm for Bombs {
    /// What:
    ///     `fn name` returns the weapon's name as text fixed in the program,
    ///     which the shop shows beside the plane.
    /// Why:
    ///     The player reads the name in the shop and on the loading screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string { return 'Bomb bay'; }
    /// ```
    fn name(&self) -> &'static str {
        return "Bomb bay"
    }
    /// One line in the shop saying what the weapon does.
    fn note(&self) -> &'static str {
        return "No gun, but heavy bombs one after the other"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("Quicker racks", "Less time between two bombs"), ("Heavier bombs", "More harm, and a wider blast"), ("Bigger fins", "Bombs steer farther to where you point")]
    }
    /// Bombs come from the rack,
    /// not from a tank of fuel or a stock of shots.
    fn feed(&self) -> Feed {
        return Feed::Bombs
    }
    /// Drops one bomb,
    /// with the fins pulling it towards where the pilot points.
    /// What:
    ///     `fn fire` works out the pull of the fins from the place the pilot points to,
    ///     takes the harmless fall of the bomb as its start,
    ///     and pushes one bomb into the gunner's shot list.
    /// Why:
    ///     The Anvil's bombs steer a little,
    ///     so the player can drop on a target ahead without diving at it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [quick, heavy] = g.level;
    ///   const [from, spot] = Bombs.natural(g.terrain, g.at, g.vel);
    ///   const mid = normalizeOr(sub(spot, from), neg(Vec3.Z));
    ///   const pull = ...;
    ///   const sort = { kind: 'Bomb', blast: BOMB_BLAST[g.racks] * HEAVY_BLAST[heavy], pull, big: 1 + heavy };
    ///   g.shots.push([{ sort, vel: bombStart(g.vel), damage: ..., life: 6, drop: GRAVITY, lead: g.lead, foe: g.foe }, from]);
    ///   return { cool: RACK_GAP[quick], bombs: 1, shots: 0, fuel: 0, kick: Vec3.ZERO };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [quick, heavy, _] = g.level;
        let (from, spot) = Self::natural(g.terrain, g.at, g.vel);
        let mid = (spot - from).normalize_or(-Vec3::Z);
        // The fins take it to where the pilot points, as far as they can.
        // What: `map_or` is a method on `Option<Vec3>`:
        //       when there is a value it applies the closure,
        //       when there is none it returns the fallback.
        //       The closure here is `|a| ...`, a block of code passed as a value.
        // Why:  Without a mouse or a stick the plane drops its bombs with no pull at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pull = g.aim === undefined ? [0, 0] : (() => { ... })();
        // ```
        let pull = g.aim.map_or(Vec2::ZERO, |a| {
            let to = Self::ground(g.terrain, from, limit(a, mid, g.cone));
            let time = Self::fall(from, to, g.vel);
            return (to - spot).truncate() * 2.0 / (time * time)
        });
        let sort = Sort::Bomb { blast: t::BOMB_BLAST[g.racks] * t::HEAVY_BLAST[heavy], pull, big: 1 + heavy as u8 };
        g.shots.push((Shot { sort, vel: bomb_start(g.vel), damage: t::BOMB_DAMAGE[g.racks] * t::HEAVY_HARM[heavy] * g.force, life: 6.0, drop: t::GRAVITY, lead: g.lead, foe: g.foe }, from));
        return Spent { cool: t::RACK_GAP[quick], bombs: 1, ..default() }
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32 {
        return t::BOMB_DAMAGE[0]
    }
    /// The middle of what the bombs can reach:
    /// the way the natural fall goes.
    fn mid(&self, s: &Stance) -> Vec3 {
        let (from, spot) = Self::natural(s.terrain, s.at, s.vel);
        return (spot - from).normalize_or(-Vec3::Z)
    }
    /// Can the bombs hurt this kind of enemy?
    /// Only what stands or rolls on the ground,
    /// not what flies.
    fn fits(&self, k: FoeKind) -> bool {
        return k.grounded()
    }
    /// How far from the middle the fins can pull the bomb,
    /// in degrees,
    /// after the "Bigger fins" upgrade.
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::ANVIL.aim;
        return a + (b - a) * up.of(Kind::Anvil)[2] as f32 / 3.0
    }
    /// Nearest and farthest that a target may be below the plane,
    /// in units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (4.0, 130.0)
    }
    /// How far in front of a still target it is best used,
    /// in units.
    fn stand(&self, _: f32) -> f32 {
        return 0.0
    }
    /// Harm in a second to something in its sights,
    /// for the computer to compare weapons.
    fn power(&self, up: &Upgrades) -> f32 {
        let [quick, heavy, _] = up.of(Kind::Anvil);
        return t::BOMB_DAMAGE[up.bombs] * t::HEAVY_HARM[heavy] / t::RACK_GAP[quick] * 0.6
    }
    /// Where to be to bring building `i` down.
    /// What:
    ///     `fn siege` returns the place above the building from which bombs land on it.
    /// Why:
    ///     The computer has to fly over a building at the height and in the line its bombs fall along.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// siege(l: Look, i: number): Vec2 | undefined {
    ///   return this.post(l, targetSite(l.terrain.sites[i]));
    /// }
    /// ```
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        return Some(self.post(l, &super::super::wing::target_site(&l.terrain.sites[i])))
    }
    /// How well a target is under the plane for bombing,
    /// from 0 to 1.
    /// What:
    ///     `fn bears` projects the plane's movement forward for the time a bomb falls,
    ///     and scores how near that spot is to the target.
    /// Why:
    ///     The computer's planner needs a quick score without simulating a bomb.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bears(l: Look, q: Vec3, x: Target): number
    /// ```
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        // Over it, as far before it as a bomb still flies on.
        let time = ((2.0 * (q.z - x.top).max(1.0)) / t::GRAVITY).sqrt() * 0.8;
        let spot = Vec2::new(q.x + l.vel().x * time, q.y + l.vel().y * time);
        if q.z < x.top { return 0.0 } else { return (1.0 - (spot.distance(x.at.truncate()) - x.r * 0.7).max(0.0) / 9.0).max(0.0) }
    }
    /// Where the plane should be to have the target under its bombs.
    /// What:
    ///     `fn post` returns the place above the target,
    ///     a little to the side at most,
    ///     and high enough for a bomb to fall clear of its walls.
    /// Why:
    ///     The computer's planner asks this for every building it considers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(l: Look, x: Target): Vec2
    /// ```
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Over it, a little to the side at most, with room for its walls.
        let w = x.r * 0.4;
        return Vec2::new(l.at.x.clamp(x.at.x - w, x.at.x + w), l.at.z.clamp(x.top + 11.0, x.top + 27.0))
    }
    /// Where to drop the next bomb to hurt something worth it,
    /// if there is anything.
    /// What:
    ///     `fn pick` scores every place a bomb could be dropped by what it would do to the enemies and buildings around it,
    ///     and returns the way to the best place above a threshold.
    /// Why:
    ///     The computer drops bombs when a spot is worth the bomb,
    ///     and is more sparing when few bombs are left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(l: Look): Vec3 | undefined
    /// ```
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.p.gun_ready() {
            return None;
        }
        let [_, heavy, _] = l.up.of(Kind::Anvil);
        let (from, spot) = Self::natural(l.terrain, l.at, l.vel());
        let mid = (spot - from).normalize_or(-Vec3::Z);
        let cone = self.cone(l.up);
        let (blast, harm) = (t::BOMB_BLAST[l.up.bombs] * t::HEAVY_BLAST[heavy], t::BOMB_DAMAGE[l.up.bombs] * t::HEAVY_HARM[heavy]);
        let falling = |to: Vec3, r: f32| return l.falling.iter().filter(|b| return b.0.truncate().distance(to.truncate()) < r).map(|b| return b.1 * 0.85).sum::<f32>();
        let time = Self::fall(from, spot, l.vel());
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, worth: f32| {
            let way = (to - from).normalize_or(mid);
            if between(way, mid) <= cone && best.is_none_or(|b| return worth > b.0) {
                best = Some((worth, way));
            }
        };
        // What one bomb there does to everything around it.
        let around = |to: Vec3| {
            let mut sum = 0.0;
            for f in l.foes.iter().filter(|f| return f.kind.grounded()) {
                let at = f.at + f.vel * time;
                let d = (at.distance(to) - f.size * 0.6).max(0.0);
                if d < blast && falling(at, blast * 0.7) < f.hull {
                    sum += value(f) * (harm * (1.0 - 0.55 * d / blast) / f.hull).min(1.0);
                }
            }
            for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, _)| return l.sites.standing(*i)) {
                let d = (s.pos.distance(to.truncate()) - s.r).max(0.0);
                if d < blast * 0.5 && falling(s.pos.extend(0.0), s.r + blast * 0.4) < l.sites.list[i].hull {
                    sum += l.wants(i) * (harm * (1.0 - 0.6 * d / blast) / l.sites.list[i].hull).min(1.0) * 1.6;
                }
            }
            return sum
        };
        for f in l.foes.iter().filter(|f| return f.kind.grounded() && (-10.0..90.0).contains(&(f.at.y - l.at.y))) {
            let to = f.at + f.vel * time;
            offer(to, around(to));
        }
        for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, s)| return l.sites.standing(*i) && worth_site(s.kind) > 0.4 && (-20.0..100.0).contains(&(s.pos.y - l.at.y))) {
            // The nearest part of its roof, or its middle.
            let near = spot.truncate().clamp(s.pos - Vec2::splat(s.r * 0.6), s.pos + Vec2::splat(s.r * 0.6));
            for q in [near, s.pos] {
                let to = q.extend(l.terrain.surface(q));
                if l.terrain.site_at(q) == Some(i) {
                    offer(to, around(to));
                }
            }
        }
        // What: `filter` keeps a `Some` only when the closure says yes,
        //       and `map` changes the value inside a `Some`.
        // Why:  A drop worth less than the threshold is no drop at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return best !== undefined && best[0] > (l.p.bombs < 8 ? 0.55 : 0.22) ? best[1] : undefined;
        // ```
        return best.filter(|b| return b.0 > if l.p.bombs < 8 { 0.55 } else { 0.22 }).map(|b| return b.1)
    }
    /// How much a spot lies below the plane where bombs fall,
    /// from 0 to 1,
    /// for the enemy to keep away from it.
    fn covers(&self, from: Vec3, at: Vec3, _: f32, _: f32, _: [usize; 3]) -> f32 {
        // Below it and a little ahead.
        let d = at - from;
        if d.z > -4.0 { return 0.0 } else { return (1.0 - (d - Vec3::new(0.0, 18.0, d.z)).length() / 34.0).max(0.0) }
    }
}

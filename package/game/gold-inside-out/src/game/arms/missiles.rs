//! Falcon:
//! a few heavy missiles that follow their target,
//! as long as the plane keeps it in front.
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
///     `Upgrades`,
///     `first_hit`,
///     `Meets` and `t`.
/// Why:
///     Missiles are one `Arm` among the others,
///     and `first_hit` with `Meets` tells whether land or a building stands in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './mod';
/// ```
use super::*;

/// Buildings have numbers too,
/// above those of anything that moves.
pub const SITES: u32 = 1_000_000;

/// The weapon of the Falcon:
/// its homing missiles.
/// What:
///     `struct Missiles` is a marker type with no fields,
///     one value of which stands for this weapon in the game's list of arms.
/// Why:
///     The game keeps one value of each kind of weapon,
///     and this one says the weapon is the Falcon's missiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Missiles {}
/// ```
pub struct Missiles;
/// The places on and around a plane that its missiles use.
/// What:
///     The `impl Missiles` block holds where the rails stand under the wings,
///     and which part of a building a missile flies at.
/// Why:
///     The shots,
///     the effects and the computer's aiming all need the same points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Missiles {
///   export const RAILS: Vec3[] = [...];
///   export function wall(s: Site): Vec3;
/// }
/// ```
impl Missiles {
    /// The four rails:
    /// two under each wing.
    const RAILS: [Vec3; 4] = [Vec3::new(0.34, 0.10, -0.12), Vec3::new(-0.34, 0.10, -0.12), Vec3::new(0.54, -0.08, -0.12), Vec3::new(-0.54, -0.08, -0.12)];
    /// The part of a building that a missile flies at.
    /// What:
    ///     `fn wall` returns the point on a building's wall a missile aims at:
    ///     up from the base by a share of its height,
    ///     and out from its middle by half its radius.
    /// Why:
    ///     A missile must meet the wall of a building rather than its middle,
    ///     since the middle is inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function wall(s: Site): Vec3 {
    ///   return sub(s.pos.extend(s.base + s.tall * 0.62), scale(Vec3.Y, s.r * 0.5));
    /// }
    /// ```
    pub fn wall(s: &crate::world::buildings::Site) -> Vec3 {
        return s.pos.extend(s.base + s.tall * 0.62) - Vec3::Y * s.r * 0.5
    }
}
/// The Falcon's missiles as one of the game's weapons.
/// What:
///     `impl Arm for Missiles` is a trait implementation:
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
/// // Missiles implements the Arm interface.
/// ```
impl Arm for Missiles {
    /// What:
    ///     `fn name` returns the weapon's name as text fixed in the program,
    ///     which the shop shows beside the plane.
    /// Why:
    ///     The player reads the name in the shop and on the loading screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string { return 'Homing missiles'; }
    /// ```
    fn name(&self) -> &'static str {
        return "Homing missiles"
    }
    /// One line in the shop saying what the weapon does.
    fn note(&self) -> &'static str {
        return "Heavy missiles that follow what you keep in front of you"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("More at once", "One more missile each time, each after its own target"), ("Bigger warhead", "More harm, and a wider blast"), ("Sharper fins", "They turn harder and fly faster")]
    }
    /// The order in which the computer buys the upgrades:
    /// the bigger warhead first,
    /// then the sharper fins,
    /// then more missiles at once.
    fn order(&self) -> [u8; 3] {
        return [2, 1, 0]
    }
    /// Fires as many missiles as the upgrade allows and the load has left.
    /// What:
    ///     `fn fire` lists every enemy and building in front of the plane inside its cone,
    ///     sorts them by how near they are to where the pilot points,
    ///     and sends one missile after each,
    ///     the rest after the first ones again while those still need more.
    /// Why:
    ///     A missile follows its target for as long as the plane keeps it in front,
    ///     so the plane fires them together and lets each follow its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [more, big, fins] = g.level;
    ///   const damage = MISSILE_DAMAGE[big] * g.force;
    ///   const line = ...;
    ///   const marks = [...]; // one per target, nearest to the aim first
    ///   const n = Math.min(MISSILES[more], g.left, 1);
    ///   ...
    ///   return { cool: MISSILE_GAP, shots: used, bombs: 0, fuel: 0, kick: Vec3.ZERO };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [more, big, fins] = g.level;
        let damage = t::MISSILE_DAMAGE[big] * g.force;
        // What is in front, the nearest to where the pilot points first. Things that move, then walls.
        let line = g.aim.map_or(g.mid, |a| return limit(a, g.mid, g.cone));
        let mut marks: Vec<(f32, u32, Vec3, f32)> = Vec::new();
        for f in g.list {
            let d = f.at - g.at;
            if d.length() < t::MISSILE_RANGE && between(d, g.mid) <= g.cone && clear(g.terrain, g.at, f.at, 6.0) {
                let give = (f.size / d.length().max(1.0)).arctan().to_degrees();
                marks.push(((between(d, line) - give).max(0.0) + d.length() * 0.02, f.id, f.at, f.hull));
            }
        }
        for (i, s) in g.terrain.sites.iter().enumerate().filter(|(i, s)| return !g.foe && s.kind != Built::Pad && g.sites.standing(*i)) {
            let to = Self::wall(s);
            let d = to - g.at;
            if d.length() < t::MISSILE_RANGE && between(d, g.mid) <= g.cone && first_hit(g.terrain, g.sites, g.at, d.normalize() * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i) {
                let give = (s.r / d.length().max(1.0)).arctan().to_degrees();
                marks.push(((between(d, line) - give).max(0.0) + d.length() * 0.02 + 1.5, SITES + i as u32, to, g.sites.list[i].hull));
            }
        }
        marks.sort_by(|a, b| return a.0.total_cmp(&b.0));
        let n = t::MISSILES[more].min(g.left).max(1);
        let mut used = 0;
        for k in 0..n as usize {
            // Each after its own target. The rest after the first ones again, while they need more.
            let mark = if marks.is_empty() {
                None
            } else if k < marks.len() {
                Some(marks[k])
            } else {
                marks.iter().copied().find(|m| return m.3 > damage * (1 + k / marks.len()) as f32)
            };
            if k > 0 && mark.is_none() {
                break;
            }
            let from = g.at + g.turn * (Self::RAILS[(g.barrel as usize + k) % 4] * t::PLANE_SIZE);
            let way = mark.map_or(line, |m| return limit((m.2 - from).normalize_or(line), g.mid, g.cone));
            let sort = Sort::Missile { mark: mark.map_or(0, |m| return m.1), by: g.id, cone: g.cone, fins: t::MISSILE_TURN[fins], top: t::MISSILE_SPEED[fins], blast: t::MISSILE_BLAST[big], big: big as u8 };
            // It drops off the rail with the plane's movement, and its own engine does the rest.
            g.shoot(from, way * t::MISSILE_START, sort, t::MISSILE_DAMAGE[big], t::MISSILE_LIFE, 0.0);
            g.fx.push(Fx::Launch { at: from, way, vel: g.vel, foe: g.foe });
            used += 1;
        }
        return Spent { cool: t::MISSILE_GAP, shots: used, ..default() }
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32 {
        return t::MISSILE_DAMAGE[0]
    }
    /// How far from the nose the missiles can be fired,
    /// in degrees.
    fn cone(&self, _: &Upgrades) -> f32 {
        return t::FALCON.aim.0
    }
    /// Nearest and farthest that a target may be in front,
    /// in units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (18.0, t::MISSILE_RANGE)
    }
    /// Harm in a second to something in its sights,
    /// for the computer to compare weapons.
    fn power(&self, up: &Upgrades) -> f32 {
        let [more, big, _] = up.of(Kind::Falcon);
        return t::MISSILE_DAMAGE[big] * t::MISSILES[more] as f32 / t::MISSILE_GAP * 0.8
    }
    /// Where to be to bring building `i` down.
    /// What:
    ///     `fn siege` looks for a place that can see the building's wall inside the cone and with nothing in the way:
    ///     where the plane is,
    ///     then the place beside it,
    ///     then higher and higher above that place.
    /// Why:
    ///     A missile needs to keep its target in front until it arrives,
    ///     so the plane must have a clear line to the building.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// siege(l: Look, i: number): Vec2 | undefined
    /// ```
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let s = &l.terrain.sites[i];
        let post = self.post(l, &super::super::wing::target_site(s));
        let sees = |p: &Vec2| {
            let at = Vec3::new(p.x, l.at.y, p.y);
            let d = Self::wall(s) - at;
            return between(d, Vec3::Y) < self.cone(l.up) * 0.7 && first_hit(l.terrain, l.sites, at, d.normalize_or(Vec3::Y) * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i)
        };
        // From where it is, from the nearest place that has it in front, or from higher and higher up.
        return [Vec2::new(l.at.x, l.at.z), post].into_iter().chain((0..6).map(|k| return Vec2::new(post.x, (s.base + s.tall * 0.6 + k as f32 * 7.0).min(t::CEILING - 1.0)))).find(sees)
    }
    /// Where the plane should be to have the target in its missiles' sights.
    /// What:
    ///     `fn post` returns the nearest place in front of the target that keeps it well inside the cone.
    /// Why:
    ///     A missile follows only while the plane keeps its target in front,
    ///     so the plane should stand near the middle of the cone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(l: Look, x: Target): Vec2 {
    ///   return lineUp(l.at, x, this.cone(l.up) * 0.75);
    /// }
    /// ```
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Well inside its cone: it has to stay there until the missile arrives.
        return line_up(l.at, x, self.cone(l.up) * 0.75)
    }
    /// Where to point the missiles now to hit something worth it,
    /// if there is anything.
    /// What:
    ///     `fn pick` waits until the gun is ready,
    ///     scores each enemy and building in reach by what it is worth against what the missile would spend,
    ///     and returns the way to the best one above a threshold.
    /// Why:
    ///     Every missile costs a lot,
    ///     so the computer fires only at something worth it that no missile on its way will already finish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(l: Look): Vec3 | undefined
    /// ```
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.p.gun_ready() {
            return None;
        }
        // Every missile costs a lot: only on something worth it, that no other missile will finish.
        let (cone, damage) = (self.cone(l.up), t::MISSILE_DAMAGE[l.up.of(Kind::Falcon)[1]]);
        let least = 3.0;
        let coming = |id: u32| return l.chased.iter().filter(|c| return c.0 == id).map(|c| return c.1).sum::<f32>();
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, worth: f32| {
            let d = to - l.at;
            let score = worth / (1.0 + d.length() * 0.004 + between(d, Vec3::Y) / cone * 0.4);
            if best.is_none_or(|b| return score > b.0) {
                best = Some((score, d.normalize_or(Vec3::Y)));
            }
        };
        for f in l.foes.iter().filter(|f| return !f.doomed && !matches!(f.kind, FoeKind::Mine | FoeKind::Seeker)) {
            let (d, left) = (f.at - l.at, f.hull - coming(f.id));
            // With room to keep it in front until the missile arrives.
            if left > 0.0 && (16.0..t::MISSILE_RANGE * 0.9).contains(&d.length()) && between(d, Vec3::Y) < cone * 0.8 && value(f) >= least && clear(l.terrain, l.at, f.at, 6.0) {
                offer(f.at, value(f) * (damage / left.max(damage * 0.35)).min(1.4));
            }
        }
        for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, _)| return l.site(*i)) {
            let (to, left) = (Self::wall(s), l.sites.list[i].hull - l.sites.list[i].burns.rest() - coming(SITES + i as u32));
            let d = to - l.at;
            if left > 0.0
                && worth_site(s.kind) > 0.6
                && (24.0..t::MISSILE_RANGE * 0.8).contains(&d.length())
                && between(d, Vec3::Y) < cone * 0.7
                && first_hit(l.terrain, l.sites, l.at, d.normalize() * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i)
            {
                offer(to, l.wants(i) * 0.8);
            }
        }
        // What: The tail is the return value,
        //       and `Option::map` changes the pair inside a `Some` to just its way.
        // Why:  `None` tells the caller there is nothing worth a missile.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return best === undefined ? undefined : best[1];
        // ```
        return best.map(|b| return b.1)
    }
    /// How much a spot lies in the way of the missiles,
    /// from 0 to 1,
    /// for the enemy to keep away from it.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        // It follows wherever you go inside the cone, so only the middle of it is worth fearing.
        return cover(at - from, t::MISSILE_RANGE * 0.8, size, cone * 0.35) * 0.6
    }
    /// Where an enemy armed with missiles wants to be:
    /// near your front while it is loaded,
    /// and further away and higher while it loads.
    /// What:
    ///     `fn haunt` returns a spot relative to your plane,
    ///     where the first number is to the right,
    ///     the second ahead and the third above,
    ///     in units.
    /// Why:
    ///     A missile flies wherever the plane keeps its target in front,
    ///     so the enemy stays in front of its own target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// haunt(ready: boolean, stats: FoeStats): Vec3 | undefined {
    ///   return ready ? new Vec3(14, 88, 2) : new Vec3(38, 98, 4);
    /// }
    /// ```
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        return Some(if ready { Vec3::new(14.0, 88.0, 2.0) } else { Vec3::new(38.0, 98.0, 4.0) })
    }
}

/// Which way a missile turns to meet something:
/// ahead of it,
/// as far as it moves until then.
/// What:
///     `fn chase` returns a unit direction from `at` towards where the target `to` will be after the missile reaches it,
///     taking the missile's own speed from `vel` and the target's movement from `own`.
/// Why:
///     A missile steers towards a lead point,
///     so it meets a moving target instead of following behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chase(at: Vec3, vel: Vec3, to: Vec3, own: Vec3): Vec3 {
///   const speed = Math.max(length(vel), 30);
///   const time = Math.min(distance(to, at) / speed, 1.6);
///   return normalizeOr(add(to, sub(scale(own, time), at)), normalizeOr(vel, Vec3.Y));
/// }
/// ```
pub fn chase(at: Vec3, vel: Vec3, to: Vec3, own: Vec3) -> Vec3 {
    let speed = vel.length().max(30.0);
    let time = (to.distance(at) / speed).min(1.6);
    return (to + own * time - at).normalize_or(vel.normalize_or(Vec3::Y))
}

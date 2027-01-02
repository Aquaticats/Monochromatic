//! Tempest:
//! lightning that jumps from one enemy to the next.
//!
//! What:
//!     `lightning.rs` holds `Lightning`,
//!     the Tempest's weapon:
//!     the tests that say whether a strike can reach a thing,
//!     its three upgrades,
//!     what one strike does as it jumps on,
//!     and where the computer aims it.
//! Why:
//!     A Tempest fights with one strike that loses force at every jump,
//!     and the rules of that weapon stand in a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Lightning implements Arm {
//!   name() { return 'Lightning'; }
//!   fire(g: Gunner): Spent { /* one strike that jumps on to the nearest thing each time */ }
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Gunner` and `Spent` for one strike,
///     `Look` and `Target` for the computer's planning,
///     and `Built` for the pads a strike does not start on.
/// Why:
///     `Lightning::fire` lists the enemies and buildings a jump may reach,
///     and `Lightning::pick` scores them for the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// Tempest:
/// lightning that jumps from one enemy to the next.
pub struct Lightning;
/// What:
///     `impl Lightning` holds the three tests the Tempest reads its target with:
///     `starts` says whether a strike from the nose can reach a thing,
///     `wall` picks the part of a building nearest to the line of the strike,
///     and `nose` gives the point a strike starts from.
/// Why:
///     Firing a strike and picking one for the computer both need those tests,
///     so they are written once on the weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Lightning {
///   export function starts(d: Vec3, mid: Vec3, r: number, range: number, cone: number): boolean;
///   export function wall(nose: Vec3, s: Site): Vec3;
///   export function nose(turn: Quat, at: Vec3): Vec3;
/// }
/// ```
impl Lightning {
    /// Can a strike from the nose start with something here?
    fn starts(d: Vec3, mid: Vec3, r: f32, range: f32, cone: f32) -> bool {
        let far = d.length();
        return d.dot(mid) > 1.0 && far - r < range && between(d / far, mid) <= cone + (r / far).min(1.0).arctan().to_degrees()
    }
    /// The part of a building nearest to the line of a strike.
    fn wall(nose: Vec3, s: &crate::world::buildings::Site) -> Vec3 {
        return s.pos.extend(nose.z.clamp(s.base + s.tall * 0.35, s.base + s.tall * 0.92))
    }
    /// Where a strike leaves the plane:
    /// a little above its middle,
    /// along its up line.
    fn nose(turn: Quat, at: Vec3) -> Vec3 {
        return at + turn * (Vec3::Y * 0.88 * t::PLANE_SIZE)
    }
}
/// What:
///     `impl Arm for Lightning` writes the Tempest's lightning behind the shared `Arm` trait.
/// Why:
///     The game holds every weapon beside each other as one `Arm`,
///     and a Tempest fires one strike that jumps on from one thing to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Lightning implements the Arm interface.
/// ```
impl Arm for Lightning {
    /// Called "Lightning" on the screen and in the shop.
    fn name(&self) -> &'static str {
        return "Lightning"
    }
    /// One line in the shop saying the lightning jumps from enemy to enemy.
    fn note(&self) -> &'static str {
        return "Lightning that jumps from enemy to enemy"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("More jumps", "One strike hits more enemies"), ("Faster strikes", "Less time between two strikes"), ("Longer reach", "Farther, wider, and longer jumps")]
    }
    /// What:
    ///     `fn fire` lists every enemy in sight and every standing building,
    ///     takes the nearest that the first jump can reach and the nearest to that for each jump after,
    ///     and loses force at each jump.
    /// Why:
    ///     One trigger pull hits a chain of things,
    ///     and a strike that reaches nothing still draws a short spark in the air.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [jumps, fast, long] = g.level;
    ///   const nose = Lightning.nose(g.turn, g.at);
    ///   /* list what a jump may hit, then jump to the nearest each time */
    ///   return { cool: t.ARC_GAP[fast], shots: 1, bombs: 0, fuel: 0, kick: Vec3.ZERO };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        /// What one thing a jump may reach is:
        /// an enemy machine or a building site.
        #[derive(Clone, Copy)]
        enum What {
            /// An enemy machine,
            /// named by its entity number.
            Foe(/** The enemy machine's entity number as `Seen` reports it. */ Entity),
            /// A building site,
            /// named by its index.
            Site(/** The building's index in the terrain's site list. */ usize),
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
        let aim = g.aim.map(|a| return limit(a, g.mid, g.cone));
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
                    let off = aim.filter(|_| return jump == 0).map_or(0.0, |a| return (between(d.normalize_or(g.mid), a) - (r / d.length().max(r + 0.1)).arctan().to_degrees()).max(0.0) * 4.0);
                    return ok.then_some((i, near + off))
                })
                .min_by(|a, b| return a.1.total_cmp(&b.1));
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
        return Spent { cool: t::ARC_GAP[fast], shots: 1, ..default() }
    }
    /// A strike starts at the nose,
    /// the same point `Lightning::nose` gives.
    fn muzzle(&self, turn: Quat, at: Vec3) -> Vec3 {
        return Self::nose(turn, at)
    }
    /// Harm of the first jump of a new Tempest.
    fn harm(&self) -> f32 {
        return t::ARC_DAMAGE
    }
    /// The Tempest's aim cone,
    /// in degrees,
    /// wider with the third upgrade.
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::TEMPEST.aim;
        return a + (b - a) * up.of(Kind::Tempest)[2] as f32 / 3.0
    }
    /// Nearest and farthest that a target may be in front,
    /// from 6 units to the arc range of the third upgrade plus a little.
    fn reach(&self, up: &Upgrades) -> (f32, f32) {
        return (6.0, t::ARC_RANGE[up.of(Kind::Tempest)[2]] + 6.0)
    }
    /// Harm in a second:
    /// one strike's harm over the gap the second upgrade sets.
    fn power(&self, up: &Upgrades) -> f32 {
        return t::ARC_DAMAGE / t::ARC_GAP[up.of(Kind::Tempest)[1]]
    }
    /// Lightning always has a place to bring a building down from:
    /// its usual post.
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        return Some(self.post(l, &super::wing::target_site(&l.terrain.sites[i])))
    }
    /// Where to stand for a target:
    /// the nearest place that has it well inside the cone.
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        return line_up(l.at, x, self.cone(l.up))
    }
    /// The enemy or building in reach that is worth the most,
    /// counting the jumps on to others as well.
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let nose = Self::nose(l.p.turn(), l.at);
        let [jumps, _, long] = l.up.of(Kind::Tempest);
        let (range, cone) = (t::ARC_RANGE[long], self.cone(l.up));
        // Where the strike would jump on to counts as well.
        let rest = |from: Vec3| {
            let mut near: Vec<(f32, f32)> = l.foes.iter().filter(|f| return !matches!(f.kind, FoeKind::Mine)).map(|f| return (f.at.distance(from), value(f) / (0.4 + f.hull / self.power(l.up)))).filter(|x| return x.0 > 0.1 && x.0 < t::ARC_JUMP_RANGE[long]).collect();
            near.sort_by(|a, b| return a.0.total_cmp(&b.0));
            return near.iter().take(t::ARC_JUMPS[jumps] as usize - 1).map(|x| return x.1 * 0.5).sum::<f32>()
        };
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, r: f32, worth: f32| {
            let d = to - nose;
            if worth > 0.0 && Self::starts(d, Vec3::Y, r, range, cone) && best.is_none_or(|b| return worth > b.0) {
                best = Some((worth, limit(d.normalize_or(Vec3::Y), Vec3::Y, cone)));
            }
        };
        let power = self.power(l.up);
        for f in l.foes.iter().filter(|f| return !matches!(f.kind, FoeKind::Mine) || looms(f, l.at, l.vel())) {
            offer(f.at, 0.0, value(f) / (0.4 + f.hull / power) + rest(f.at));
        }
        for (i, s) in l.terrain.sites.iter().enumerate() {
            if l.site(i) {
                offer(Self::wall(nose, s), s.r * 0.6, 0.35 * l.wants(i));
            }
        }
        return best.map(|b| return b.1)
    }
    /// How much of a spot the strike's cone covers,
    /// sized by the third upgrade.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32 {
        return cover(at - from, t::ARC_RANGE[level[2]] + t::PLANE_SIZE, size * 0.5, cone)
    }
}

//! Broadside:
//! rows of guns on both sides that point sideways and a little down.
//! It fights what it flies along,
//! as the old gunships did.
/// Import everything the arms module shares.
/// What:
///     This brings the shared types of the arms module into scope,
///     such as `Arm`,
///     `Gunner`,
///     `Spent`,
///     `Feed`,
///     `Gun`,
///     `Sort`,
///     `Fx`,
///     `Look`,
///     `Target`,
///     `Upgrades` and `t`.
/// Why:
///     The side guns are one `Arm` among the others,
/// and their `Gun` says where shots fired sideways go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './mod';
/// ```
use super::*;

/// The weapon of the Broadside:
/// the rows of guns on both of its sides.
/// What:
///     `struct SideGuns` is a marker type with no fields,
///     one value of which stands for this weapon in the game's list of arms.
/// Why:
///     The game keeps one value of each kind of weapon,
///     and this one says the weapon is the Broadside's side guns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SideGuns {}
/// ```
pub struct SideGuns;
/// The geometry of the Broadside's guns.
/// What:
///     The `impl SideGuns` block holds the facts about where the guns stand and which way they point,
///     shared by the weapon's firing and by the computer's aiming.
/// Why:
///     The shots and the planning must agree on where the barrels are and where they look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace SideGuns {
///   export const PORTS = [0.44, 0.27, -0.30, -0.46];
///   export function middle(nose: Vec3, side: number): Vec3;
///   export function sideOf(nose: Vec3, d: Vec3): number;
/// }
/// ```
impl SideGuns {
    /// Where the guns of one side stand along the hull.
    const PORTS: [f32; 4] = [0.44, 0.27, -0.30, -0.46];
    /// The middle of what the guns on one side reach:
    /// across the flight,
    /// and a little down.
    fn middle(nose: Vec3, side: f32) -> Vec3 {
        let (s, c) = (t::BROAD_DOWN.to_radians().sine(), t::BROAD_DOWN.to_radians().cosine());
        return nose.cross(Vec3::Z).normalize_or(Vec3::X) * side * c - Vec3::Z * s
    }
    /// Which side something is on:
    /// 1 is right.
    fn side_of(nose: Vec3, d: Vec3) -> f32 {
        if d.dot(nose.cross(Vec3::Z)) < 0.0 { return -1.0 } else { return 1.0 }
    }
}
/// The Broadside as one of the game's weapons.
/// What:
///     `impl Arm for SideGuns` is a trait implementation:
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
/// // SideGuns implements the Arm interface.
/// ```
impl Arm for SideGuns {
    /// What:
    ///     `fn name` returns the weapon's name as text fixed in the program,
    ///     which the shop shows beside the plane.
    /// Why:
    ///     The player reads the name in the shop and on the loading screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string { return 'Side guns'; }
    /// ```
    fn name(&self) -> &'static str {
        return "Side guns"
    }
    /// One line in the shop saying what the weapon does.
    fn note(&self) -> &'static str {
        return "Rows of guns on both sides, for what you fly along"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("More guns", "More of them in each row"), ("Bursting shells", "They burst, and hurt what is close by too"), ("Swivel mounts", "The guns turn farther")]
    }
    /// Fires once from the gun that is next along the row.
    /// What:
    ///     `fn fire` picks the side to shoot at,
    ///     the barrel that is next along that side's row,
    ///     and sends one shot that keeps the plane's movement.
    ///     `g` is the gunner's state for this trigger pull:
    ///     where the plane is,
    ///     where the pilot points,
    ///     the enemies in sight,
    ///     and the upgrade levels.
    /// Why:
    ///     The Broadside's guns point to the side of the plane,
    ///     so the player flies along a target instead of at it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [guns, burst] = g.level;
    ///   const side = SideGuns.sideOf(g.mid, g.aim ?? nearestEnemyDirection(g.list) ?? Vec3.X);
    ///   const mid = SideGuns.middle(g.mid, side);
    ///   const n = BROAD_GUNS[guns];
    ///   const port = g.barrel % n;
    ///   ...
    ///   return { cool: BROAD_GAP / n, shots: 1, kick: -way * BROAD_KICK / g.weight, bombs: 0, fuel: 0 };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [guns, burst, _] = g.level;
        // The side where the pilot points, or else where the nearest enemy is.
        // What: `iter()`, `map()` and `min_by()` walk the enemy list,
        //       and `total_cmp` compares two floating-point numbers as an order.
        // Why:  Without a mouse or a stick the guns pick the side where the nearest enemy stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const near = g.list.map(f => sub(f.at, g.at)).sort((a, b) => length2(a) - length2(b))[0];
        // ```
        let near = g.list.iter().map(|f| return f.at - g.at).min_by(|a, b| return a.length_squared().total_cmp(&b.length_squared()));
        let side = Self::side_of(g.mid, g.aim.or(near).unwrap_or(Vec3::X));
        let mid = Self::middle(g.mid, side);
        let n = t::BROAD_GUNS[guns];
        // One after the other along the row.
        let port = (g.barrel % n) as usize;
        let row = if n <= 4 { Self::PORTS[port] } else { 0.46 - 0.92 * port as f32 / (n - 1) as f32 };
        let from = g.at + g.turn * (Vec3::new(side * 0.42, row, -0.06) * t::PLANE_SIZE);
        let way = Gun { at: from, own: g.vel, speed: t::BROAD_SPEED, drop: 0.0, drag: 0.0, range: t::BROAD_RANGE, mid, half: g.cone }.point(g.aim, g.list);
        g.shoot(from, way * t::BROAD_SPEED, Sort::Ball { blast: t::BROAD_BLAST[burst], big: burst as u8 }, t::BROAD_DAMAGE, t::BROAD_RANGE / t::BROAD_SPEED, 0.0);
        g.fx.push(Fx::Muzzle { at: from, vel: g.vel, col: if g.foe { Vec3::new(1.2, 0.2, 0.3) } else { Vec3::new(1.1, 0.75, 0.30) } });
        // What: The `Spent` struct says what one shot took:
        //       the time until the next shot divided by the number of guns,
        //       one shot of the load,
        //       and a kick that pushes the plane sideways from the barrel.
        //       `..default()` keeps the rest of the fields at zero.
        // Why:  More guns fire faster,
        //       and every shot costs one of the plane's shots and a little of its speed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { cool: BROAD_GAP / n, shots: 1, bombs: 0, fuel: 0, kick: scale(way, -BROAD_KICK / g.weight) };
        // ```
        return Spent { cool: t::BROAD_GAP / n as f32, shots: 1, kick: -way * t::BROAD_KICK / g.weight, ..default() }
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32 {
        return t::BROAD_DAMAGE
    }
    /// The middle of what the guns can reach:
    /// to the side where the target is.
    fn mid(&self, s: &Stance) -> Vec3 {
        return Self::middle(s.nose, Self::side_of(s.nose, s.to.unwrap_or(Vec3::X)))
    }
    /// The guns have a middle on both sides.
    fn both(&self) -> bool {
        return true
    }
    /// How far from the middle of its cone the guns can turn,
    /// in degrees,
    /// after the "Swivel mounts" upgrade.
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::BROADSIDE.aim;
        return a + (b - a) * up.of(Kind::Broadside)[2] as f32 / 3.0
    }
    /// Speed,
    /// drop and range of its shots,
    /// to show where they arrive on the land.
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        return Some((t::BROAD_SPEED, 0.0, t::BROAD_RANGE))
    }
    /// Nearest and farthest that a target may be beside the plane,
    /// in units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (-16.0, 95.0)
    }
    /// How far in front of a still target it is best used,
    /// in units.
    fn stand(&self, _: f32) -> f32 {
        return 0.0
    }
    /// Harm in a second to something in its sights,
    /// for the computer to compare weapons.
    fn power(&self, up: &Upgrades) -> f32 {
        let [guns, burst, _] = up.of(Kind::Broadside);
        return t::BROAD_DAMAGE * t::BROAD_GUNS[guns] as f32 / t::BROAD_GAP * (1.0 + 0.12 * burst as f32)
    }
    /// Where to be to bring building `i` down.
    /// What:
    ///     `fn siege` returns the place beside a building from which its side guns reach it,
    ///     or `None` while the guns cannot reach it.
    /// Why:
    ///     The computer has to fly along the building at the height its guns point down at.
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
    /// How well a target is in the guns' sights from some place,
    /// from 0 to 1.
    /// What:
    ///     `fn bears` scores a place `q` for shooting the target `x`,
    ///     by how far beside it the plane is,
    ///     how far along it is,
    ///     and how far off the height is that suits guns pointing down.
    /// Why:
    ///     The computer's planner needs a quick score without checking what is in the way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bears(l: Look, q: Vec3, x: Target): number
    /// ```
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        // Beside it, not too far ahead or behind, and at the height that suits guns that point down.
        let d = x.at - q;
        let far = d.x.abs() - x.r * 0.6;
        if far > t::BROAD_RANGE * 0.9 {
            return 0.0;
        }
        let give = far.max(4.0) * (self.cone(l.up) * 0.75).to_radians().tangent();
        let along = (d.y.abs() - give - x.r * 0.5).max(0.0);
        let down = far.max(4.0) * t::BROAD_DOWN.to_radians().tangent();
        let up = (q.z - down - x.top - give).max(0.0) + (x.low - give - q.z + down).max(0.0);
        let near = (6.0 - far).max(0.0);
        return (1.0 - (along + up + near) / 9.0).max(0.0)
    }
    /// Where the plane should be to have the target in its guns' sights.
    /// What:
    ///     `fn post` returns the place beside the target,
    ///     on the side with room,
    ///     and high enough for guns that point down.
    /// Why:
    ///     The computer's planner asks this for every target it considers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(l: Look, x: Target): Vec2
    /// ```
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Beside it, on the side with room, and high enough for guns that point down.
        let away = x.r + t::BROAD_AWAY;
        let slope = t::BROAD_DOWN.to_radians().tangent();
        let s = l.side_of(x, away);
        let z = if x.building { (x.low + (x.top - x.low) * 0.7) + away * slope * 0.8 } else { x.at.z + away * slope };
        return Vec2::new((x.at.x + s * away).clamp(-t::EDGE + 2.0, t::EDGE - 2.0), z)
    }
    /// Where to point the guns now to hit something worth it,
    /// if there is anything.
    /// What:
    ///     `fn pick` asks the straight-shot search for the best shot from each side,
    ///     and returns the side whose shot is worth more,
    ///     or `None` when neither side has a shot.
    /// Why:
    ///     The computer fires only when the trigger is worth pulling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(l: Look): Vec3 | undefined
    /// ```
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let cone = self.cone(l.up);
        // The better of the two sides.
        let side = |s: f32| return best_shot(l, &Gun { mid: Self::middle(Vec3::Y, s), ..l.gun(t::BROAD_SPEED, 0.0, t::BROAD_RANGE, cone) }, self.power(l.up), None);
        // What: `match (side(1.0), side(-1.0))` switches on a pair of `Option<Vec3>` values,
        //       `Some(a)` being a present value and `None` an absent one.
        // Why:  When both sides have a shot,
        //       the one with more enemies close to its line wins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = side(1.0), b = side(-1.0);
        // if (a !== undefined && b !== undefined) {
        //   const near = (w: Vec3) => l.foes.filter(f => between(sub(f.at, l.at), w) < 12).reduce((sum, f) => sum + value(f), 0);
        //   return near(b) > near(a) ? b : a;
        // }
        // return a ?? b;
        // ```
        match (side(1.0), side(-1.0)) {
            (Some(a), Some(b)) => {
                let near = |w: Vec3| return l.foes.iter().filter(|f| return between(f.at - l.at, w) < 12.0).map(value).sum::<f32>();
                return Some(if near(b) > near(a) { b } else { a })
            }
            (a, b) => return a.or(b),
        }
    }
    /// How much a spot lies in the way of the side guns,
    /// from 0 to 1,
    /// for the enemy to keep away from it.
    /// What:
    ///     `fn covers` scores the spot `at` by the angle it makes with the middle of the guns' cone from `from`,
    ///     allowing for the target's `size` and the guns' `cone`.
    /// Why:
    ///     The enemy's planner uses this to judge where the plane's shots are dangerous.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// covers(from: Vec3, at: Vec3, size: number, cone: number): number
    /// ```
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        let d = at - from;
        let mid = Self::middle(Vec3::Y, d.x.signum());
        let far = d.length();
        if far > t::BROAD_RANGE || far < 2.0 { return 0.0 } else { return (1.0 - (between(d, mid) - cone - (size / far).arctan().to_degrees()) / 8.0).clamp(0.0, 1.0) }
    }
    /// Where an enemy armed with side guns wants to be:
    /// along your side while it is loaded,
    /// and out in front to load again.
    /// What:
    ///     `fn haunt` returns a spot relative to your plane,
    ///     where the first number is to the right,
    ///     the second ahead and the third above,
    ///     in units.
    /// Why:
    ///     The enemy's flyer keeps the side of a plane it cannot shoot at from the front.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// haunt(ready: boolean, stats: FoeStats): Vec3 | undefined {
    ///   return ready ? new Vec3(36, 7, 9) : new Vec3(30, 74, 4);
    /// }
    /// ```
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        // Along your side, then out in front to load.
        return Some(if ready { Vec3::new(36.0, 7.0, 9.0) } else { Vec3::new(30.0, 74.0, 4.0) })
    }
}

//! Kestrel:
//! guns in the wings,
//! whose bullets bounce.
//!
//! What:
//!     `bolts.rs` holds `Bolts`,
//!     the Kestrel's weapon:
//!     its three upgrades,
//!     what firing one volley does,
//!     and how far and how hard it shoots for the computer's planning.
//! Why:
//!     A Kestrel fights with its wing guns and nothing else,
//!     and the rules of that weapon stand in a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Bolts implements Arm {
//!   name() { return 'Twin guns'; }
//!   fire(g: Gunner): Spent { /* one shot per gun, left and right by turns */ }
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Gunner` and `Spent` for one volley,
///     `Look` and `Target` for the computer's planning,
///     and `Sort` for a bullet that can still bounce.
/// Why:
///     `Bolts::fire` fills a `Gunner` with shots and muzzle flashes,
///     and `Bolts::pick` weighs the reachable enemies for the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// Kestrel:
/// guns in the wings.
pub struct Bolts;
/// What:
///     `impl Arm for Bolts` writes the Kestrel's wing guns behind the shared `Arm` trait.
/// Why:
///     A Kestrel fires by its own rules,
///     but the game holds it beside every other weapon as one `Arm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bolts implements the Arm interface.
/// ```
impl Arm for Bolts {
    /// Called "Twin guns" on the screen and in the shop.
    fn name(&self) -> &'static str {
        return "Twin guns"
    }
    /// One line in the shop saying the twin guns' bullets bounce.
    fn note(&self) -> &'static str {
        return "Twin guns, and their bullets bounce"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("More guns", "One more on each wing"), ("More bounces", "Bullets glance off land, walls and armour once more"), ("Heavy bullets", "They hit harder and lose less in a bounce")]
    }
    /// What:
    ///     `fn fire` fires one gun from each wing in turn,
    ///     toed in towards where the plane points,
    ///     and answers with the gap until the next volley.
    /// Why:
    ///     The guns fire left and right by turns,
    ///     and each upgrade adds a gun to a side or hardens the bullets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [guns, more, heavy] = g.level;
    ///   const side = g.barrel % 2 === 0 ? 1 : -1;
    ///   const dir = g.line(t.BOLT_SPEED, 0, 0, t.BOLT_RANGE);
    ///   for (let i = 0; i < t.BOLT_GUNS[guns]; i++) {
    ///     /* one shot from each gun, toed in */
    ///   }
    ///   return { cool: t.BOLT_GAP, shots: 1, bombs: 0, fuel: 0, kick: Vec3.ZERO };
    /// }
    /// ```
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
        return Spent { cool: t::BOLT_GAP, shots: 1, ..default() }
    }
    /// Harm of one bullet of a new Kestrel.
    fn harm(&self) -> f32 {
        return t::BOLT_DAMAGE[0]
    }
    /// The Kestrel's aim cone,
    /// in degrees,
    /// which no upgrade widens.
    fn cone(&self, _: &Upgrades) -> f32 {
        return t::KESTREL.aim.0
    }
    /// Straight shots that drop not at all,
    /// reaching as far as the bolt range.
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        return Some((t::BOLT_SPEED, 0.0, t::BOLT_RANGE))
    }
    /// Nearest and farthest that a target may be in front:
    /// 14 and 160 units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (14.0, 160.0)
    }
    /// Harm in a second from the wing guns at the current upgrade levels.
    fn power(&self, up: &Upgrades) -> f32 {
        let [guns, _, heavy] = up.of(Kind::Kestrel);
        return t::BOLT_DAMAGE[guns] * t::BOLT_HEAVY[heavy] * t::BOLT_GUNS[guns] as f32 / t::BOLT_GAP
    }
    /// Where to stand for a target:
    /// the nearest place that has it well inside the cone.
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        return line_up(l.at, x, self.cone(l.up))
    }
    /// The best shot from the wing guns,
    /// counting the bounces the upgrades give.
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let [_, more, heavy] = l.up.of(Kind::Kestrel);
        return best_shot(l, &l.gun(t::BOLT_SPEED, 0.0, t::BOLT_RANGE, self.cone(l.up)), self.power(l.up), Some((t::BOLT_BOUNCES[more], t::BOLT_KEEP[heavy])))
    }
    /// How much of a spot the bullets' straight path covers.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        return cover(at - from, t::BOLT_RANGE, size, cone)
    }
}

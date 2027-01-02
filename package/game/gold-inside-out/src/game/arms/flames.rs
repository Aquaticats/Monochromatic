//! Cinder:
//! a flamethrower that burns the fuel of its own engine.
//!
//! What:
//!     `flames.rs` holds `Flames`,
//!     the Cinder's weapon:
//!     where its two nozzles sit,
//!     its three upgrades,
//!     what one puff does,
//!     and what the computer knows of its short reach.
//! Why:
//!     A Cinder fights out of its own tank with puffs that burn on after they land,
//!     and the rules of that weapon stand in a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Flames implements Arm {
//!   name() { return 'Flamethrower'; }
//!   fire(g: Gunner): Spent { /* one puff out of one of the two nozzles */ }
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Gunner` and `Spent` for one puff,
///     `Feed` and `Look` for what it burns and where the computer aims it,
///     and `Sort` for the puff that grows as it flies.
/// Why:
///     `Flames::fire` burns the plane's own fuel through `Feed::Fuel`,
///     and `Flames::pick` shoots only while the tank can spare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// Cinder:
/// a flamethrower that burns the fuel of its own engine.
pub struct Flames;
/// What:
///     `impl Flames` holds the one constant of the Cinder's flamethrower:
///     where its two nozzles sit on the plane.
/// Why:
///     Firing works out the nozzle point for every puff it puts out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Flames {
///   const NOZZLE = { x: 0.34, y: 0.50, z: -0.02 };
/// }
/// ```
impl Flames {
    /// The two nozzles,
    /// as shares of the plane's size.
    const NOZZLE: Vec3 = Vec3::new(0.34, 0.50, -0.02);
}
/// What:
///     `impl Arm for Flames` writes the Cinder's flamethrower behind the shared `Arm` trait.
/// Why:
///     The game holds every weapon beside each other as one `Arm`,
///     and a Cinder feeds on the plane's own fuel and leaves burning puffs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Flames implements the Arm interface.
/// ```
impl Arm for Flames {
    /// Called "Flamethrower" on the screen and in the shop.
    fn name(&self) -> &'static str {
        return "Flamethrower"
    }
    /// One line in the shop saying the short flames keep burning out of the plane's own fuel.
    fn note(&self) -> &'static str {
        return "Short flames that keep burning, out of the plane's own fuel"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("Longer flame", "It leaves faster and reaches farther"), ("Hotter flame", "More harm, at once and afterwards"), ("Sticky fire", "What it lights burns longer, and fire on the ground spreads farther")]
    }
    /// A flamethrower burns the plane's own fuel,
    /// not the shots bought at the pads.
    fn feed(&self) -> Feed {
        return Feed::Fuel
    }
    /// Its puffs lose `t::FLAME_DRAG` of their speed to the air every second.
    fn drag(&self) -> f32 {
        return t::FLAME_DRAG
    }
    /// What:
    ///     `fn fire` takes the nozzle of this barrel's parity,
    ///     points the shot inside the aim cone with a small wobble,
    ///     and burns the fuel the shot costs.
    /// Why:
    ///     The two jets meet and burning fuel never flies in one straight line,
    ///     and the whole weapon lives on the plane's own tank.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [long, hot, sticky] = g.level;
    ///   /* one shot out of the left or the right nozzle */
    ///   return { cool: t.FLAME_GAP, shots: 0, bombs: 0, fuel: t.FLAME_FUEL * t.FLAME_GAP, kick: Vec3.ZERO };
    /// }
    /// ```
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
        let aimed = limit((way + right * (a.sine() * 0.035 - side * 0.05) + Vec3::Z * a.cosine() * 0.03).normalize(), g.mid, g.cone);
        g.shoot(from, aimed * speed, Sort::Flame { age: 0.0, burn: t::FLAME_BURN[hot] * g.force, stay: t::FLAME_STAY[sticky], hot: hot as u8, jet }, t::FLAME_DAMAGE[hot], t::FLAME_LIFE, 0.0);
        return Spent { cool: t::FLAME_GAP, fuel: t::FLAME_FUEL * t::FLAME_GAP, ..default() }
    }
    /// Harm of one puff of a new Cinder.
    fn harm(&self) -> f32 {
        return t::FLAME_DAMAGE[0]
    }
    /// The Cinder's aim cone,
    /// in degrees,
    /// which no upgrade widens.
    fn cone(&self, _: &Upgrades) -> f32 {
        return t::CINDER.aim.0
    }
    /// The flame's speed and reach at the current first upgrade,
    /// with no drop.
    fn sight(&self, up: &Upgrades) -> Option<(f32, f32, f32)> {
        let speed = t::FLAME_SPEED[up.of(Kind::Cinder)[0]];
        return Some((speed, 0.0, speed * t::FLAME_LIFE))
    }
    /// How far ahead of a plane at an easy speed a puff still gets,
    /// from the current first upgrade.
    fn reach(&self, up: &Upgrades) -> (f32, f32) {
        // How far ahead of a plane at an easy speed a puff still gets.
        let speed = t::FLAME_SPEED[up.of(Kind::Cinder)[0]];
        let glide = (1.0 - (-t::FLAME_DRAG * t::FLAME_LIFE).expo()) / t::FLAME_DRAG;
        return (8.0, speed * glide - 25.0 * (t::FLAME_LIFE - glide) + t::PLANE_SIZE * 0.5)
    }
    /// Harm in a second:
    /// the puff's harm as it flies plus what it keeps burning for.
    fn power(&self, up: &Upgrades) -> f32 {
        let hot = up.of(Kind::Cinder)[1];
        return t::FLAME_DAMAGE[hot] * 0.7 * 30.0 + t::FLAME_BURN[hot]
    }
    /// Where to stand:
    /// low,
    /// where the land hides the plane,
    /// with the target well inside the short cone.
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Low, where the land hides it, and with the target well inside the short cone.
        let p = line_up(l.at, x, self.cone(l.up));
        return Vec2::new(p.x, p.y.min(x.low + (x.top - x.low) * 0.6))
    }
    /// The best shot from the flame's short cone,
    /// and none when the fuel is only what a pad costs.
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.spare {
            return None;
        }
        let speed = t::FLAME_SPEED[l.up.of(Kind::Cinder)[0]];
        let gun = Gun { drag: t::FLAME_DRAG, ..l.gun(speed, 0.0, speed * t::FLAME_LIFE / 0.9, self.cone(l.up)) };
        return best_shot(l, &gun, self.power(l.up), None)
    }
    /// How much of a spot the flame's short reach covers,
    /// sized by the first upgrade.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32 {
        return cover(at - from, t::FLAME_SPEED[level[0]] * 0.33 + t::PLANE_SIZE, size + 2.0, cone)
    }
}

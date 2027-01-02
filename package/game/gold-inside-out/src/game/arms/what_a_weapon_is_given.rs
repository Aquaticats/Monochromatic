//! What a weapon is given when it fires,
//! and what it hands back.
//!
//! What:
//!     `what_a_weapon_is_given.rs` holds the record `Aimed` of one thing a shot may be aimed at,
//!     the `Gunner` that carries everything a weapon needs for one shot,
//!     the `Spent` a weapon answers one shot with,
//!     and the three steps each weapon takes through a `Gunner`:
//!     aim a straight shot,
//!     make a shot,
//!     and strike at once.
//! Why:
//!     Every kind of weapon fills in the same `Arm` methods from the same `Gunner`,
//!     and answers with what its shot cost,
//!     so these types must be known before any weapon can be written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Aimed = { who: number; at: Vec3; vel: Vec3; size: number; id: number; hull: number };
//! type Gunner = { /* everything one shot reads and writes */ };
//! type Spent = { cool: number; shots: number; bombs: number; fuel: number; kick: Vec3 };
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Shot` and `Sort` for the shot a weapon makes,
///     `Hit` and `Fx` for what a shot does to what it meets,
///     `Swing` for a blade that starts a swing,
///     and the numbers of `crate::tuning` under `t`.
/// Why:
///     `Gunner::shoot` builds a `Shot`,
///     `Gunner::strike` writes a `Hit`,
///     and `Gunner::line` asks the sight rules where to point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// Something a weapon may be aimed at.
#[derive(Clone, Copy, Debug)]
pub struct Aimed {
    /// Which machine it is:
    /// the entity number a hit names.
    pub who: Entity,
    /// Where it was when the weapon last saw it.
    pub at: Vec3,
    /// How fast it moves and which way.
    pub vel: Vec3,
    /// How wide it is,
    /// so a shot can miss it.
    pub size: f32,
    /// Its number and what is left of its hull.
    pub id: u32,
    /// What is left of its hull.
    pub hull: f32,
}
/// What:
///     `impl From<&Seen> for Aimed` builds the short record a weapon aims with
///     out of the `Seen` record of an enemy machine in sight.
/// Why:
///     `fire` turns every enemy in sight into an `Aimed` once per step,
///     so a weapon can copy it cheaply and never reads the whole `Seen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aimedFrom(f: Seen): Aimed {
///   return { who: f.who, at: f.at, vel: f.vel, size: f.size, id: f.id, hull: f.hull };
/// }
/// ```
impl From<&Seen> for Aimed {
    /// Copies the six fields of the seen enemy into a new `Aimed`.
    fn from(f: &Seen) -> Self {
        return Aimed { who: f.who, at: f.at, vel: f.vel, size: f.size, id: f.id, hull: f.hull }
    }
}

/// What a weapon works with when the trigger is pulled,
/// in a plane of yours or in the enemy's copy of it.
pub struct Gunner<'a> {
    /// The ground,
    /// for telling what a shot hits and what hides it.
    pub terrain: &'a Terrain,
    /// The live state of every building site.
    pub sites: &'a Sites,
    /// Everything a shot of this weapon may be aimed at.
    pub list: &'a [Aimed],
    /// Where the plane is right now.
    pub at: Vec3,
    /// How the plane moves and lies in the air,
    /// and which way is straight ahead.
    pub vel: Vec3,
    /// How the plane is turned in the air.
    pub turn: Quat,
    /// Which way is straight ahead:
    /// up,
    /// `Vec3::Y`,
    /// for a plane.
    pub mid: Vec3,
    /// Shots fired before this one.
    pub barrel: u32,
    /// The plane's number,
    /// and its shots left before this one.
    pub id: u32,
    /// Its shots left before this one.
    pub left: u32,
    /// How far "Bombs" is,
    /// which every plane has.
    pub racks: usize,
    /// The plane you fly fires it.
    pub lead: bool,
    /// An enemy fires it,
    /// and it does this share of the harm that yours does.
    pub foe: bool,
    /// How hard its shots hit,
    /// where 1 is the harm your own plane does.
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
    /// Seconds this game step lasts.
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
    /// Harm done at once,
    /// such as a strike of lightning or a cut of a blade.
    pub hits: Vec<Hit>,
    /// Things to show:
    /// muzzle flashes,
    /// arcs,
    /// sparks and bursts.
    pub fx: Vec<Fx>,
    /// Marks to leave on the ground.
    pub scars: Vec<Scar>,
    /// Something was hit at once,
    /// so the computer counts a hit.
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
    /// Seconds until the weapon is ready again.
    pub cool: f32,
    /// Shots taken from the plane's load.
    pub shots: u32,
    /// Bombs taken from the rack.
    pub bombs: u32,
    /// Fuel burnt by this shot.
    pub fuel: f32,
    /// Change to the plane's movement that firing gives it.
    pub kick: Vec3,
}
/// What:
///     `impl Gunner<'_>` holds the three steps every weapon takes with a `Gunner`:
///     `line` finds the way to point a straight shot,
///     `shoot` puts one shot on its way,
///     and `strike` hits something at once.
/// Why:
///     Every weapon aims,
///     makes shots and strikes the same way,
///     so those steps sit on `Gunner` and not in each weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Gunner {
///   line(speed: number, drop: number, drag: number, range: number): Vec3;
///   shoot(from: Vec3, way: Vec3, sort: Sort, damage: number, life: number, drop: number): void;
///   strike(who: number, amount: number, at: Vec3): void;
/// }
/// ```
impl Gunner<'_> {
    /// The way for a shot that flies straight on.
    pub(super) fn line(&self, speed: f32, drop: f32, drag: f32, range: f32) -> Vec3 {
        return Gun { at: self.at, own: self.vel, speed, drop, drag, range, mid: self.mid, half: self.cone }.point(self.aim, self.list)
    }
    /// A shot that leaves the plane at `way` and keeps the plane's own movement.
    pub(super) fn shoot(&mut self, from: Vec3, way: Vec3, sort: Sort, damage: f32, life: f32, drop: f32) {
        self.shots.push((Shot { sort, vel: way + self.vel, damage: damage * self.force, life, drop, lead: self.lead, foe: self.foe }, from));
    }
    /// Harm something in the air at once.
    pub(super) fn strike(&mut self, who: Entity, amount: f32, at: Vec3) {
        let scaled = amount * self.force;
        self.hits.push(if self.foe { Hit::Plane { who, amount: scaled, cause: Cause::Shots } } else { Hit::Foe { who, amount: scaled, at, lead: self.lead } });
    }
}

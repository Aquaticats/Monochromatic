//! What a shot in the air is,
//! and what sort it is.
//!
//! What:
//!     `what_a_shot_carries.rs` holds the enum `Sort` of every kind of shot the game has,
//!     the component `Shot` that carries one shot's movement and harm,
//!     and the enum `Gun` of which of five enemy guns a straight shot came from.
//! Why:
//!     Every projectile on both sides is one `Shot`,
//!     so the sort and the record stand where every other part of the module reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Gun = 'Crystal' | 'Tank' | 'Boat' | 'Wraith' | 'Scarab';
//! type Sort = { kind: 'Bolt' | 'Flame' | 'Bomb' | 'Ball' | 'Missile' | 'Slug' | 'Foe' | 'Shell' };
//! type Shot = { sort: Sort; vel: Vec3; damage: number; life: number; drop: number; lead: boolean; foe: boolean };
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/weapons.rs` holds:
///     the Bevy names imported there (`Component` marks `Shot`),
///     `Vec2` and `Vec3` for movement,
///     and `Gun` of the part beside this file.
/// Why:
///     `Shot` is a Bevy component with a place and a movement of `Vec3`,
///     and the bomb and shell sorts carry a `Vec2` of fin pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './index';
/// ```
use super::*;

/// Whose gun a straight enemy shot came from.
/// Only the picture depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gun {
    /// The shot of a crystal.
    Crystal,
    /// The shot of a tank.
    Tank,
    /// The shot of a boat.
    Boat,
    /// The shot of a wraith.
    Wraith,
    /// The shot of a scarab.
    Scarab,
}
/// What:
///     `enum Sort` says what kind of shot this is,
///     and so how it moves,
///     bounces and bursts:
///     a bouncing bullet,
///     a flame that grows and burns on,
///     a bomb,
///     a shell that bursts,
///     a missile that follows a target,
///     a shell that goes through,
///     an enemy's straight shot,
///     or a golem's thrown shell.
/// Why:
///     One component `Shot` holds every projectile in the game,
///     so the sort is what tells `move_shots` how to move it
///     and what it does when it arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sort =
///   | { kind: 'Bolt'; left: number; done: number; keep: number; last: number }
///   | { kind: 'Flame'; age: number; burn: number; stay: number; hot: number; jet: number }
///   | { kind: 'Bomb'; blast: number; pull: Vec2; big: number }
///   | { kind: 'Ball'; blast: number; big: number }
///   | { kind: 'Missile'; mark: number; by: number; cone: number; fins: number; top: number; blast: number; big: number }
///   | { kind: 'Slug'; keep: number; big: number; met: [number, number] }
///   | { kind: 'Foe'; by: Gun }
///   | { kind: 'Shell'; fuse: number; blast: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// A bullet of a Kestrel:
    /// how often it can still bounce and did already,
    /// the share of its force
    /// it keeps then,
    /// and the number of what it hit last.
    Bolt { /** Bounces it can still make. */ left: u8, /** Bounces it made already. */ done: u8, /** Share of its force it keeps after a bounce. */ keep: f32, /** Number of what it hit last. */ last: u32 },
    /// A puff of burning fuel out of a flamethrower.
    /// Air slows it,
    /// and it grows as it goes.
    /// What it
    /// touches burns on:
    /// `burn` is the harm in a second and `stay` the most seconds.
    /// `hot` is how far
    /// "Hotter flame" is,
    /// and `jet` which of the two nozzles it left.
    Flame { /** Seconds since it left the nozzle. */ age: f32, /** Harm in a second to what it touches. */ burn: f32, /** Most seconds what it lights burns on. */ stay: f32, /** How far "Hotter flame" is. */ hot: u8, /** Which of the two nozzles it left. */ jet: u8 },
    /// `pull` is what its fins do to its movement in a second.
    /// `big` is 0 for the bombs that every
    /// plane has,
    /// and more for those of an Anvil.
    Bomb { /** Radius of the burst when it lands. */ blast: f32, /** What its fins do to its movement in a second. */ pull: Vec2, /** 0 for the bombs every plane has and more for those of an Anvil. */ big: u8 },
    /// A shell of a Broadside:
    /// bursts with this radius,
    /// or not at all.
    Ball { /** Radius of the burst or 0 for a shot that does not burst. */ blast: f32, /** How far the upgrade that makes it bigger is. */ big: u8 },
    /// A missile that follows the thing with this number,
    /// for as long as the plane with the number
    /// `by` keeps it inside its cone.
    /// It turns by `fins` degrees in a second and gets as fast as `top`.
    Missile { /** Number of the thing it follows or 0 for none. */ mark: u32, /** Number of the machine that fired it. */ by: u32, /** Degrees off the nose that plane may still hold the target. */ cone: f32, /** Degrees it turns in a second. */ fins: f32, /** The fastest it gets. */ top: f32, /** Radius of the burst when it arrives. */ blast: f32, /** How far the upgrade that makes it bigger is. */ big: u8 },
    /// A shell out of a Longbow's cannon.
    /// It goes through what it hits,
    /// keeps this share of its force
    /// each time,
    /// and remembers the last two things.
    /// `big` is how far "Bigger shell" is.
    Slug { /** Share of its force it keeps through what it hits. */ keep: f32, /** How far "Bigger shell" is. */ big: u8, /** Numbers of the last two things it met. */ met: [u32; 2] },
    /// An enemy's,
    /// flying straight.
    Foe { /** Whose gun fired it for the picture. */ by: Gun },
    /// Thrown by a golem:
    /// bursts after `fuse` seconds,
    /// or near a plane.
    Shell { /** Seconds until it bursts by itself. */ fuse: f32, /** Radius of the burst. */ blast: f32 },
}
/// What:
///     `struct Shot` is the Bevy component of one projectile in the air:
///     its sort,
///     movement,
///     harm,
///     life left,
///     how fast it falls,
///     and whether your plane or the enemy fired it.
/// Why:
///     Every shot of both sides is one of these,
///     so one system moves them all and one message names them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shot = { sort: Sort; vel: Vec3; damage: number; life: number; drop: number; lead: boolean; foe: boolean };
/// ```
#[derive(Component, Clone, Copy, Debug)]
pub struct Shot {
    /// What sort of shot it is,
    /// and so how it moves.
    pub sort: Sort,
    /// How fast it moves and which way.
    pub vel: Vec3,
    /// Harm it does to what it hits.
    pub damage: f32,
    /// Seconds until it is gone.
    pub life: f32,
    /// How much faster it falls every second.
    pub drop: f32,
    /// Fired by the plane you fly,
    /// not by the other one.
    pub lead: bool,
    /// Fired by the enemy.
    pub foe: bool,
}

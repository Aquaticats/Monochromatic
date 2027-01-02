//! What the rules send out:
//! what to show and where harm lands.
//!
//! What:
//!     `what_the_rules_send.rs` holds `Fx`,
//!     the message that asks the effects to show something,
//!     `Hit`,
//!     the message that carries damage on its way to something,
//!     and `Short`,
//!     the short line the rules name for the player.
//! Why:
//!     The rules never draw:
//!     they write these messages and leave the drawing and the harm to the systems that read them,
//!     so the same rules run with or without a window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whatTheRulesSend.ts: the messages the rules write for everything outside the rules.
//! // type Fx = { kind: 'Boom'; at: Vec3; size: number; vel: Vec3 } | ...;
//! // type Hit = { kind: 'Foe'; who: Entity; amount: number; at: Vec3; lead: boolean } | ...;
//! // type Short = 'Fuel' | 'FuelNow' | 'NoFuel' | 'Shots' | 'NoShots' | 'Leak';
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the `Message` derive that marks a type as a Bevy message,
///     the `Entity` handle that names one thing in the world,
///     and the `Vec3` type of three numbers.
/// Why:
///     `Fx` and `Hit` are messages,
///     so the derive is needed above both,
///     and their variants talk about entities and places in the world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Entity, Vec3, Message } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `Cause` is the enum of why a plane fell,
///     from `Shots` to `NoPad`,
///     declared in the parent `src/game/mod.rs`.
/// Why:
///     `Hit::Plane` carries the cause of the harm with it,
///     so the loss count can say what brought the plane down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cause } from './index';
/// ```
use super::Cause;
/// What:
///     `blaze` is the sibling module `src/game/blaze.rs` of the fires in the valley,
///     and `blaze::Lit` is the thing that burns.
/// Why:
///     `Hit::Scorch` names what burns with `blaze::Lit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as blaze from '../game/blaze';
/// ```
use super::blaze;
/// What:
///     `planes` is the sibling module `src/game/planes.rs` of your planes,
///     and `planes::Kind` is the kind of one plane.
/// Why:
///     `Fx::Low` says which kind of plane is running out of fuel or shots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from '../game/planes';
/// ```
use super::planes;

/// Things worth showing.
/// The rules send them;
/// the effects draw them.
#[derive(Message, Clone, Debug)]
pub enum Fx {
    /// A fireball of a given size.
    /// What flies out of it goes on with the movement `vel`.
    Boom { /** Where the fireball starts. */ at: Vec3, /** How big the fireball is in world units. */ size: f32, /** Movement of what flies out of it in units a second. */ vel: Vec3 },
    /// A plane is gone.
    Crash { /** Where the plane came down. */ at: Vec3, /** How the plane was moving when it hit in units a second. */ vel: Vec3 },
    /// A short spark,
    /// such as a shot hitting armour.
    Spark { /** Where the spark shows. */ at: Vec3, /** Colour of the spark as red green and blue from 0 to 1. */ col: Vec3 },
    /// A puff of dust rising from the ground.
    Dust { /** Where the dust rises. */ at: Vec3 },
    /// Water thrown up where something fell in.
    Splash { /** Where the splash meets the water. */ at: Vec3, /** How wide the splash is in world units. */ size: f32 },
    /// The flash at the muzzle of a gun.
    Muzzle { /** Where the shot leaves the plane. */ at: Vec3, /** Movement of the plane when it fired in units a second. */ vel: Vec3, /** Colour of the flash as red green and blue from 0 to 1. */ col: Vec3 },
    /// A lightning strike,
    /// as the points it jumps through from start to end.
    Arc { /** The points of the strike in order from where it starts to where it ends. */ points: Vec<Vec3>, /** How far each of the weapon's three upgrades is from 0. */ level: [usize; 3], /** An enemy fired it. */ foe: bool },
    /// A prism's beam,
    /// from its eye to where it ends.
    Beam { /** Where the beam starts at the prism's eye. */ from: Vec3, /** Where the beam ends. */ to: Vec3 },
    /// A Longbow's cannon goes off.
    /// `big` is the size of its shell.
    Cannon { /** Where the shell leaves the cannon. */ at: Vec3, /** The way the shell flies. */ way: Vec3, /** Movement of the plane when it fired in units a second. */ vel: Vec3, /** Size of the shell in world units. */ big: f32, /** An enemy fired it. */ foe: bool },
    /// Its shell goes through something,
    /// on this way.
    Pierce { /** Where the shell goes through something. */ at: Vec3, /** The way the shell flies on. */ way: Vec3, /** An enemy fired it. */ foe: bool },
    /// A missile leaves its rail.
    Launch { /** Where the missile leaves its rail. */ at: Vec3, /** The way the missile flies. */ way: Vec3, /** Movement of the plane when it fired in units a second. */ vel: Vec3, /** An enemy fired it. */ foe: bool },
    /// A blade cuts something,
    /// on this way.
    Cut { /** Where the blade cuts. */ at: Vec3, /** The way the blade swings. */ way: Vec3, /** An enemy swung it. */ foe: bool },
    /// A small shell bursts.
    Pop { /** Where the shell bursts. */ at: Vec3, /** How big the burst is in world units. */ size: f32 },
    /// A golem's shell bursts in the air.
    Burst { /** Where the shell bursts in the air. */ at: Vec3, /** How big the burst is in world units. */ size: f32 },
    /// A building comes down,
    /// and its stones fly on the way it was hit.
    Collapse { /** Number of the building in the level's list of sites. */ site: usize, /** The way the building was hit and the way its stones fly. */ way: Vec3 },
    /// A bullet bounced,
    /// and flies on like this.
    Glance { /** Where the bullet bounced. */ at: Vec3, /** The way the bullet flies on. */ way: Vec3 },
    /// Something broke,
    /// or a pad was taken,
    /// and paid this much.
    Coins { /** Where the coins rise. */ at: Vec3, /** Gold paid in coins. */ gold: u32 },
    /// A pad was taken by landing on it.
    Capture { /** Number of the pad in the level's list of sites. */ site: usize },
    /// The plane has left its pad,
    /// and the pad shuts for good.
    Shut { /** Number of the pad in the level's list of sites. */ site: usize, /** How many pads are still open. */ left: usize },
    /// A factory has finished something.
    Built { /** Number of the factory in the level's list of sites. */ site: usize },
    /// Wheels touch the ground and leave a mark.
    Skid { /** Where the wheels touch the ground. */ at: Vec3 },
    /// The plane you fly lost hull.
    Hurt { /** Hull the plane lost in world units of hull. */ amount: f32 },
    /// A plane leaves its pad.
    TakeOff { /** Where the plane left its pad. */ at: Vec3 },
    /// A puff of flame meets something and washes along it.
    Lick { /** Where the flame meets something. */ at: Vec3, /** Movement of the flame in units a second. */ vel: Vec3, /** How big the puff is in world units. */ size: f32, /** How hot the flame burns from 0 upwards. */ hot: u8 },
    /// A tree catches fire.
    Burn { /** Where the tree stands. */ at: Vec3, /** How tall the tree is in world units. */ tall: f32 },
    /// Fuel or shots are running out on one of your planes.
    Low { /** Kind of the plane that is running out. */ kind: planes::Kind, /** It is the plane you fly. */ lead: bool, /** What is running out. */ what: Short },
    /// A short line for the player.
    Say(/** The line of text to show the player. */ String),
}

/// What is running out on one of your planes.
/// `Fx::Low` names it and the news line has a sentence for each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Short {
    /// Fuel is low,
    /// with enough left to reach a pad.
    Fuel,
    /// Just enough fuel is left for the nearest pad.
    FuelNow,
    /// The tank is empty.
    NoFuel,
    /// Shots are running low.
    Shots,
    /// No shots are left.
    NoShots,
    /// The tank is leaking fuel.
    Leak,
}

/// Damage on its way to something.
#[derive(Message, Clone, Copy, Debug)]
pub enum Hit {
    /// `lead` says which of your planes did it.
    Foe { /** The enemy that is hit. */ who: Entity, /** Harm it takes in hull. */ amount: f32, /** Where it is hit. */ at: Vec3, /** The plane you fly did it. */ lead: bool },
    /// `way` is where the shot was going.
    Site { /** Number of the building in the level's list of sites. */ site: usize, /** Harm it takes in hull. */ amount: f32, /** Where it is hit. */ at: Vec3, /** The way the shot was going. */ way: Vec3, /** The plane you fly did it. */ lead: bool },
    /// Everything of the enemy's inside the radius.
    Blast { /** Middle of the burst. */ at: Vec3, /** How far from the middle the burst reaches in world units. */ radius: f32, /** Harm each enemy inside the radius takes in hull. */ amount: f32, /** The plane you fly did it. */ lead: bool },
    /// A plane loses hull,
    /// from a shot,
    /// a crash or running out of fuel.
    Plane { /** The plane that is hit. */ who: Entity, /** Hull it loses. */ amount: f32, /** What did it for the loss count. */ cause: Cause },
    /// Flames:
    /// many small harms,
    /// which do not make anything flash.
    Scorch { /** The flame that burns. */ what: blaze::Lit, /** Harm this step in hull. */ amount: f32, /** The plane you fly lit it. */ lead: bool },
}

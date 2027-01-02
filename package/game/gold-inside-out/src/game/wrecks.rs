//! What is shot down keeps going:
//! it falls with the movement it had,
//! turning over,
//! until it meets the land or the water.
/// Import the kind of enemy a wreck can be.
/// What:
///     `FoeKind` lists the enemy's machines and flyers,
///     such as a tank,
///     a gunboat or a rival plane.
/// Why:
///     A wreck remembers what it was,
///     so a fallen machine and a fallen plane can be told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FoeKind } from './foes';
/// ```
use super::foes::FoeKind;
/// Import the kind of your own plane a wreck can be.
/// What:
///     `Kind` names the eight kinds of plane,
///     such as the Kestrel or the Scythe.
/// Why:
///     A wreck of one of your planes is drawn and sized like the kind it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind } from './planes';
/// ```
use super::planes::Kind;
/// Import the mark a wreck leaves on the land.
/// What:
///     `Scar` is one mark of the fight,
///     a burn,
///     a crater or the dead ground of a fallen building.
/// Why:
///     A wreck that meets the ground asks for a crater there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scar } from './scars';
/// ```
use super::scars::Scar;
/// Import everything the game's rules share.
/// What:
///     This brings the shared types of the game module into scope,
///     such as `Vec3`,
///     `Quat`,
///     `Commands`,
///     `Query`,
///     `Terrain`,
///     `Fx` and `Step`.
/// Why:
///     A wreck falls in the last `Step` of play and ends in an `Fx`:
/// a splash in water or a blast on land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './mod';
/// ```
use super::*;
/// Import the angle and curve functions that come out the same on every computer.
/// What:
///     `Same` is a trait that adds `.sine()`,
///     `.cosine()` and the other curves to `f32`,
///     built into the program so two computers agree on the last digit.
/// Why:
///     The falling wreck turns by a curve of time,
///     and the rules must come out the same on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { same } from '../maths';
/// ```
use crate::maths::Same;
/// Import every number of the game under its short name.
/// What:
///     `t` is the tuning module,
///     which holds the gravity and the other numbers worth changing in one place.
/// Why:
///     The fall uses the same gravity as the rest of the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// Import the water level of the valley.
/// What:
///     `WATER` is the height under which the ground is a river or a lake.
/// Why:
///     A wreck that reaches water splashes instead of digging a crater.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// ```
use crate::world::terrain::WATER;

/// What a wreck was before it was shot down.
/// What:
///     `enum What` is a closed list of two choices,
///     a plane of yours or an enemy's machine.
/// Why:
///     The fall and the picture need to know which of the two fell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type What = { kind: 'Plane'; plane: Kind } | { kind: 'Foe'; foe: FoeKind };
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// One of your own planes went down.
    Plane(/** Which kind of your plane it was. */ Kind),
    /// One of the enemy's machines or flyers went down.
    Foe(/** Which kind of enemy it was. */ FoeKind),
}
/// A thing that has been shot down and is still falling.
/// What:
///     `Wreck` is a Bevy component,
///     so it sits on the same entity as the body that moves.
///     It keeps the movement the thing had,
///     and the turn that makes it tumble.
/// Why:
///     What is shot down does not vanish at once:
///     it flies on,
///     turns over and comes down where its momentum carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wreck = {
///   what: What;
///   vel: Vec3;      // units per second
///   turn: Quat;     // rotation in 3D
///   spin: Vec3;     // radians per second around each axis
///   size: f32;      // in units
///   number: u32;    // the number painted on it, or 0
/// };
/// ```
#[derive(Component, Clone, Copy, Debug)]
pub struct Wreck {
    /// What fell here.
    pub what: What,
    /// The movement of the thing when it was hit,
    /// in units per second.
    pub vel: Vec3,
    /// How the thing lies in the air when it starts to fall.
    pub turn: Quat,
    /// Turning,
    /// in radians per second around each axis.
    pub spin: Vec3,
    /// How big the thing is,
    /// in units.
    pub size: f32,
    /// The number stamped on it,
    /// if a factory built it.
    pub number: u32,
}
/// Starting a fall.
/// What:
///     The `impl Wreck` block holds the functions that build and handle a `Wreck`.
/// Why:
///     A wreck is made where something dies,
///     and the spin it starts with belongs with the wreck itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Wreck { export function create(what: What, vel: Vec3, turn: Quat, size: f32): Wreck }
/// ```
impl Wreck {
    /// A new wreck,
    /// given what it was,
    /// its movement,
    /// how it lies and how big it is.
    /// What:
    ///     `Wreck::new` builds the value and works out the spin it starts to turn with.
    /// Why:
    ///     Every caller that kills something gets the same tumble for the same fall.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newWreck(what: What, vel: Vec3, turn: Quat, size: f32): Wreck
    /// ```
    pub fn new(what: What, vel: Vec3, turn: Quat, size: f32) -> Self {
        // It rolls over the way it was going.
        let spin = Vec3::new(-1.1, (vel.x * 0.07).clamp(-3.0, 3.0) + if vel.x < 0.0 { -1.2 } else { 1.2 }, vel.x * -0.012);
        // What: The struct literal fills every field of `Wreck` by name,
        //       with `number: 0` because nothing built by a factory is a wreck yet.
        // Why:  A plane or a creature has no stamped number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { what, vel, turn, spin, size, number: 0 };
        // ```
        return Wreck { what, vel, turn, spin, size, number: 0 }
    }
}

/// Adds the falling of wrecks to the game.
/// What:
///     `fn plug` registers the `fall` system with the Bevy app.
/// Why:
///     The game's plugin calls every module's `plug` once,
///     so each module wires itself in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void { app.addSystems(Step.Last, fall); }
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, fall.in_set(Step::Last).after(super::planes::warn).before(super::scars::mark));
}

/// Moves every wreck one step of the game,
/// and ends the fall when it reaches the ground or the water.
/// What:
///     `fn fall` is a Bevy system that runs 60 times a second.
///     `Query<(Entity, &mut Wreck, &mut Body)>` lends out every entity that has a wreck and a body,
///     `MessageWriter<Fx>` sends effects to be drawn,
///     and `MessageWriter<Scar>` asks for marks on the land.
/// Why:
///     A wreck keeps its own movement and turn until it meets the land,
///     which makes a kill fall where it was going.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fall(commands: Commands, time: Time, terrain: Terrain, wrecks: Query<[Entity, Wreck, Body]>, fx: FxWriter, scars: ScarWriter): void
/// ```
fn fall(mut commands: Commands, time: Res<Time>, terrain: Res<Terrain>, mut wrecks: Query<(Entity, &mut Wreck, &mut Body)>, mut fx: MessageWriter<Fx>, mut scars: MessageWriter<Scar>) {
    let dt = time.delta_secs();
    for e in in_order(wrecks.iter().map(|(e, _, b)| return (e, b))) {
        // What: `get_mut` looks the entity up again,
        //       and `let ... else` unwraps the result,
        //       leaving the loop when the entity is not there any more.
        // Why:  An entity that has just been despawned by another system is skipped instead of crashing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [_, w, b] = wrecks.getMut(e);
        // if (!w || !b) continue;
        // ```
        let Ok((_, mut w, mut b)) = wrecks.get_mut(e) else { continue };
        b.prev = b.pos;
        // Gravity pulls it down,
        // a little weaker than the plane's own gravity.
        w.vel.z -= t::GRAVITY * 0.8 * dt;
        // Broken wings are a brake.
        let slow = (-0.35 * dt).expo();
        w.vel = Vec3::new(w.vel.x * slow, w.vel.y * slow, w.vel.z);
        b.pos += w.vel * dt;
        // What: A quaternion is the rotation type of the game,
        //       and multiplying two of them adds one turn to the other.
        // Why:  The wreck turns a little each step around the axis its `spin` gives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // w.turn = normalize(quat(w.spin.x * dt * 0.5, w.spin.y * dt * 0.5, w.spin.z * dt * 0.5, 1)) * w.turn;
        // ```
        let s = w.spin * dt;
        w.turn = (Quat::from_xyzw(s.x * 0.5, s.y * 0.5, s.z * 0.5, 1.0).normalize() * w.turn).normalize();
        let ground = terrain.surface(b.pos.truncate());
        if b.pos.z > ground + w.size * 0.25 {
            continue;
        }
        let at = b.pos.with_z(ground);
        if ground <= WATER {
            fx.write(Fx::Splash { at, size: w.size * 1.1 });
        } else {
            scars.write(Scar::Crater { at, r: w.size * 0.36, burn: w.size * 1.25 });
        }
        fx.write(Fx::Boom { at: at + Vec3::Z * 1.5, size: w.size * 0.9, vel: w.vel.with_z(0.0) * 0.5 });
        // What: `entity(e).despawn()` removes the entity with its body and wreck from the world.
        // Why:  The fall is over,
        //       so nothing keeps falling below the ground.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // commands.entity(e).despawn();
        // ```
        commands.entity(e).despawn();
    }
}

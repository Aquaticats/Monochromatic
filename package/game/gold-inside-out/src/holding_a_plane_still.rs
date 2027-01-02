//! Holding one plane still for a picture.
//!
//! What:
//!     `holding_a_plane_still.rs` holds `Pose`,
//!     the place and frame at which a plane is held still,
//!     `hold_from`,
//!     which counts the frames and sets the scale for the autopilot's run ahead,
//!     `hold`,
//!     which puts the plane you fly back at that place with full hull,
//!     and `trigger`,
//!     which holds the trigger down and points the guns.
//! Why:
//!     The `--pose` and `--fire` options need one plane fixed at a place in the air
//!     so a still picture and the numbers of its shots can be checked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // holdingAPlaneStill.ts: the Pose resource and the systems that hold a plane at it.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the `Resource` derive,
///     the parameters `Commands`,
///     `Res`,
///     `ResMut`,
///     `Query` and `Local` that a system takes,
///     the types `Entity` and `Vec2`,
///     and the `default()` helper.
/// Why:
///     `Pose` is a Bevy resource,
///     and the three systems here take the commands,
///     the resources and the queries of the world through those parameters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Commands, Entity, Local, Query, Res, ResMut, Resource, Vec2 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     These names come from the game's library,
///     `gold_inside_out`:
///     `Body` is the component that gives each thing its place and arrival number,
///     `Scroll` is the resource of how far along the valley the view is,
///     `Upgrades` is what gold bought for the whole game,
///     `planes` is the module of your planes,
///     its `Plane` and `Status`,
///     `flight` is the module of how a plane moves,
///     its `Air` is one plane's movement,
///     `weapons` is the module of the shots,
///     its `Shot` marks a shot in the air,
///     and `bot` is the module of the computer flying your plane.
/// Why:
///     `hold` puts the plane you fly in flying order with full hull and jumps its `Body` to the pose,
///     despawns the `weapons::Shot`s in the air,
///     and `hold_from` removes `bot::Bot` when the held frame is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body, Scroll, Upgrades } from 'gold_inside_out/game';
/// import * as bot from 'gold_inside_out/game/bot';
/// import * as flight from 'gold_inside_out/game/flight';
/// import * as planes from 'gold_inside_out/game/planes';
/// import * as weapons from 'gold_inside_out/game/weapons';
/// ```
use gold_inside_out::game::{Body, Scroll, Upgrades, bot, flight, planes, weapons};
/// What:
///     `Quality` is the resource of the player's picture choices:
///     the share of the window size the land is drawn at,
///     whether that share is chosen automatically,
///     and the water reflections,
///     the glow and the steady ground.
/// Why:
///     `hold_from` reads the scale the settings asked for,
///     draws at 0.2 while the autopilot plays ahead,
///     and puts the asked scale back when the held frame is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Quality } from 'gold_inside_out/render';
/// ```
use gold_inside_out::render::Quality;

/// What:
///     `Pose` is the Bevy resource of a plane held still for pictures:
///     where it is held,
///     the frame it appears at,
///     the frame now,
///     how far up the trigger is held and whether the enemy's copies of your planes line up.
/// Why:
///     `--pose` fixes one plane at a place in the air from a chosen frame on,
///     and the systems that draw the pictures read its place to put other planes around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pose = { at: Vec3; from: number; now: number; fire: number | undefined; rivals: boolean };
/// ```
#[derive(Resource)]
pub(super) struct Pose {
    /// Where the plane is held still,
    /// in world units.
    pub(super) at: Vec3,
    /// Frame number from which the plane is held still and the autopilot stops.
    pub(super) from: u32,
    /// Frames counted since the app started,
    /// the first one being 0.
    pub(super) now: u32,
    /// Degrees up the trigger is held,
    /// when `--fire` holds it.
    pub(super) fire: Option<f32>,
    /// Show the enemy's copies of your planes instead of the valley's machines.
    pub(super) rivals: bool,
}
/// What:
///     `hold_from` counts the frames of the app and sets the land-detail scale for `--pose`:
///     at the first frame it keeps the scale the settings asked for,
///     draws the land at 0.2 while the autopilot plays ahead,
///     and at the held frame it puts the kept scale back and removes `bot::Bot`.
/// Why:
///     With `--demo` the autopilot plays to the chosen frame quickly at a low scale,
///     and the picture of the held plane must be drawn at the full scale the settings asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdFrom(commands: Commands, p: Pose, q: Quality, full: Local<number>): void {
///   if (p.now === 0) { full = q.scale; q.scale = p.from > 0 ? 0.2 : q.scale; }
///   p.now += 1;
///   if (p.now === p.from) { q.scale = full; commands.removeResource(bot.Bot); }
/// }
/// ```
pub(super) fn hold_from(mut commands: Commands, mut p: ResMut<Pose>, mut q: ResMut<Quality>, mut full: Local<f32>) {
    if p.now == 0 {
        *full = q.scale;
        q.scale = if p.from > 0 { 0.2 } else { q.scale };
    }
    p.now += 1;
    if p.now == p.from {
        q.scale = *full;
        commands.remove_resource::<bot::Bot>();
    }
}
/// What:
///     `hold` keeps the plane you fly at `Pose.at` once frame `Pose.from` is reached:
///     it despawns the shots in the air while the trigger is not held,
///     sets the lead plane to flying with full hull,
///     a new standing-still movement,
///     no distance ahead of the screen and no time of safety left,
///     jumps its place there,
///     and puts the view at that height.
/// Why:
///     A picture of the plane at a chosen place must show it whole,
///     without old shots in the air and with the view on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hold(commands: Commands, shots: Query<Entity, With<Shot>>, p: Pose, up: Upgrades,
///   planes: Query<[Plane, Body]>, scroll: Scroll): void {
///   if (p.now < p.from) return;
///   for (const e of shots) if (p.fire === undefined) commands.entity(e).despawn();
///   for (const [q, b] of planes) if (q.lead) { q.status = Flying; q.air = default; q.ahead = 0; q.hull = fullHull(q.kind, up); q.safe = 0; b.jump(p.at); }
///   scroll.y = p.at.y; scroll.prev = p.at.y;
/// }
/// ```
pub(super) fn hold(mut commands: Commands, shots: Query<Entity, With<weapons::Shot>>, p: Res<Pose>, up: Res<Upgrades>, mut planes: Query<(&mut planes::Plane, &mut Body)>, mut scroll: ResMut<Scroll>) {
    if p.now < p.from {
        return;
    }
    for e in shots.iter().filter(|_| return p.fire.is_none()) {
        commands.entity(e).despawn();
    }
    for (mut q, mut b) in &mut planes {
        if q.lead {
            q.status = planes::Status::Flying;
            (q.air, q.ahead, q.hull, q.safe) = (flight::Air::default(), 0.0, planes::full_hull(q.kind, &up), 0.0);
            b.jump(p.at);
        }
    }
    *scroll = Scroll { y: p.at.y, prev: p.at.y, ..default() };
}

/// What:
///     `trigger` holds the trigger down from frame `Pose.from` on,
///     pointing the guns `Pose.fire` degrees up when `--fire` gave a number.
/// Why:
///     A picture of the guns firing needs the trigger held at a chosen moment and angle,
///     and the pilot's request is where the rules read it from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trigger(p: Pose, pilot: Pilot): void {
///   if (p.fire !== undefined && p.now >= p.from) pilot = { ...defaultPilot(), guns: true, aim: [0, p.fire] };
/// }
/// ```
pub(super) fn trigger(p: Res<Pose>, mut pilot: ResMut<gold_inside_out::game::Pilot>) {
    if let Some(up) = p.fire.filter(|_| return p.now >= p.from) {
        *pilot = gold_inside_out::game::Pilot { guns: true, aim: Some(Vec2::new(0.0, up)), ..default() };
    }
}

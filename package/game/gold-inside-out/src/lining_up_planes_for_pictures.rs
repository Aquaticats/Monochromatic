//! Lining planes up around the plane held still.
//!
//! What:
//!     `lining_up_planes_for_pictures.rs` holds `line_worn`,
//!     which puts planes of both sides around the held plane whole,
//!     at half their hull and nearly gone,
//!     and `line_up`,
//!     which puts every kind of enemy in front of it,
//!     as it stands in the valley and as a factory builds it.
//! Why:
//!     The `--worn` and `--parade` options exist to check in one picture
//!     that planes and enemies look right at every stage of damage and for every kind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // liningUpPlanesForPictures.ts: the systems that arrange planes around the held plane for a picture.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the parameters `Commands`,
///     `Res`,
///     `Query` and `Local` that a system takes,
///     the types `Entity` and `Vec3`,
///     and the `default()` helper.
/// Why:
///     Both systems here are Bevy systems that spawn and move the bodies of the lined-up planes,
///     so they need the commands,
///     the queries and `Vec3` places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Commands, Entity, Local, Query, Res, Vec3 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `Pose` is the resource of the plane held still for pictures,
///     declared in the part `src/holding_a_plane_still.rs` beside this file:
///     where it is held,
///     the frame it appears at and the frame now.
/// Why:
///     Both systems hold off until frame `Pose.from` is reached and place the lined-up planes around `Pose.at`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pose } from './holding_a_plane_still';
/// ```
use super::holding_a_plane_still::Pose;
/// What:
///     These names come from the game's library,
///     `gold_inside_out`:
///     `Body` is the component that gives each thing its place and arrival number,
///     `Upgrades` is what gold bought for the whole game,
///     `planes` is the module of your planes with `Plane`,
///     `Kind`,
///     `KINDS` and `Plane::full`,
///     and `flight` is the module of how a plane moves with its `Air`.
/// Why:
///     `line_worn` and `line_up` spawn a `planes::Plane` for each row of the pictures,
///     wrap it with a `Body` at its place,
///     and `line_worn` sets the movement of each plane with `flight::Air::default()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body, Upgrades } from 'gold_inside_out/game';
/// import * as flight from 'gold_inside_out/game/flight';
/// import * as planes from 'gold_inside_out/game/planes';
/// ```
use gold_inside_out::game::{Body, Upgrades, flight, planes};

/// Planes of both sides around the one that is held still:
/// whole,
/// at half their hull,
/// and nearly gone.
pub(super) fn line_worn(mut commands: Commands, p: Res<Pose>, up: Res<Upgrades>, mut foes: Query<(Entity, &mut gold_inside_out::game::foes::Foe, &mut Body)>, mut planes: Query<(Entity, &mut planes::Plane, &mut Body), Without<gold_inside_out::game::foes::Foe>>, mut made: Local<Vec<(Entity, Vec3)>>) {
    /// What:
    ///     `use planes::Kind as P;` gives the short name `P` to the enum of plane kinds of the game's `planes` module.
    /// Why:
    ///     The two rows of worn planes are Kestrels,
    ///     written `P::Kestrel`,
    ///     and the short name keeps those lines from repeating the long path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Kind as P } from 'gold_inside_out/game/planes';
    /// ```
    use planes::Kind as P;
    /// What:
    ///     `use gold_inside_out::game::foes::{Foe, FoeKind as K};` brings the `Foe` component and the enum of enemy kinds,
    ///     under the short name `K`,
    ///     from the game's `foes` module.
    /// Why:
    ///     The first row of the picture holds enemy copies of planes,
    ///     written `K::Rival(...)` and `K::Scarab`,
    ///     spawned as `Foe` components.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Foe, FoeKind as K } from 'gold_inside_out/game/foes';
    /// ```
    use gold_inside_out::game::foes::{Foe, FoeKind as K};
    if p.now < p.from.max(4) {
        return;
    }
    /// What:
    ///     `const LEFT: [f32; 3] = [1.0, 0.5, 0.08];` holds the three shares of a plane's hull the picture shows:
    ///     whole,
    ///     half,
    ///     and nearly gone.
    /// Why:
    ///     Each row of the picture repeats the same plane at these three shares,
    ///     so the three columns can be compared side by side.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const LEFT = [1.0, 0.5, 0.08];
    /// ```
    const LEFT: [f32; 3] = [1.0, 0.5, 0.08];
    if made.is_empty() {
        let rows = [(K::Rival(P::Scythe), 40.0), (K::Scarab, 66.0)];
        for (k, y) in rows {
            for (i, left) in LEFT.into_iter().enumerate() {
                let at = p.at + Vec3::new((i as f32 - 1.0) * 26.0, y, -2.0);
                let mut f = Foe { yaw: std::f32::consts::PI, ..Foe::new(k) };
                f.hull *= left;
                let id = 900 + made.len() as u32;
                made.push((commands.spawn((f, Body { id, ..Body::at(at) })).id(), at));
            }
        }
        for (kind, y, gold) in [(P::Kestrel, -3.0, false), (P::Kestrel, 18.0, true)] {
            for (i, left) in LEFT.into_iter().enumerate() {
                let at = p.at + Vec3::new((i as f32 - 1.0) * 26.0, y, 0.0);
                let mut q = planes::Plane { gold, status: planes::Status::Parked(0), ..planes::Plane::full(kind, &up) };
                q.hull *= left;
                let id = 40 + made.len() as u32;
                made.push((commands.spawn((q, Body { id, ..Body::at(at) })).id(), at));
            }
        }
    }
    for (e, mut f, mut b) in &mut foes {
        match made.iter().find(|m| return m.0 == e) {
            Some(m) => {
                (f.vel, f.lean, f.yaw, f.charge, f.cool) = (Vec3::ZERO, Vec2::ZERO, std::f32::consts::PI, 0.0, 1.0);
                b.jump(m.1);
            }
            None => commands.entity(e).despawn(),
        }
    }
    // The one you fly is out of the picture.
    for (e, mut q, mut b) in &mut planes {
        match made.iter().find(|m| return m.0 == e) {
            Some(m) => {
                (q.air, q.status) = (flight::Air::default(), planes::Status::Flying);
                b.jump(m.1);
            }
            None => b.jump(p.at - Vec3::Y * 60.0),
        }
    }
}

/// Every kind of enemy in front of the plane that is held still:
/// as it stood in the valley,
/// and as a factory builds it.
pub(super) fn line_up(mut commands: Commands, p: Option<Res<Pose>>, mut foes: Query<(Entity, &mut gold_inside_out::game::foes::Foe, &mut Body)>, mut made: Local<Vec<(Entity, Vec3)>>) {
    /// What:
    ///     `use gold_inside_out::game::foes::{Foe, FoeKind as K};` brings the `Foe` component and the enum of enemy kinds,
    ///     under the short name `K`,
    ///     from the game's `foes` module.
    /// Why:
    ///     The rows of this picture hold every enemy kind,
    ///     written `K::Tank`,
    ///     `K::Golem` and the rest,
    ///     spawned as `Foe` components.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Foe, FoeKind as K } from 'gold_inside_out/game/foes';
    /// ```
    use gold_inside_out::game::foes::{Foe, FoeKind as K};
    let Some(pose) = p.filter(|pose| return pose.now >= pose.from.max(4)) else { return };
    if made.is_empty() {
        let kinds = [K::Tank, K::Golem, K::Boat, K::Mine, K::Crystal { site: 0 }, K::Prism { site: 0 }, K::Wraith, K::Scarab, K::Manta, K::Rival(planes::Kind::Tempest), K::Rival(planes::Kind::Cinder)];
        let copies: Vec<K> = planes::KINDS.into_iter().filter(|k| return k.copied()).map(K::Rival).collect();
        for (i, k) in copies.iter().copied().enumerate().filter(|_| return pose.rivals) {
            for plain in [false, true] {
                let at = pose.at + Vec3::new((i as f32 - (copies.len() - 1) as f32 * 0.5) * 21.0, if plain { 48.0 } else { 26.0 }, -4.0);
                let f = Foe { number: if plain { 71 + 137 * i as u32 } else { 0 }, yaw: std::f32::consts::PI, ..Foe::new(k) };
                made.push((commands.spawn((f, Body::at(at))).id(), at));
            }
        }
        for (i, k) in kinds.into_iter().enumerate().filter(|_| return !pose.rivals) {
            for plain in [false, true] {
                let at = pose.at + Vec3::new((i % 5) as f32 * 21.0 - if i < 5 { 42.0 } else { 31.0 }, 34.0 + if i < 5 { 0.0 } else { 44.0 } + if plain { 0.0 } else { 22.0 }, -14.0);
                let mut f = Foe { number: if plain { [7, 23, 104, 56, 38, 41, 9, 62, 185, 71, 208][i] } else { 0 }, ..Foe::new(k) };
                f.yaw = std::f32::consts::PI;
                made.push((commands.spawn((f, Body::at(at))).id(), at));
            }
        }
    }
    for (e, mut f, mut b) in &mut foes {
        match made.iter().find(|m| return m.0 == e) {
            Some(m) => {
                (f.vel, f.lean, f.yaw, f.charge, f.cool) = (Vec3::ZERO, Vec2::ZERO, std::f32::consts::PI, 0.0, 1.0);
                f.aim = Vec3::new(0.0, -1.0, 0.1).normalize();
                b.jump(m.1);
            }
            None => commands.entity(e).despawn(),
        }
    }
}

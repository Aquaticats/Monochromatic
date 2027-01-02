//! What:
//!     What each message from the game's rules adds to the air:
//!     a bomb's fire and stones,
//!     a crash,
//!     a spark,
//!     a bullet's glance,
//!     dust,
//!     a gate opening,
//!     a splash,
//!     a muzzle flash,
//!     a lightning arc,
//!     a falling building,
//!     coins,
//!     a captured or shut-down site,
//!     skid marks,
//!     hurt,
//!     a take-off,
//!     a flame's lick,
//!     a burning tree,
//!     a prism beam and a burst.
//! Why:
//!     The rules announce an event once as an `Fx` message,
//!     and this file turns each message into the smoke,
//!     light and ring the player sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // For every message in the queue, switch on its kind and push effects into Bits.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     `MessageReader` reads the queued messages,
///     `ResMut` lends the one mutable resource the function writes
///     and `Res` lends the read-only one,
///     while `Vec3` and `Quat` are the vector and rotation types the effects use.
/// Why:
///     The message reader and the two resource handles are the function's arguments,
///     so Bevy can hand them to it as a system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, ResMut, MessageReader, Vec3, Quat } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `use super::arms;` brings the `arms` module of the show folder,
///     which draws the effects of the heavier weapons.
/// Why:
///     Five message kinds are handled there in `arms::receive`,
///     so this file passes the same bits list and message along to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './arms';
/// ```
use super::arms;
/// What:
///     Twelve names come from the effects kept between frames:
///     `Bits` is the shared list of effects,
///     `Bit` is one effect,
///     `Look` picks its shape,
///     `Arc`,
///     `Beam`,
///     `Fire` and `Ruin` are the longer-lived records this file appends,
///     and the colours `FIRE`,
///     `GOLD`,
///     `HUES`,
///     `REDDISH` and `SOOT` tint its glow and smoke.
/// Why:
///     Every message arm adds bits and flashes with these shapes and colours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arc, Beam, Bit, Bits, FIRE, Fire, GOLD, HUES, Look, REDDISH, Ruin, SOOT } from './effects_kept_between_frames';
/// ```
use super::effects_kept_between_frames::{Arc, Beam, Bit, Bits, FIRE, Fire, GOLD, HUES, Look, REDDISH, Ruin, SOOT};
/// What:
///     `use crate::game::*;` brings the shared game types from `src/game/mod.rs`,
///     above all `Fx`,
///     the message enum that says what the rules just did.
/// Why:
///     This file matches on every `Fx` variant the rules can send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     `Terrain` is the height map and site list of the valley,
///     and `WATER` is the height of the river's surface.
/// Why:
///     A gate opening and a building falling read the place and size of their site from the terrain,
///     and a splash lies on the water.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::{Terrain, WATER};

/// Turn messages from the rules into things to see.
pub(super) fn receive(mut msgs: MessageReader<Fx>, mut bits: ResMut<Bits>, terrain: Res<Terrain>) {
    let b = &mut *bits;
    for m in msgs.read() {
        match m {
            Fx::Boom { at, size, vel } => {
                b.boom(*at, *size, *vel);
                if *size > 5.0 {
                    b.rocks(*at, 1.0, (*size * 0.6) as i32, 16.0, 0.9, Vec3::new(0.85, 0.62, 0.60), *vel);
                }
            }
            Fx::Crash { at, vel } => {
                b.boom(*at, 13.0, *vel * 0.7);
                b.boom(*at + Vec3::new(3.0, 2.0, 3.0), 8.0, *vel * 0.7);
                b.shake = 1.5;
                b.white = b.white.max(0.25);
                b.rocks(*at, 2.0, 16, 26.0, 1.5, Vec3::new(1.0, 0.45, 0.35), *vel);
                for _ in 0..16 {
                    let v = *vel * b.within(0.1, 0.4) + b.way() * 7.0;
                    let s = b.within(3.0, 6.0);
                    let mut p = Bit::new(Look::Smoke { heat: 0.7 }, *at, v, b.within(1.5, 2.8), (s * 0.6, s * 2.0), Vec3::new(0.05, 0.04, 0.06));
                    p.drag = 1.5;
                    p.fall = -9.0;
                    b.add(p);
                }
            }
            Fx::Spark { at, col } => {
                b.add(Bit::new(Look::Glow { core: 0.5 }, *at, Vec3::ZERO, 0.10, (1.8, 2.6), *col));
                b.flash(*at, *col * 1.6, 13.0, 0.10);
                for _ in 0..4 {
                    let v = (b.way() + Vec3::new(0.0, -0.5, 0.4)) * b.within(9.0, 26.0);
                    let mut p = Bit::new(Look::Spark, *at, v, b.within(0.14, 0.34), (0.26, 0.08), *col * 1.5);
                    p.fall = 36.0;
                    b.add(p);
                }
            }
            Fx::Glance { at, way } => {
                // Sparks fly on the way the bullet goes on.
                let col = Vec3::new(0.7, 1.9, 1.1);
                b.add(Bit::new(Look::Glow { core: 0.5 }, *at, Vec3::ZERO, 0.09, (1.4, 2.0), col));
                for _ in 0..3 {
                    let v = way.normalize_or(Vec3::Z) * b.within(14.0, 34.0) + b.way() * b.within(3.0, 10.0);
                    let mut p = Bit::new(Look::Spark, *at, v, b.within(0.12, 0.26), (0.22, 0.06), col * 1.4);
                    p.fall = 30.0;
                    b.add(p);
                }
            }
            Fx::Dust { at } => {
                for _ in 0..2 {
                    let v = Vec3::new(b.within(-3.0, 3.0), b.within(-3.0, 3.0), b.within(4.0, 9.0));
                    let mut p = Bit::new(Look::Smoke { heat: 0.0 }, *at, v, b.within(0.4, 0.8), (0.7, 2.6), Vec3::new(0.42, 0.33, 0.46));
                    p.drag = 2.0;
                    p.alpha = 0.7;
                    b.add(p);
                }
            }
            Fx::Built { site } => {
                // The gate opens, and out it comes.
                let s = terrain.sites[*site];
                let at = s.pos.extend(s.base + 4.0) - Vec3::Y * s.r;
                b.flash(at, Vec3::new(2.2, 0.9, 0.3), 34.0, 0.5);
                for _ in 0..6 {
                    let v = Vec3::new(b.within(-6.0, 6.0), b.within(-7.0, -2.0), b.within(2.0, 6.0));
                    let mut p = Bit::new(Look::Smoke { heat: 0.25 }, at, v, b.within(0.7, 1.4), (1.4, 5.0), Vec3::new(0.30, 0.24, 0.34));
                    p.drag = 1.8;
                    p.alpha = 0.6;
                    b.add(p);
                }
            }
            Fx::Splash { at, size } => {
                b.add(Bit::new(Look::Ring { thick: 0.30, flat: Quat::IDENTITY }, at.with_z(WATER + 0.12), Vec3::ZERO, 0.9, (size * 0.5, size * 3.4), Vec3::new(0.35, 0.55, 0.62)));
                for _ in 0..(4.0 + size) as i32 {
                    let v = Vec3::new(b.within(-3.0, 3.0), b.within(-3.0, 3.0), b.within(5.0, 13.0)) * (0.5 + size * 0.17);
                    let mut p = Bit::new(Look::Smoke { heat: 0.0 }, at.with_z(WATER), v, b.within(0.4, 0.9), (size * 0.30 + 0.2, size * 0.75 + 0.4), Vec3::new(0.62, 0.78, 0.88));
                    p.fall = 30.0;
                    p.alpha = 0.75;
                    b.add(p);
                }
            }
            Fx::Muzzle { at, vel, col } => {
                b.add(Bit::new(Look::Glow { core: 0.45 }, *at + Vec3::Y * 1.0, *vel, 0.055, (1.5, 2.2), *col));
                b.flash(*at, *col * 0.9, 17.0, 0.07);
            }
            Fx::Arc { points, level, foe } => {
                let hot = if *foe { REDDISH * 3.0 } else { Vec3::new(1.1, 2.0, 3.4).lerp(Vec3::new(2.6, 2.0, 4.2), level[1] as f32 / 3.0) };
                let (dot, spark) = if *foe { (Vec3::new(1.9, 0.35, 0.6), Vec3::new(2.4, 0.5, 0.7)) } else { (Vec3::new(0.45, 1.0, 1.7), Vec3::new(0.6, 1.4, 2.2)) };
                for (i, p) in points.iter().enumerate().skip(1) {
                    b.flash(*p, hot * if i == 1 { 1.5 } else { 1.0 }, 26.0, 0.16);
                    b.add(Bit::new(Look::Glow { core: 0.4 }, *p, Vec3::ZERO, 0.13, (3.4, 1.2), dot));
                    for _ in 0..3 {
                        let v = b.way() * b.within(12.0, 30.0);
                        let mut s = Bit::new(Look::Spark, *p, v, b.within(0.12, 0.30), (0.22, 0.05), spark);
                        s.fall = 20.0;
                        b.add(s);
                    }
                }
                b.arcs.push(Arc { points: points.clone(), age: 0.0, level: *level, foe: *foe });
            }
            Fx::Collapse { site, way } => {
                let s = terrain.sites[*site];
                b.shake = (b.shake + 0.7).min(1.4);
                b.ruins.push(Ruin { site: *site, age: 0.0 });
                let c = s.pos.extend(s.base + s.tall * 0.55);
                b.boom(c, (s.r * 0.75).clamp(6.0, 13.0), Vec3::ZERO);
                // The stones fly on the way it was hit.
                b.rocks(c, s.r * 0.5, 18, 21.0, 1.7, Vec3::splat(1.0), *way * 26.0);
            }
            Fx::Coins { at, gold } => {
                for _ in 0..(gold / 8).clamp(2, 14) {
                    let v = b.way() * Vec3::new(17.0, 17.0, 6.0) + Vec3::Z * b.within(14.0, 26.0);
                    let mut p = Bit::new(Look::Coin, *at, v, b.within(1.3, 2.0), (1.5, 1.5), Vec3::ONE);
                    p.spin = b.within(4.0, 9.0);
                    b.add(p);
                }
            }
            Fx::Capture { site } => {
                let s = terrain.sites[*site];
                let c = s.pos.extend(s.base + s.tall + 0.4);
                for k in 0..3 {
                    let mut p = Bit::new(Look::Ring { thick: 0.22, flat: Quat::IDENTITY }, c + Vec3::Z * k as f32 * 1.5, Vec3::Z * 9.0, 1.1 + k as f32 * 0.25, (3.0, s.r * 2.2), GOLD * 1.6);
                    p.age = -0.12 * k as f32;
                    b.add(p);
                }
                for _ in 0..26 {
                    let a = b.roll() * std::f32::consts::TAU;
                    let at = c + Vec3::new(a.cos(), a.sin(), 0.0) * s.r * b.within(0.5, 1.0);
                    let mut p = Bit::new(Look::Glow { core: 0.5 }, at, Vec3::Z * b.within(8.0, 24.0), b.within(0.7, 1.5), (0.9, 0.2), GOLD * 1.3);
                    p.drag = 0.8;
                    b.add(p);
                }
                b.flash(c + Vec3::Z * 6.0, Vec3::new(4.0, 2.6, 0.8), 60.0, 1.0);
            }
            Fx::Shut { site, .. } => {
                // Its lamps burst one after the other, and it goes dark.
                let s = terrain.sites[*site];
                let c = s.pos.extend(s.base + s.tall + 0.3);
                for k in 0..8 {
                    let a = k as f32 / 8.0 * std::f32::consts::TAU;
                    let at = c + Vec3::new(a.cos(), a.sin(), 0.0) * s.r * 1.03;
                    for _ in 0..4 {
                        let v = b.way() * Vec3::new(9.0, 9.0, 4.0) + Vec3::Z * b.within(5.0, 15.0);
                        let mut p = Bit::new(Look::Spark, at, v, b.within(0.35, 0.8), (0.32, 0.05), GOLD * 2.2);
                        p.age = -0.07 * k as f32;
                        p.drag = 0.6;
                        b.add(p);
                    }
                    b.flash(at + Vec3::Z * 2.0, Vec3::new(1.6, 0.9, 0.3), 14.0, 0.35);
                }
            }
            Fx::Skid { at } => {
                for _ in 0..3 {
                    let v = Vec3::new(b.within(-9.0, 9.0), b.within(-22.0, -4.0), b.within(2.0, 9.0));
                    let mut p = Bit::new(Look::Spark, *at, v, b.within(0.2, 0.5), (0.28, 0.06), Vec3::new(1.8, 0.9, 0.3));
                    p.fall = 30.0;
                    b.add(p);
                }
            }
            Fx::Hurt { amount } => {
                b.hurt = (b.hurt + 0.25 + amount * 0.02).min(1.0);
                b.shake = (b.shake + 0.30).min(1.2);
            }
            Fx::TakeOff { at } => {
                for k in 0..10 {
                    let a = k as f32 / 10.0 * std::f32::consts::TAU;
                    let mut p = Bit::new(Look::Smoke { heat: 0.0 }, *at - Vec3::Z * 2.0, Vec3::new(a.cos(), a.sin(), 0.12) * 17.0, 0.9, (1.2, 4.0), Vec3::new(0.45, 0.37, 0.50));
                    p.drag = 2.6;
                    p.alpha = 0.6;
                    b.add(p);
                }
            }
            Fx::Lick { at, vel, size, hot } => {
                for _ in 0..2 {
                    let v = *vel + b.way() * 7.0 + Vec3::Z * 3.0;
                    let s = size * b.within(0.7, 1.1);
                    let place = *at + b.way() * *size * 0.4;
                    let p = Bit::new(Look::Flame { heat: 1.25, hue: HUES[*hot as usize] }, place, v, b.within(0.18, 0.36), (s, s * 1.5), SOOT);
                    b.add(p);
                }
            }
            Fx::Burn { at, tall } => b.fires.push(Fire { at: *at, tall: *tall, age: 0.0, life: 0.0 }),
            Fx::Beam { from, to } => {
                b.beams.push(Beam { from: *from, to: *to, age: 0.0 });
                b.flash(*to, REDDISH * 8.0, 40.0, 0.35);
                b.flash(*from, REDDISH * 5.0, 40.0, 0.35);
                b.add(Bit::new(Look::Glow { core: 0.7 }, *to, Vec3::ZERO, 0.30, (6.0, 2.0), REDDISH * 1.6));
                b.shake = (b.shake + 0.15).min(1.2);
                for _ in 0..14 {
                    let v = (b.way() + Vec3::Z * 0.5) * b.within(12.0, 34.0);
                    let mut p = Bit::new(Look::Spark, *to, v, b.within(0.2, 0.5), (0.30, 0.06), REDDISH * 1.8);
                    p.fall = 34.0;
                    b.add(p);
                }
            }
            Fx::Burst { at, size } => {
                b.boom(*at, size * 0.55, Vec3::ZERO);
                b.add(Bit::new(Look::Ring { thick: 0.30, flat: Quat::IDENTITY }, *at, Vec3::ZERO, 0.35, (size * 0.4, *size), FIRE * 1.8));
                b.rocks(*at, 1.5, 7, 24.0, 0.9, Vec3::new(1.0, 0.7, 0.5), Vec3::ZERO);
            }
            Fx::Cannon { .. } | Fx::Pierce { .. } | Fx::Launch { .. } | Fx::Cut { .. } | Fx::Pop { .. } => arms::receive(b, m),
            Fx::Low { .. } | Fx::Say(_) => {}
        }
    }
}

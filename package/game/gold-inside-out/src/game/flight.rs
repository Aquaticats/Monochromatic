//! How a plane moves.
//! Nothing here jumps:
//! the engine,
//! the wings and the air push,
//! and the plane
//! answers as slowly as it is heavy.
//! Your keys,
//! the plane that flies itself,
//! the autopilot and
//! every look ahead go through the same `step`,
//! so nobody guesses wrong about what a plane does.
/// What:
///     `use super::Pilot;` brings the `Pilot` resource from `src/game/mod.rs`,
///     the stick and trigger input for one plane.
/// Why:
///     `Frame::step` reads the stick from a `Pilot` to steer the plane,
///     and gliding uses its default as no input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pilot } from '.';
/// ```
use super::Pilot;
/// What:
///     `use super::planes::Plane;` brings the `Plane` component from `src/game/planes.rs`,
///     the state of one plane with its kind,
///     air,
///     fuel and weight.
/// Why:
///     `Frame::of` reads a plane's craft,
///     weight,
///     wing upgrades and fuel to build the numbers for its flight step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plane } from './planes';
/// ```
use super::planes::Plane;
/// What:
///     `use crate::maths::Same;` brings the `Same` trait from `src/maths.rs`,
///     the deterministic `expo`,
///     `power` and other curve functions of the game.
/// Why:
///     Flight steps use `expo` and `power` to ease speeds,
///     so every computer flies the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Same } from '../maths';
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning::{self as t, Craft};` brings the tuning module as `t`,
///     and the `Craft` record type that holds one kind of plane's numbers.
/// Why:
///     Flight reads each kind's lag,
///     thrust and heaviness from its `Craft`,
///     and uses shared limits such as top speed and gravity from `t`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// import type { Craft } from '../tuning';
/// ```
use crate::tuning::{self as t, Craft};
/// What:
///     `use bevy::prelude::*;` brings the Bevy prelude names,
///     including the `Vec2` and `Vec3` vector types.
/// Why:
///     The flight code stores movement and speeds in `Vec3` and uses `Vec2` for gliding drag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec2, Vec3 } from 'bevy';
/// ```
use bevy::prelude::*;

/// The movement of a plane.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Air {
    /// Sideways,
    /// along the valley and up.
    pub vel: Vec3,
    /// The speed the engine keeps while the throttle is left alone.
    pub hold: f32,
    /// How long the plane has been hanging still.
    pub still: f32,
}

/// What a plane is like right now,
/// apart from how it moves.
/// Worked out once for each step.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Weight,
    /// where 1 is an empty plane of this kind.
    pub weight: f32,
    /// Fuel left to burn.
    pub engine: bool,
    /// Seconds the plane takes to answer a change of stick.
    lag: f32,
    /// Fastest sideways speed,
    /// in game units a second.
    side: f32,
    /// Fastest climb,
    /// in game units a second.
    up: f32,
    /// Fastest dive,
    /// in game units a second.
    down: f32,
    /// Acceleration at full throttle,
    /// in game units a second squared.
    push: f32,
    /// Deceleration at full brake,
    /// in game units a second squared.
    brake: f32,
    /// Square root of the weight.
    root: f32,
}

/// What is on board as a share of the empty plane,
/// with 1 added for the plane.
pub fn weight(c: &Craft, fuel: f32, ammo: u32, bombs: u32) -> f32 {
    return 1.0 + c.heavy.0 * fuel / t::FUEL + c.heavy.1 * ammo as f32 / c.rounds.max(1) as f32 + c.heavy.2 * bombs as f32 / c.bombs.max(1) as f32
}

/// How much of a plane's weight its wings carry at a speed;
/// the engine lifts the rest.
/// Tail first it is all of it.
pub fn carry(speed: f32) -> f32 {
    let k = ((speed - t::WINGS_FROM) / (t::WINGS_ALL - t::WINGS_FROM)).clamp(0.0, 1.0);
    return k * k * (3.0 - 2.0 * k)
}

/// How far things settle in one step of a certain length.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    /// Length of the step,
    /// in seconds.
    dt: f32,
    /// Share of the old sideways speed kept after the step,
    /// from 0 to 1.
    side: f32,
    /// Share of the old climb speed kept after the step,
    /// from 0 to 1.
    climb: f32,
}

/// What:
///     The `Frame` methods work out a plane's flight numbers for one moment and step it forward.
/// Why:
///     Every system that moves a plane uses the same `Frame` and `step`,
///     so the pilot,
///     the autopilot and the look ahead all agree on what a plane does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Frame {
///   static of(p: Plane, up: Upgrades): Frame { ... }
///   new(c: Craft, weight: number, wings: number, engine: boolean): Frame { ... }
///   step(a: Air, stick: Pilot, pace: Pace): void { ... }
///   reach(z: number, air: Air, floor: number): number { ... }
/// }
/// ```
impl Frame {
    /// What:
    ///     `of` builds the frame of a plane that is flying now:
    ///     its craft,
    ///     current weight,
    ///     wing upgrades and whether it still has fuel to burn.
    /// Why:
    ///     The movement systems ask for a plane's frame without knowing how weight is made from its load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static of(p: Plane, up: Upgrades): Frame {
    ///   return Frame.new(p.kind.craft(), p.weight(), up.wings, p.fuel > 0);
    /// }
    /// ```
    pub fn of(p: &Plane, up: &super::Upgrades) -> Self {
        return Self::new(p.kind.craft(), p.weight(), up.wings, p.fuel > 0.0)
    }
    /// `wings` counts the wing upgrades:
    /// better wings answer sooner.
    pub fn new(c: &Craft, weight: f32, wings: usize, engine: bool) -> Self {
        let agile = 1.0 + t::WINGS_STEP * wings as f32;
        return Frame {
            weight,
            engine,
            lag: t::ANSWER * c.lag * weight / agile,
            side: t::STEER_SPEED * agile,
            up: t::CLIMB_SPEED * agile * weight.power(-t::CLIMB_WEIGHT),
            down: t::CLIMB_SPEED * agile,
            push: t::ACCEL * c.thrust / weight,
            brake: t::BRAKE * c.thrust / weight,
            root: weight.sqrt(),
        }
    }
    /// Seconds a plane takes to answer the stick.
    pub fn lag(&self) -> f32 {
        return self.lag
    }
    /// Fastest sideways.
    pub fn side(&self) -> f32 {
        return self.side
    }
    /// Fastest up,
    /// and fastest down.
    pub fn climb(&self) -> (f32, f32) {
        return (self.up, self.down)
    }
    /// Speed gained in a second at full throttle.
    pub fn push(&self) -> f32 {
        return self.push
    }
    /// What:
    ///     `brake` is how much speed the plane loses in a second at full brake,
    ///     in game units a second squared.
    /// Why:
    ///     The pilot uses it to work out how fast it may still fly when it wants to slow down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// brake(): number { return this.brake; }
    /// ```
    pub fn brake(&self) -> f32 {
        return self.brake
    }
    /// Below this speed the wings of a gliding plane no longer carry it.
    pub fn stall(&self) -> f32 {
        return t::STALL * self.root
    }
    /// The speed at which it glides farthest.
    pub fn best_glide(&self) -> f32 {
        return t::GLIDE_BEST * self.root
    }
    /// What:
    ///     `pace` works out the shares by which sideways and climb speeds approach their targets in one step of `dt` seconds.
    /// Why:
    ///     `powered` eases speeds with these shares,
    ///     so the response follows the plane's lag and never jumps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pace(dt: number): Pace {
    ///   return { dt, side: Math.exp(-dt / this.lag), climb: Math.exp(-dt / (this.lag * 1.1)) };
    /// }
    /// ```
    pub fn pace(&self, dt: f32) -> Pace {
        return Pace { dt, side: (-dt / self.lag).expo(), climb: (-dt / (self.lag * 1.1)).expo() }
    }
    /// Speed lost in a second to the air when gliding level at some speed,
    /// pulling `load` times its weight.
    fn drag(&self, speed: f32, load: f32) -> f32 {
        let q = (speed / self.best_glide()).max(0.12);
        return t::GRAVITY / t::GLIDE_RATIO * 0.5 * (q * q + load * load / (q * q))
    }
    /// One moment of flight.
    pub fn step(&self, a: &mut Air, stick: &Pilot, pace: &Pace) {
        if self.engine { self.powered(a, stick, pace) } else { self.glide(a, stick, pace.dt) }
    }

    /// What:
    ///     `powered` advances one moment of flight with the engine running:
    ///     the stick sets sideways and climb speeds,
    ///     the throttle sets forward speed,
    ///     and height for speed and turns both cost a little speed.
    /// Why:
    ///     `step` calls this whenever the plane still has fuel,
    ///     and every plane the player or computer flies moves through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// powered(a: Air, stick: Pilot, pace: Pace): void { ... }
    /// ```
    fn powered(&self, a: &mut Air, stick: &Pilot, pace: &Pace) {
        let dt = pace.dt;
        let steer = stick.steer.clamp(-1.0, 1.0);
        let climb = stick.climb.clamp(-1.0, 1.0);
        let ease = |now: f32, want: f32, left: f32| return want + (now - want) * left;
        let vx = ease(a.vel.x, steer * self.side, pace.side);
        let vz = ease(a.vel.z, climb * if climb > 0.0 { self.up } else { self.down }, pace.climb);
        let mut v = a.vel.y;

        let th = stick.throttle.clamp(-1.0, 1.0);
        if th > 0.0 {
            // The air holds back harder the faster it goes.
            let k = (v / t::SPEED_MAX).max(0.0);
            v += self.push() * th * dt * if v < 0.0 { 1.6 } else { (1.0 - k * k * k * k).max(0.0) };
            a.still = 0.0;
            a.hold = v;
        } else if th < 0.0 {
            if v > 0.0 {
                v = (v + self.brake() * th * dt).max(0.0);
                a.still = 0.0;
            } else if v == 0.0 && a.still < t::STOP_PAUSE {
                a.still += dt;
            } else {
                v = (v + self.brake() * 0.6 * th * dt).max(t::SPEED_MIN.min(a.vel.y));
            }
            a.hold = v;
        } else {
            // Left alone, the engine brings back the speed it was set to, but gently.
            if a.hold.abs() < 4.0 {
                a.hold = 0.0;
            }
            let gap = a.hold - v;
            if gap > 0.0 {
                v += (self.push() * t::HOLD_PUSH).min(gap / 0.25) * dt;
            } else if a.hold > 0.0 || v < 0.0 {
                v += gap * dt / t::SPARE_SPEED;
            } else {
                // Close to a standstill it settles there, which makes landing easier.
                v = if v < 4.0 { v * (1.0 - dt / (0.25 * self.weight)).max(0.0) } else { v + gap * dt / t::SPARE_SPEED };
                if v.abs() < 0.2 {
                    v = 0.0;
                }
            }
            if v == 0.0 {
                a.still = 0.0;
            }
        }
        if v > 0.5 {
            // Height for speed and back, as far as the wings carry it.
            v -= t::GRAVITY * vz * dt / v * carry(v);
            // A turn costs a little.
            v -= (vx - a.vel.x).abs() * t::TURN_COST * carry(v);
            if v > t::SPEED_MAX {
                v += (t::SPEED_MAX - v) * dt / (t::SPARE_SPEED * 0.4);
            }
            v = v.clamp(0.0, t::SPEED_DIVE);
        }
        a.vel = Vec3::new(vx, v, vz);
    }

    /// Without an engine only speed and height are left,
    /// and the air takes some of both.
    /// The sum
    /// of the two never grows.
    fn glide(&self, a: &mut Air, stick: &Pilot, dt: f32) {
        let g = t::GRAVITY;
        let lag = self.lag();
        let s2 = a.vel.length_squared();
        let s = s2.sqrt();
        // The wind over the wings. Tail first there is none.
        let wind = Vec2::new(a.vel.y.max(0.0), a.vel.z).length();
        let best = self.best_glide();
        // Left alone it flies level while it is fast, and then sinks just enough to keep its best speed.
        let sink = if wind > best { 0.0 } else { (self.drag(wind, 1.0) + (best - wind) * 0.9) * wind / g };
        let want_z = (stick.climb.clamp(-1.0, 1.0) * self.down - sink).max(-t::CLIMB_SPEED * 1.8);
        let want_x = stick.steer.clamp(-1.0, 1.0) * self.side() * (wind / best).min(1.0);
        let (ax, az) = ((want_x - a.vel.x) / lag, (want_z - a.vel.z) / lag);
        // The wings give only so much lift; below the stalling speed less than its weight.
        let q = wind / self.stall();
        let most = g * (q * q).min(4.0);
        let need = Vec2::new(ax, az + g).length().max(0.01);
        let k = (most / need).min(1.0);
        let (accel_x, accel_z) = (ax * k, (az + g) * k - g);
        let (mut vx, mut vz) = (a.vel.x + accel_x * dt, a.vel.z + accel_z * dt);
        let lost = self.drag(wind.max(1.0), (need * k / g).min(4.0));
        let speed_squared = (s2 - 2.0 * g * vz * dt - 2.0 * lost * s * dt).max(0.0);
        let over = vx * vx + vz * vz;
        let vy = if over < speed_squared {
            (speed_squared - over).sqrt() * if a.vel.y < 0.0 { -1.0 } else { 1.0 }
        } else {
            let scale = (speed_squared / over.max(1e-6)).sqrt();
            vx *= scale;
            vz *= scale;
            0.0
        };
        a.vel = Vec3::new(vx, vy, vz);
        a.hold = vy;
        a.still = 0.0;
    }

    /// How far a plane still glides before it comes down to height `floor`,
    /// left to itself.
    pub fn reach(&self, z: f32, air: Air, floor: f32) -> f32 {
        let f = Frame { engine: false, ..*self };
        let (mut p, mut a) = (Vec3::Z * z, air);
        let dt = 0.1;
        let pace = f.pace(dt);
        for _ in 0..600 {
            f.step(&mut a, &Pilot::default(), &pace);
            p += a.vel * dt;
            if p.z <= floor {
                break;
            }
        }
        return p.y
    }
}

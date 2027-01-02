//! What:
//!     The things that move on their own each frame:
//!     the viewpoint that follows the plane you fly,
//!     the rustling dust of a falling building,
//!     the flames and smoke of burning trees,
//!     the sparks of a torn hull,
//!     the fire on the ground and on buildings,
//!     the chimneys of working factories,
//!     and the ageing of every bit,
//!     flash,
//!     bolt and beam.
//! Why:
//!     Smoke and light live over many frames,
//!     so something has to advance them and spawn the new ones their sources keep making.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Each frame: move the camera, age the effects and spawn new smoke where it burns.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the resource and query handles `Res`,
///     `ResMut` and `Query`,
///     the `Time` clock,
///     `Without` for the enemy query that skips planes,
///     and the vector and rotation types `Vec2`,
///     `Vec3` and `Quat`.
/// Why:
///     Both functions are Bevy systems whose arguments are these handles,
///     and they compute positions with those vector types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, ResMut, Query, Time, Vec2, Vec3, Quat } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `use crate::game::*;` brings the shared game types from `src/game/mod.rs`,
///     such as `Mode` (title,
///     flight,
///     shop,
///     paused,
///     won or lost),
///     `Scroll` (the valley's scroll position and speed),
///     `Body` (a position and the one before it),
///     `Upgrades`,
///     and the frame-span helper.
/// Why:
///     The camera and the effect mover read the mode,
///     the scroll and the bodies of the things in the air.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     `Blaze` is the resource that lists the patches of ground on fire.
/// Why:
///     The mover spawns sparks and smoke above each burning patch that is on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Blaze } from '../game/blaze';
/// ```
use crate::game::blaze::Blaze;
/// What:
///     `Foe` is the component of one enemy machine,
///     and `FoeKind` says which sort it is,
///     for example a seeker that must not smoke.
/// Why:
///     The mover checks the hull and kind of every enemy to throw sparks from the torn ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe, FoeKind } from '../game/foes';
/// ```
use crate::game::foes::{Foe, FoeKind};
/// What:
///     Three names about your planes come from `src/game/planes.rs`:
///     `Plane` is the component of one plane,
///     `Status` tells whether it flies,
///     parks or is lost,
///     and `full_hull` returns a kind's whole hull.
/// Why:
///     The camera finds the plane you fly by its status,
///     and the mover measures how torn each plane's hull is against its full hull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fullHull, Status } from '../game/planes';
/// import type { Plane } from '../game/planes';
/// ```
use crate::game::planes::{Plane, Status, full_hull};
/// What:
///     `Sites` is the resource that holds the live state of every building site:
///     whether it stands,
///     burns,
///     fell or is yours.
/// Why:
///     The mover looks at burning buildings,
///     working factories and smoking ruins in the site list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from '../game/sites';
/// ```
use crate::game::sites::Sites;
/// What:
///     `use crate::render::View;` brings `View`,
///     the camera of this frame:
///     its place,
///     its direction,
///     its aspect and the projection it uses.
/// Why:
///     The camera system rewrites the view from the scroll position and the shake every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { View } from '../render';
/// ```
use crate::render::View;
/// What:
///     `t` is the module `src/tuning.rs` with the game's hand-tuned numbers,
///     such as the title's scroll range,
///     the distance behind a climbing plane,
///     the fall time of a building and the size of a plane.
/// Why:
///     The camera and the mover read those numbers instead of repeating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `Built` is the kind of a building site:
///     a wall,
///     tank works,
///     yard,
///     shipyard and the rest.
/// Why:
///     The mover picks the chimney places of factories and the wall shape of ruins by kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `Terrain` is the height map and site list of the valley,
///     and `WATER` is the height of the river's surface.
/// Why:
///     The mover reads the ground height for bouncing rocks and the site places for fire and dust,
///     and a stone that falls in the river is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::{Terrain, WATER};
/// What:
///     Five names come from the effects kept between frames:
///     `Bits` is the shared list of effects,
///     `Bit` is one effect,
///     `Look` picks the shape it draws,
///     `GOLD` is the coin colour and `BEAM_TIME` is how long a prism beam lives.
/// Why:
///     The mover advances and adds bits of every look,
///     and reads the lists of flashes,
///     bolts,
///     beams,
///     ruins and fires through `Bits`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BEAM_TIME, Bit, Bits, GOLD, Look } from './effects_kept_between_frames';
/// ```
use super::effects_kept_between_frames::{BEAM_TIME, Bit, Bits, GOLD, Look};
/// What:
///     `use super::harm;` brings the `harm` module of the show folder,
///     which draws the marks of damage.
/// Why:
///     The mover calls `harm::smoke` to add the smoke of a hurt building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as harm from './harm';
/// ```
use super::harm;

/// What:
///     `camera` moves the viewpoint every frame:
///     it follows the scroll position between fixed steps,
///     pulls ahead with the plane's speed,
///     slides forward over a climbing plane,
///     advances the effect clock and the fade of shake,
///     hurt and white while the game is not paused,
///     and shakes the view.
/// Why:
///     The picture must move smoothly between the fixed game steps,
///     and the title scrolls on its own while the game's clock stands still.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function camera(view, scroll, planes, fixed, time, mode, bits): void {
///   // smooth the scroll with the fixed step's fraction, follow the lead plane,
///   // tick the clock, then place the view and add the shake offset.
/// }
/// ```
pub(super) fn camera(mut view: ResMut<View>, scroll: Res<Scroll>, planes: Query<(&Plane, &Body)>, fixed: Res<Time<Fixed>>, time: Res<Time>, mode: Res<State<Mode>>, mut bits: ResMut<Bits>) {
    let dt = time.delta_secs();
    let k = fixed.overstep_fraction();
    let smoothed = scroll.prev + (scroll.y - scroll.prev) * k;
    // The planes pull ahead a little as they speed up.
    let want = scroll.speed * 0.10;
    bits.swell += (want - bits.swell) * (1.0 - (-dt * 2.2).exp());
    // Slide forward a little over a climbing plane, so it stays off the top of the screen.
    if let Some((_, b)) = planes.iter().find(|(p, _)| return p.lead && p.status != Status::Lost) {
        let wanted_back = t::behind(b.prev.z + (b.pos.z - b.prev.z) * k);
        let lag = if bits.back == 0.0 || (wanted_back - bits.back).abs() < 0.6 { 1.0 } else { 1.0 - (-dt * 5.0).exp() };
        bits.back += (wanted_back - bits.back) * lag;
    }
    let live = !matches!(mode.get(), Mode::Paused);
    if live {
        bits.clock += dt;
        bits.shake = (bits.shake - dt * 1.9).max(0.0);
        bits.hurt = (bits.hurt - dt * 1.5).max(0.0);
        bits.white = (bits.white - dt * 3.0).max(0.0);
    }
    let y = if *mode.get() == Mode::Title { t::TITLE_FROM + (bits.clock * 9.0) % t::TITLE_LONG } else { smoothed - bits.back - bits.swell };
    let aspect = view.aspect;
    *view = View::at(y, aspect);
    let s = bits.shake * bits.shake * 1.5;
    let c = bits.clock;
    view.pos += Vec3::new((c * 47.0).sin() * s, 0.0, (c * 39.0).cos() * s);
}
/// Move everything that is only for the eye.
pub(super) fn drift(time: Res<Time>, mode: Res<State<Mode>>, terrain: Res<Terrain>, up: Res<Upgrades>, mut bits: ResMut<Bits>, planes: Query<(&Plane, &Body)>, foes: Query<(&Foe, &Body), Without<Plane>>, scroll: Res<Scroll>, sites: Res<Sites>, blaze: Res<Blaze>) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    if *mode.get() == Mode::Paused {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let home = planes.iter().find(|(p, _)| return p.lead && p.status != Status::Lost).map(|(_, b)| return b.pos);

    // Dust rolls out while a building comes down.
    let mut ruins = std::mem::take(&mut bits.ruins);
    for r in &mut ruins {
        r.age += dt;
        let s = terrain.sites[r.site];
        let n = (dt * 70.0) as i32 + 1;
        for _ in 0..n {
            let a = bits.roll() * std::f32::consts::TAU;
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            let k = (r.age / t::FALL_TIME).min(1.0);
            let high = bits.within(0.0, (1.0 - k).max(0.1)) * s.tall * 0.8;
            let size = bits.within(2.6, 5.0) * (s.r / 11.0).clamp(0.5, 1.4);
            let out = if s.kind == Built::Wall { let q = Quat::from_rotation_z(s.rot) * Vec3::X * bits.within(-1.0, 1.0) * s.r; q + d * 4.0 } else { d * s.r * 0.9 };
            let mut p = Bit::new(Look::Smoke { heat: if bits.roll() < 0.18 { 0.7 } else { 0.0 } }, s.pos.extend(s.base + 1.0 + high) + out, d * bits.within(6.0, 17.0) + Vec3::Z * bits.within(1.0, 6.0), bits.within(1.0, 2.1), (size * 0.6, size * 1.9), Vec3::new(0.36, 0.29, 0.44));
            p.drag = 1.7;
            p.alpha = 0.85;
            bits.add(p);
        }
        if bits.roll() < dt * 14.0 {
            let at = s.pos.extend(s.base + s.tall * 0.4) + bits.way() * s.r * 0.6;
            bits.rocks(at, 1.0, 2, 20.0, 1.5, Vec3::ONE, Vec3::ZERO);
        }
    }
    ruins.retain(|r| return r.age < t::FALL_TIME);
    bits.ruins = ruins;

    // Burning trees, only where they can be seen.
    let mut fires = std::mem::take(&mut bits.fires);
    for f in &mut fires {
        if f.life == 0.0 {
            f.life = bits.within(4.0, 8.0);
        }
        f.age += dt;
        let far = f.at.y - scroll.y;
        if !(-40.0..170.0).contains(&far) {
            continue;
        }
        let hot = (1.0 - f.age / (f.life * 0.55)).max(0.0);
        if bits.roll() < dt * 13.0 * hot {
            let at = f.at + Vec3::new(bits.within(-0.8, 0.8), bits.within(-0.8, 0.8), bits.within(0.2, 0.75) * f.tall);
            let mut p = Bit::new(Look::Smoke { heat: 1.0 }, at, Vec3::new(bits.within(-1.0, 1.0), 0.0, bits.within(4.0, 8.0)), bits.within(0.35, 0.7), (bits.within(0.7, 1.3), 0.5), Vec3::new(0.10, 0.06, 0.07));
            p.alpha = 0.9;
            bits.add(p);
        }
        if bits.roll() < dt * (2.0 + 3.0 * hot) * (1.0 - f.age / f.life) {
            let mut p = Bit::new(Look::Smoke { heat: 0.0 }, f.at + Vec3::Z * f.tall * 0.7, Vec3::new(bits.within(0.5, 2.5), bits.within(-0.6, 0.6), bits.within(3.0, 5.5)), bits.within(1.6, 2.8), (0.9, 3.4), Vec3::new(0.10, 0.085, 0.12));
            p.alpha = 0.55;
            bits.add(p);
        }
        if bits.roll() < dt * 3.0 * hot {
            let mut p = Bit::new(Look::Spark, f.at + Vec3::Z * f.tall * 0.6, Vec3::new(bits.within(-3.0, 4.0), bits.within(-3.0, 3.0), bits.within(5.0, 12.0)), bits.within(0.7, 1.5), (0.16, 0.05), Vec3::new(1.8, 0.7, 0.15));
            p.drag = 0.8;
            bits.add(p);
        }
    }
    fires.retain(|f| return f.age < f.life);
    if fires.len() > 160 {
        let n = fires.len() - 160;
        fires.drain(..n);
    }
    bits.fires = fires;

    // Planes of both sides that will not take much more throw sparks from their torn skin.
    let ours = planes.iter().filter(|(p, _)| return p.flying()).map(|(p, b)| return (b.pos, p.air.vel, p.turn(), t::PLANE_SIZE, p.hull / full_hull(p.kind, &up)));
    let theirs = foes.iter().filter(|(f, _)| return f.kind.flies() && f.kind != FoeKind::Seeker).map(|(f, b)| return (b.pos, f.vel, Quat::from_rotation_z(f.yaw), f.stats().size, f.hull / f.stats().hull));
    let torn: Vec<_> = ours.chain(theirs).filter(|x| return x.4 < 0.28 && x.4 > 0.0).collect();
    for (at, vel, turn, size, left) in torn {
        if (-40.0..170.0).contains(&(at.y - scroll.y)) && bits.roll() < dt * (5.0 + 45.0 * (0.28 - left)) {
            let from = at + turn * Vec3::new(bits.within(-0.75, 0.75), bits.within(-0.4, 0.3), 0.06) * size;
            for _ in 0..3 {
                let v = vel * 0.55 + Vec3::new(bits.within(-9.0, 9.0), bits.within(-22.0, -4.0), bits.within(-2.0, 11.0));
                let mut p = Bit::new(Look::Spark, from, v, bits.within(0.20, 0.55), (0.24, 0.05), Vec3::new(1.9, 0.85, 0.22));
                p.drag = 1.2;
                bits.add(p);
            }
        }
    }

    // Fire on the ground.
    for f in &blaze.list {
        if !(-40.0..210.0).contains(&(f.at.y - scroll.y)) {
            continue;
        }
        let (high, big) = (f.high(), if f.trees { 1.35 } else { 1.0 });
        if bits.roll() < dt * 0.9 * high {
            let mut p = Bit::new(Look::Smoke { heat: 0.0 }, f.at + Vec3::Z * 4.0 * big, Vec3::new(bits.within(1.0, 3.0), bits.within(-0.5, 0.5), bits.within(5.0, 8.0)), bits.within(1.6, 2.8), (1.6 * big, 5.0 * big), Vec3::new(0.075, 0.062, 0.085));
            p.alpha = 0.5;
            bits.add(p);
        }
        if bits.roll() < dt * 1.2 * high {
            let mut p = Bit::new(Look::Spark, f.at + Vec3::Z * 2.0, Vec3::new(bits.within(-3.0, 5.0), bits.within(-3.0, 3.0), bits.within(8.0, 17.0)), bits.within(0.6, 1.3), (0.17, 0.05), Vec3::new(1.9, 0.8, 0.18));
            p.drag = 0.8;
            bits.add(p);
        }
    }
    // Buildings on fire.
    for (i, s) in sites.list.iter().enumerate() {
        let at = terrain.sites[i];
        if !s.burns.on() || !(-40.0..230.0).contains(&(at.pos.y - scroll.y)) {
            continue;
        }
        if bits.roll() < dt * 9.0 {
            let p = at.pos.extend(at.base + at.tall * bits.within(0.3, 1.0)) + bits.way() * at.r * 0.8;
            let v = Vec3::new(bits.within(-3.0, 5.0), bits.within(-3.0, 1.0), bits.within(8.0, 17.0));
            let mut bit = Bit::new(Look::Spark, p, v, bits.within(0.6, 1.3), (0.2, 0.05), Vec3::new(1.9, 0.8, 0.18));
            bit.drag = 0.8;
            bits.add(bit);
        }
        if bits.roll() < dt * 4.0 {
            let mut p = Bit::new(Look::Smoke { heat: 0.0 }, at.pos.extend(at.base + at.tall * 0.8), Vec3::new(bits.within(1.0, 3.0), 0.0, bits.within(6.0, 9.0)), bits.within(1.8, 3.0), (2.4, 7.5), Vec3::new(0.07, 0.058, 0.08));
            p.alpha = 0.55;
            bits.add(p);
        }
    }

    // Factories at work: smoke from the chimneys, sparks where a tower grows.
    for (i, s) in sites.list.iter().enumerate() {
        let at = terrain.sites[i];
        if !at.kind.factory() || !sites.standing(i) || !(-60.0..230.0).contains(&(at.pos.y - scroll.y)) {
            continue;
        }
        let on_site = |x: f32, y: f32, z: f32| {
            let (sn, cs) = at.rot.sin_cos();
            return (at.pos + Vec2::new(x * cs - y * sn, x * sn + y * cs) * at.r).extend(at.base + at.tall * z)
        };
        match at.kind {
            Built::TankWorks => {
                for (x, z) in [(-0.62, 1.0), (0.50, 0.88)] {
                    if bits.roll() < dt * 5.0 {
                        let mut b = Bit::new(Look::Smoke { heat: 0.0 }, on_site(x, 0.60, z), Vec3::new(bits.within(1.0, 3.0), bits.within(-0.4, 0.4), bits.within(5.0, 7.5)), bits.within(2.2, 3.4), (1.2, bits.within(4.5, 6.5)), Vec3::new(0.16, 0.12, 0.19));
                        b.alpha = 0.6;
                        bits.add(b);
                    }
                }
            }
            Built::Yard | Built::Shipyard => {
                if bits.roll() < dt * 7.0 {
                    let (x, y) = if at.kind == Built::Yard { (bits.within(-0.25, 0.25), bits.within(-0.25, 0.25)) } else { (bits.within(-0.3, 0.3), bits.within(-0.6, 0.6)) };
                    let from = on_site(x, y, if at.kind == Built::Yard { 0.62 } else { 0.42 });
                    for _ in 0..3 {
                        let v = Vec3::new(bits.within(-5.0, 5.0), bits.within(-6.0, 2.0), bits.within(3.0, 9.0));
                        let mut p = Bit::new(Look::Spark, from, v, bits.within(0.25, 0.5), (0.24, 0.05), Vec3::new(2.0, 1.2, 0.45));
                        p.fall = 26.0;
                        bits.add(p);
                    }
                }
            }
            _ => {}
        }
        let _ = s;
    }

    harm::smoke(&mut *bits, &terrain, &sites, scroll.y, dt);
    // Ruins smoke for the rest of the game.
    for (i, s) in sites.list.iter().enumerate() {
        let at = terrain.sites[i];
        if s.fall.is_none_or(|f| return f < 1.0) || !(-30.0..210.0).contains(&(at.pos.y - scroll.y)) || bits.roll() > dt * (1.6 + 3.0 * s.heat) {
            continue;
        }
        let r = at.r * 0.45;
        let p = at.pos.extend(at.base + 3.0) + Vec3::new(bits.within(-r, r), bits.within(-r, r), 0.0);
        let mut b = Bit::new(Look::Smoke { heat: 0.0 }, p, Vec3::new(bits.within(1.5, 3.5), bits.within(-0.5, 0.5), bits.within(4.5, 7.0)), bits.within(3.0, 4.6), (bits.within(1.6, 2.6), bits.within(6.0, 8.5)), Vec3::new(0.085, 0.07, 0.10));
        b.alpha = 0.42;
        bits.add(b);
    }

    let mut list = std::mem::take(&mut bits.list);
    for b in &mut list {
        b.age += dt;
        if b.age < 0.0 {
            continue;
        }
        if b.look == Look::Coin
            && b.age > 0.55
            && let Some(h) = home
        {
            // Fly home, faster and faster.
            let d = h - b.pos;
            let v = d.normalize_or_zero() * (60.0 + 190.0 * (b.age - 0.55)) + Vec3::Y * scroll.speed;
            b.vel = b.vel.lerp(v, 1.0 - (-dt * 9.0).exp());
            if d.length() < 7.0 {
                b.age = b.life + 1.0;
                bits.add(Bit::new(Look::Glow { core: 0.4 }, h + bits_off(b.seed), Vec3::Y * scroll.speed, 0.22, (2.4, 0.8), GOLD * 1.3));
                continue;
            }
            // Never give up before it gets there.
            if b.age > b.life - 0.1 {
                b.life = b.age + 0.2;
            }
        } else {
            b.vel.z -= b.fall * dt;
        }
        b.vel *= (-b.drag * dt).exp();
        b.pos += b.vel * dt;
        b.turn += b.spin * dt;
        if b.bounce {
            let g = terrain.surface(b.pos.truncate());
            if b.pos.z < g + b.size.0 * 0.4 {
                if g <= WATER {
                    b.age = b.life;
                }
                b.pos.z = g + b.size.0 * 0.4;
                b.vel = Vec3::new(b.vel.x * 0.5, b.vel.y * 0.5, b.vel.z.abs() * 0.34);
                b.spin *= 0.5;
            }
        }
    }
    list.retain(|b| return b.age < b.life);
    list.append(&mut bits.list);
    bits.list = list;
    for f in &mut bits.flashes {
        f.age += dt;
    }
    bits.flashes.retain(|f| return f.age < f.life);
    for a in &mut bits.arcs {
        a.age += dt;
    }
    bits.arcs.retain(|a| return a.age < 0.11);
    for b in &mut bits.beams {
        b.age += dt;
    }
    bits.beams.retain(|b| return b.age < BEAM_TIME);
}
/// What:
///     `bits_off` returns the small steady offset a coin's glow gets from its seed:
///     a couple of units sideways from the plane's centre.
/// Why:
///     Every coin that reaches the plane sparks at a slightly different place,
///     so a burst of coins does not look like one dot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bitsOff(s: number): Vec3 {
///   return [Math.sin(s * 9) * 2, Math.cos(s * 5) * 2, 0.5];
/// }
/// ```
fn bits_off(s: f32) -> Vec3 {
    return Vec3::new((s * 9.0).sin() * 2.0, (s * 5.0).cos() * 2.0, 0.5)
}

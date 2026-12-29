//! Turns the state of the game into this frame's picture:
//! planes,
//! machines,
//! shots,
//! smoke,
//! light and shadows.
//! Reads the rules,
//! never changes them.
use crate::game::blaze::Blaze;
use crate::game::foes::{Foe, FoeKind, gun_height};
use crate::game::arms::Stance;
use crate::game::sights::{between, limit, way_of};
use crate::input::Pointer;
use crate::game::planes::{GONE_TIME, Gone, Kind, Plane, Status, full_hull, leak};
use crate::game::sites::Sites;
use crate::game::weapons::{Gun, Shot, Sort, bomb_spot, bomb_start, flame_size};
use crate::game::wrecks::{What, Wreck};
use crate::game::*;
use crate::render::{BuildingLook, BuildingState, CasterU, FrameLook, Fired, LightU, MAX_CASTERS, MAX_LIGHTS, Pic, Sprites, View, led, neon_hue};
use crate::tuning as t;
use crate::world::buildings::Kind as Built;
use crate::world::terrain::{Terrain, WATER};
use bevy::prelude::*;

mod arms;
mod harm;

const GOLD: Vec3 = Vec3::new(1.0, 0.62, 0.16);
/// Enemy fire.
/// Measured against the whole valley,
/// this red differs most from green,
/// purple,
/// water,
/// burnt ground and explosions,
/// and yours never uses it.
const RED: Vec3 = Vec3::new(1.55, 0.025, 0.012);
/// The same red as light.
const REDDISH: Vec3 = Vec3::new(1.0, 0.09, 0.05);
const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.10);
/// The light of a fire on what is around it.
const EMBER: Vec3 = Vec3::new(1.05, 0.33, 0.07);
/// What fire leaves in the air.
const SOOT: Vec3 = Vec3::new(0.10, 0.065, 0.075);
/// Colour of a flame for each step of "Hotter flame":
/// orange,
/// yellow,
/// white,
/// blue.
const HUES: [f32; 4] = [0.0, 0.30, 0.55, 0.92];
const LIME: Vec3 = Vec3::new(0.55, 1.0, 0.20);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Look {
    Smoke { heat: f32 },
    /// Fire out of a flamethrower.
    Flame { heat: f32, hue: f32 },
    Glow { core: f32 },
    Halo,
    Spark,
    Ring { thick: f32, flat: Quat },
    Rock,
    /// Flies out,
    /// then home to your plane.
    Coin,
}
#[derive(Clone, Copy, Debug)]
struct Bit {
    look: Look,
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    size: (f32, f32),
    col: Vec3,
    alpha: f32,
    spin: f32,
    turn: f32,
    seed: f32,
    drag: f32,
    fall: f32,
    bounce: bool,
}
impl Bit {
    fn new(look: Look, pos: Vec3, vel: Vec3, life: f32, size: (f32, f32), col: Vec3) -> Self {
        Bit { look, pos, vel, age: 0.0, life, size, col, alpha: 1.0, spin: 0.0, turn: 0.0, seed: 0.0, drag: 0.0, fall: 0.0, bounce: false }
    }
}
struct Flash {
    pos: Vec3,
    col: Vec3,
    reach: f32,
    age: f32,
    life: f32,
}
struct Arc {
    points: Vec<Vec3>,
    level: [usize; 3],
    foe: bool,
    age: f32,
}
/// A prism's beam,
/// for a moment after it burned.
struct Beam {
    from: Vec3,
    to: Vec3,
    age: f32,
}
const BEAM_TIME: f32 = 0.42;
/// A tree that burns for a while,
/// then smokes.
struct Fire {
    at: Vec3,
    tall: f32,
    age: f32,
    life: f32,
}
struct Ruin {
    site: usize,
    age: f32,
}

/// Smoke,
/// sparks and everything else that is only for the eye.
#[derive(Resource, Default)]
pub struct Bits {
    list: Vec<Bit>,
    flashes: Vec<Flash>,
    arcs: Vec<Arc>,
    beams: Vec<Beam>,
    ruins: Vec<Ruin>,
    fires: Vec<Fire>,
    trails: Vec<(Entity, Vec<(Vec3, Vec3, f32)>)>,
    seed: u32,
    pub shake: f32,
    pub hurt: f32,
    pub white: f32,
    /// 0 clear,
    /// 1 dark.
    pub dark: f32,
    swell: f32,
    /// How far the viewpoint is behind the plane you fly.
    back: f32,
    /// Extra seconds for things that move with the clock.
    pub clock: f32,
}
impl Bits {
    fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    /// A share between 0 and 1 that goes with the next roll.
    fn seed_share(&self) -> f32 {
        (self.seed >> 9 & 1023) as f32 / 1023.0
    }
    fn within(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn way(&mut self) -> Vec3 {
        let a = self.roll() * std::f32::consts::TAU;
        let z = self.roll() * 2.0 - 1.0;
        let r = (1.0 - z * z).sqrt();
        Vec3::new(a.cos() * r, a.sin() * r, z)
    }
    fn add(&mut self, mut b: Bit) {
        b.seed = self.roll() * 40.0;
        b.turn = self.roll() * std::f32::consts::TAU;
        if b.spin == 0.0 {
            b.spin = self.within(-0.9, 0.9);
        }
        if self.list.len() < 3500 {
            self.list.push(b);
        }
    }
    fn flash(&mut self, pos: Vec3, col: Vec3, reach: f32, life: f32) {
        self.flashes.push(Flash { pos, col, reach, age: 0.0, life });
    }
    pub fn clear(&mut self) {
        self.list.clear();
        self.flashes.clear();
        self.arcs.clear();
        self.beams.clear();
        self.ruins.clear();
        self.fires.clear();
        self.trails.clear();
    }

    /// Fire,
    /// smoke,
    /// sparks and a wave of light,
    /// all carried along by the movement `vel`.
    pub fn boom(&mut self, at: Vec3, size: f32, vel: Vec3) {
        self.shake = (self.shake + size * 0.030).min(1.3);
        self.flash(at + Vec3::Z * 2.0, Vec3::new(9.0, 3.6, 1.0), size * 5.0, 0.42);
        self.add(Bit::new(Look::Glow { core: 0.75 }, at, vel, 0.16, (size * 1.5, size * 2.5), Vec3::new(1.6, 0.9, 0.4)));
        self.add(Bit::new(Look::Halo, at, vel, 0.38, (size * 3.2, size * 4.0), Vec3::new(1.4, 0.5, 0.12)));
        self.add(Bit::new(Look::Ring { thick: 0.35, flat: Quat::IDENTITY }, at, Vec3::ZERO, 0.45, (size * 0.6, size * 3.0), Vec3::new(1.5, 0.8, 0.4)));
        let n = (7.0 + size * 0.9) as i32;
        for _ in 0..n {
            let d = self.way() * Vec3::new(1.0, 1.0, 0.7) + Vec3::Z * 0.35;
            let v = d * self.within(0.5, 1.7) * size + vel * self.within(0.7, 1.1);
            let s = self.within(0.36, 0.66) * size;
            let mut b = Bit::new(Look::Smoke { heat: 1.15 }, at + d * size * 0.32, v, self.within(0.7, 1.5), (s * 0.7, s * 1.7), Vec3::new(0.115, 0.085, 0.125));
            b.drag = 2.6;
            b.fall = -5.0;
            self.add(b);
        }
        for _ in 0..n {
            let v = (self.way() + Vec3::Z * 0.5) * self.within(2.2, 5.5) * size.max(5.0) + vel;
            let mut b = Bit::new(Look::Spark, at, v, self.within(0.35, 0.9), (0.42, 0.12), Vec3::new(1.6, 0.75, 0.22));
            b.drag = 1.4;
            b.fall = 34.0;
            self.add(b);
        }
    }
    fn rocks(&mut self, at: Vec3, spread: f32, n: i32, speed: f32, size: f32, col: Vec3, vel: Vec3) {
        for _ in 0..n {
            let d = self.way();
            let v = (d * Vec3::new(1.0, 1.0, 0.4) + Vec3::Z * self.within(0.3, 1.1)) * self.within(0.4, 1.0) * speed + vel * self.within(0.6, 1.1);
            let s = self.within(0.4, 1.0) * size;
            let mut b = Bit::new(Look::Rock, at + d * spread, v, self.within(1.3, 2.6), (s, s), col);
            b.fall = 46.0;
            b.bounce = true;
            b.spin = self.within(-6.0, 6.0);
            self.add(b);
        }
    }
}

pub struct ShowPlugin;
impl Plugin for ShowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bits>().init_resource::<BuildingLook>().add_systems(PostUpdate, (camera, receive, drift, draw).chain().before(crate::render::sprites::send).before(crate::render::compose));
    }
}

fn camera(mut view: ResMut<View>, scroll: Res<Scroll>, planes: Query<(&Plane, &Body)>, fixed: Res<Time<Fixed>>, time: Res<Time>, mode: Res<State<Mode>>, mut bits: ResMut<Bits>) {
    let dt = time.delta_secs();
    let k = fixed.overstep_fraction();
    let y = scroll.prev + (scroll.y - scroll.prev) * k;
    // The planes pull ahead a little as they speed up.
    let want = scroll.speed * 0.10;
    bits.swell += (want - bits.swell) * (1.0 - (-dt * 2.2).exp());
    // Slide forward a little over a climbing plane, so it stays off the top of the screen.
    if let Some((_, b)) = planes.iter().find(|(p, _)| p.lead && p.status != Status::Lost) {
        let want = t::behind(b.prev.z + (b.pos.z - b.prev.z) * k);
        let lag = if bits.back == 0.0 || (want - bits.back).abs() < 0.6 { 1.0 } else { 1.0 - (-dt * 5.0).exp() };
        bits.back += (want - bits.back) * lag;
    }
    let live = !matches!(mode.get(), Mode::Paused);
    if live {
        bits.clock += dt;
        bits.shake = (bits.shake - dt * 1.9).max(0.0);
        bits.hurt = (bits.hurt - dt * 1.5).max(0.0);
        bits.white = (bits.white - dt * 3.0).max(0.0);
    }
    let y = if *mode.get() == Mode::Title { t::TITLE_FROM + (bits.clock * 9.0) % t::TITLE_LONG } else { y - bits.back - bits.swell };
    let aspect = view.aspect;
    *view = View::at(y, aspect);
    let s = bits.shake * bits.shake * 1.5;
    let c = bits.clock;
    view.pos += Vec3::new((c * 47.0).sin() * s, 0.0, (c * 39.0).cos() * s);
}

/// Turn messages from the rules into things to see.
fn receive(mut msgs: MessageReader<Fx>, mut bits: ResMut<Bits>, terrain: Res<Terrain>) {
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
                    let at = *at + b.way() * *size * 0.4;
                    let p = Bit::new(Look::Flame { heat: 1.25, hue: HUES[*hot as usize] }, at, v, b.within(0.18, 0.36), (s, s * 1.5), SOOT);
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

/// Move everything that is only for the eye.
fn drift(time: Res<Time>, mode: Res<State<Mode>>, terrain: Res<Terrain>, up: Res<Upgrades>, mut bits: ResMut<Bits>, planes: Query<(&Plane, &Body)>, foes: Query<(&Foe, &Body), Without<Plane>>, scroll: Res<Scroll>, sites: Res<Sites>, blaze: Res<Blaze>) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    if *mode.get() == Mode::Paused {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let home = planes.iter().find(|(p, _)| p.lead && p.status != Status::Lost).map(|(_, b)| b.pos);
    let bits = &mut *bits;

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
    ruins.retain(|r| r.age < t::FALL_TIME);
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
    fires.retain(|f| f.age < f.life);
    if fires.len() > 160 {
        let n = fires.len() - 160;
        fires.drain(..n);
    }
    bits.fires = fires;

    // Planes of both sides that will not take much more throw sparks from their torn skin.
    let ours = planes.iter().filter(|(p, _)| p.flying()).map(|(p, b)| (b.pos, p.air.vel, p.turn(), t::PLANE_SIZE, p.hull / full_hull(p.kind, &up)));
    let theirs = foes.iter().filter(|(f, _)| f.kind.flies() && f.kind != FoeKind::Seeker).map(|(f, b)| (b.pos, f.vel, Quat::from_rotation_z(f.yaw), f.stats().size, f.hull / f.stats().hull));
    let torn: Vec<_> = ours.chain(theirs).filter(|x| x.4 < 0.28 && x.4 > 0.0).collect();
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
            let mut p = Bit::new(Look::Spark, p, v, bits.within(0.6, 1.3), (0.2, 0.05), Vec3::new(1.9, 0.8, 0.18));
            p.drag = 0.8;
            bits.add(p);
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
        let up = |x: f32, y: f32, z: f32| {
            let (sn, cs) = at.rot.sin_cos();
            (at.pos + Vec2::new(x * cs - y * sn, x * sn + y * cs) * at.r).extend(at.base + at.tall * z)
        };
        match at.kind {
            Built::TankWorks => {
                for (x, z) in [(-0.62, 1.0), (0.50, 0.88)] {
                    if bits.roll() < dt * 5.0 {
                        let mut b = Bit::new(Look::Smoke { heat: 0.0 }, up(x, 0.60, z), Vec3::new(bits.within(1.0, 3.0), bits.within(-0.4, 0.4), bits.within(5.0, 7.5)), bits.within(2.2, 3.4), (1.2, bits.within(4.5, 6.5)), Vec3::new(0.16, 0.12, 0.19));
                        b.alpha = 0.6;
                        bits.add(b);
                    }
                }
            }
            Built::Yard | Built::Shipyard => {
                if bits.roll() < dt * 7.0 {
                    let (x, y) = if at.kind == Built::Yard { (bits.within(-0.25, 0.25), bits.within(-0.25, 0.25)) } else { (bits.within(-0.3, 0.3), bits.within(-0.6, 0.6)) };
                    let from = up(x, y, if at.kind == Built::Yard { 0.62 } else { 0.42 });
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

    harm::smoke(bits, &terrain, &sites, scroll.y, dt);
    // Ruins smoke for the rest of the game.
    for (i, s) in sites.list.iter().enumerate() {
        let at = terrain.sites[i];
        if s.fall.is_none_or(|f| f < 1.0) || !(-30.0..210.0).contains(&(at.pos.y - scroll.y)) || bits.roll() > dt * (1.6 + 3.0 * s.heat) {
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
    list.retain(|b| b.age < b.life);
    list.append(&mut bits.list);
    bits.list = list;
    for f in &mut bits.flashes {
        f.age += dt;
    }
    bits.flashes.retain(|f| f.age < f.life);
    for a in &mut bits.arcs {
        a.age += dt;
    }
    bits.arcs.retain(|a| a.age < 0.11);
    for b in &mut bits.beams {
        b.age += dt;
    }
    bits.beams.retain(|b| b.age < BEAM_TIME);
}
fn bits_off(s: f32) -> Vec3 {
    Vec3::new((s * 9.0).sin() * 2.0, (s * 5.0).cos() * 2.0, 0.5)
}

pub fn plane_pic(k: Kind) -> Pic {
    match k {
        Kind::Kestrel => Pic::Kestrel,
        Kind::Tempest => Pic::Tempest,
        Kind::Cinder => Pic::Cinder,
        Kind::Anvil => Pic::Anvil,
        Kind::Longbow => Pic::Longbow,
        Kind::Scythe => Pic::Scythe,
        Kind::Broadside => Pic::Broadside,
        Kind::Falcon => Pic::Falcon,
    }
}
/// The same plane drawn from every side,
/// for one that comes at you.
fn rival_pic(k: Kind) -> Pic {
    match k {
        // The enemy has no copy of these two.
        Kind::Kestrel | Kind::Anvil | Kind::Tempest => Pic::RivalTempest,
        Kind::Cinder => Pic::RivalCinder,
        Kind::Longbow => Pic::RivalLongbow,
        Kind::Scythe => Pic::RivalScythe,
        Kind::Broadside => Pic::RivalBroadside,
        Kind::Falcon => Pic::RivalFalcon,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut out: ResMut<Sprites>,
    mut look: ResMut<FrameLook>,
    mut blook: ResMut<BuildingLook>,
    mut bits: ResMut<Bits>,
    view: Res<View>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    mode: Res<State<Mode>>,
    (terrain, sites, goals, blaze): (Res<Terrain>, Res<Sites>, Res<Goals>, Res<Blaze>),
    scroll: Res<Scroll>,
    (up, pilot, pointer): (Res<Upgrades>, Res<Pilot>, Res<Pointer>),
    gone: Res<Gone>,
    planes: Query<(Entity, &Plane, &Body)>,
    foes: Query<(&Foe, &Body)>,
    shots: Query<(&Shot, &Body)>,
    wrecks: Query<(&Wreck, &Body)>,
) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    let k = if matches!(mode.get(), Mode::Fly) { fixed.overstep_fraction() } else { 1.0 };
    let now = bits.clock;
    let dt = time.delta_secs();
    let title = *mode.get() == Mode::Title;
    let live = *mode.get() == Mode::Fly;
    let mut casters: Vec<(f32, CasterU)> = Vec::new();
    // The day of a game runs with its own time, so it stands still whenever the game does.
    let seconds = if title { now } else { goals.seconds + (k - 1.0) / 60.0 };
    look.hours = crate::render::daylight::hours(seconds) as f64 + look.shift;
    let night = crate::render::daylight::light(look.hours.rem_euclid(24.0) as f32).night;
    let mut lamps = Lamps { night, list: Vec::new(), beams: Vec::new() };
    let cast = |casters: &mut Vec<(f32, CasterU)>, pic: Pic, pos: Vec3, r: f32, rot: Quat, dark: f32| {
        casters.push((pos.distance_squared(view.pos), CasterU { pos: pos.extend(r), rot: Vec4::from(rot), model: Vec4::new(pic as u32 as f32, dark, 0.0, 0.0) }));
    };

    // Planes.
    for (e, p, b) in &planes {
        if p.status == Status::Lost || title {
            continue;
        }
        let pos = b.prev.lerp(b.pos, k);
        let mut q = p.turn();
        let mut at = pos;
        if p.flying() {
            // A slow sway keeps a hovering plane alive.
            let s = if p.lead { 0.0 } else { 1.7 };
            at.z += (now * 1.9 + s).sin() * 0.28;
            q *= Quat::from_rotation_y((now * 1.3 + s).sin() * 0.025);
        }
        let blink = p.safe > 0.0 && live && (now * 11.0).sin() > 0.35 && !matches!(p.status, Status::Parked(_));
        let tint = if blink { Vec4::new(1.0, 1.0, 1.0, 0.55) } else { Vec4::ONE };
        let from = out.list.len();
        out.picture(plane_pic(p.kind), at, t::PLANE_SIZE, q, tint, p.flash * 0.7, 1.0);
        out.worn(from, 1.0 - p.hull / full_hull(p.kind, &up), p.gold, b.id);
        cast(&mut casters, plane_pic(p.kind), at, t::PLANE_SIZE, q, 0.80);
        // Engines.
        let v = p.air.vel;
        let dry = p.fuel <= 0.0;
        let power = if dry { 0.0 } else if p.flying() { (0.55 + v.y.max(0.0) / t::SPEED_MAX * 0.8 + v.z.max(0.0) * 0.012).max(0.3) } else { 0.18 };
        let flick = 0.88 + 0.12 * (now * 61.0 + e.index_u32() as f32).sin();
        let (ends, col) = arms::engines(p.kind);
        if p.kind == Kind::Scythe {
            let long = p.kind.arm().arc(&up).map_or(20.0, |a| a.1);
            arms::blade(&mut out, &mut lamps, &p.swing, if live { (k - 1.0) / 60.0 } else { 0.0 }, long, at, q, false, 0);
        }
        for end in ends.iter().filter(|_| !dry) {
            let a = at + q * (*end * t::PLANE_SIZE);
            let tail = a - q * Vec3::Y * (2.5 + 8.0 * power) * flick;
            out.streak(tail, a, 0.70 + 0.45 * power, col, 0.95, 0.0);
            out.halo(a, 3.3 + power * 2.0, col, 0.55 * flick);
        }
        if p.flying() && !dry {
            lamps.add(at + q * (ends[0] * t::PLANE_SIZE) - Vec3::Z * 1.0, col * 1.1, 24.0, 4.0);
        }
        if p.kind == Kind::Cinder && !dry {
            // Its pilot lights.
            for x in [-0.34, 0.34] {
                out.halo(at + q * (Vec3::new(x, 0.53, -0.02) * t::PLANE_SIZE), 1.1, FIRE * 1.2, 0.6 + 0.4 * (now * 37.0 + x * 20.0).sin());
            }
        }
        if p.burns.on() {
            ablaze(&mut out, &mut bits, &mut lamps, live, dt, at, t::PLANE_SIZE * 0.8, v, now);
        }
        // At night: a lamp in the nose, and a light on each wing.
        let on = lit(night, if p.lead { 0.05 } else { 0.18 });
        if on > 0.0 && p.flying() && !dry {
            lamps.beam(at + q * (Vec3::Y * t::PLANE_SIZE), q * Vec3::new(0.0, 0.945, -0.326), Vec3::new(2.3, 2.4, 2.75) * on, 200.0, 19.0);
        }
        for (side, col) in [(-1.0, Vec3::new(0.05, 1.05, 1.25)), (1.0, Vec3::new(1.30, 0.08, 0.90))] {
            let tip = at + q * (Vec3::new(0.95 * side, -0.18, 0.10) * t::PLANE_SIZE);
            if on > 0.0 {
                out.halo(tip, 2.0, col, 0.7 * on);
                lamps.add(tip + q * Vec3::new(side * 0.6, -1.5, 3.0), col * 0.75 * on, 13.0, 4.0);
                lamps.add(tip - Vec3::Z * 1.5, col * 0.45 * on, 21.0, 3.5);
            }
        }
        // Smoke when the hull is weak.
        let weak = 1.0 - p.hull / full_hull(p.kind, &up);
        if live && p.flying() && weak > 0.55 && bits.roll() < dt * 34.0 * weak {
            let mut s = Bit::new(Look::Smoke { heat: if weak > 0.75 { 0.55 } else { 0.0 } }, at + q * Vec3::new(1.6, -4.0, 0.5), v * 0.35 + Vec3::Z * 3.0, 0.9, (0.9, 2.9), Vec3::new(0.07, 0.06, 0.09));
            s.alpha = 0.8;
            bits.add(s);
        }
        // Fuel that runs out through the holes: a pale trail, thicker the worse the leak.
        let out_of = leak(p, &up);
        if live && p.flying() && !dry && out_of > 0.03 {
            let n = dt * (10.0 + 60.0 * out_of);
            let n = n as i32 + (bits.roll() < n.fract()) as i32;
            for _ in 0..n {
                let from = at + q * Vec3::new(-1.7 + bits.within(-0.3, 0.3), -1.5 + bits.within(-1.5, 1.5), -0.5);
                let big = 0.4 + 0.6 * out_of.min(1.3);
                let mut s = Bit::new(Look::Smoke { heat: 0.0 }, from, v * 0.12 - Vec3::Z * bits.within(1.5, 4.0), bits.within(0.7, 1.2), (big * 0.7, big * 2.6), Vec3::new(0.86, 0.74, 0.50));
                s.alpha = (0.28 + 0.4 * out_of).min(0.75);
                bits.add(s);
            }
        }
        // Wing tip trails in hard turns and climbs.
        let hard = ((p.bank.abs() / t::BANK.to_radians()).max(p.nose.abs() / t::NOSE.to_radians() * 0.9) - 0.45).max(0.0) * 1.8;
        let tips = (at + q * (Vec3::new(0.93, -0.20, 0.11) * t::PLANE_SIZE), at + q * (Vec3::new(-0.93, -0.20, 0.11) * t::PLANE_SIZE));
        let n = match bits.trails.iter().position(|x| x.0 == e) {
            Some(n) => n,
            None => {
                bits.trails.push((e, Vec::new()));
                bits.trails.len() - 1
            }
        };
        let trail = &mut bits.trails[n].1;
        if live && dt > 0.0 {
            trail.insert(0, (tips.0, tips.1, if p.flying() { hard.min(1.0) } else { 0.0 }));
            trail.truncate((0.34 / dt.max(0.008)) as usize + 2);
        }
        let len = trail.len() as f32;
        for (i, w) in trail.windows(2).enumerate() {
            let a = w[0].2.min(w[1].2) * (1.0 - i as f32 / len) * 0.36;
            if a > 0.02 {
                out.streak(w[1].0, w[0].0, 0.22, Vec3::new(0.8, 0.85, 1.0), a, 1.0);
                out.streak(w[1].1, w[0].1, 0.22, Vec3::new(0.8, 0.85, 1.0), a, 1.0);
            }
        }
    }
    bits.trails.retain(|(e, _)| planes.get(*e).is_ok_and(|(_, p, _)| p.status != Status::Lost));

    // Marks for aiming and height, only for the plane you fly.
    if let Some((_, p, b)) = planes.iter().find(|(_, p, _)| p.lead && p.flying())
        && live
    {
        let at = b.prev.lerp(b.pos, k);
        let below = terrain.surface(at.truncate());
        let room = at.z - below;
        let risk = 1.0 - ((room - 4.0) / 12.0).clamp(0.0, 1.0);
        let col = Vec3::new(0.35, 1.3, 1.1).lerp(Vec3::new(2.2, 0.35, 0.2), risk);
        out.mark(2, at.with_z(below + 0.5), 2.3 + room * 0.030, true, 0.0, col, 0.85, true);
        out.streak(at.with_z(below + 0.5), at - Vec3::Z * 1.5, 0.16, col, 0.30 + 0.35 * risk, 0.8);
        // Where shots arrive: they go where the guns point, and keep the movement of the plane.
        let v = p.air.vel;
        let arm = p.kind.arm();
        let cone = arm.cone(&up);
        let to = pilot.aim.map(way_of);
        let mid = arm.mid(&Stance { terrain: &terrain, at, vel: v, nose: Vec3::Y, to });
        let nose = to.map_or(mid, |a| limit(a, mid, cone));
        // How far the guns can turn: a broken line on the land, around everything they can reach.
        let rim = arm.reach(&up).1.min(150.0);
        let rim_of = |mid: Vec3| {
            let across = Vec3::Y.cross(Vec3::Z).lerp(mid.any_orthonormal_vector(), if mid.x.abs() > 0.9 { 1.0 } else { 0.0 });
            let across = (across - mid * across.dot(mid)).normalize_or(Vec3::X);
            (across, across.cross(mid))
        };
        let (across, over) = rim_of(mid);
        let edge = |i: usize| {
            let a = i as f32 / 60.0 * std::f32::consts::TAU;
            let (sn, cs) = cone.to_radians().sin_cos();
            let way = mid * cs + (across * a.cos() + over * a.sin()) * sn;
            let mut far = 8.0;
            while far < rim {
                let q = at + way * far;
                if terrain.surface(q.truncate()) >= q.z {
                    break;
                }
                far += 2.0;
            }
            (at + way * far.min(rim) + Vec3::Z * 0.6, far)
        };
        let ring: Vec<(Vec3, f32)> = (0..60).map(edge).collect();
        for i in (0..60).filter(|i| i % 3 != 2) {
            let (a, b) = (ring[i], ring[(i + 1) % 60]);
            if (a.1 - b.1).abs() < 16.0 {
                let r = view.project(a.0).1 * view.k * 0.0016;
                out.streak(a.0, b.0, r, Vec3::new(0.45, 1.25, 1.15), 0.42, 1.0);
            }
        }
        // The same size on the screen however far away it is.
        let sized = |q: Vec3| view.project(q).1 * view.k * 0.026;
        // The mouse itself, where the guns cannot follow it.
        if let Some(to) = pointer.at
            && between((to - at).normalize_or(Vec3::Y), mid) > cone
        {
            out.glow(to - view.fwd * 3.0, 1.5, Vec3::new(1.6, 0.75, 0.5), 0.8, 0.4);
        }
        if arm.sight(&up).is_none() {
            // Lightning has no place where it lands: show where it is pointed.
            let q = at + nose * rim;
            out.mark(0, q, sized(q), false, 0.0, Vec3::new(0.9, 1.2, 2.6), 1.0, true);
        }
        if let Some((fast, drop, range)) = arm.sight(&up) {
            let mut way = nose * fast + v;
            let (mut q, mut end, mut dots) = (at, None, Vec::new());
            let (mut far, mut time) = (0.0, 0.0);
            while if arm.drag() > 0.0 { time < range / fast } else { far < range } {
                let step = 1.0 / way.length().max(40.0);
                far += 1.0;
                time += step;
                way *= 1.0 - arm.drag() * step;
                way.z -= drop * step;
                q += way * step;
                if terrain.surface(q.truncate()) >= q.z {
                    end = Some(q);
                    break;
                }
                if far >= 16.0 && (far - 16.0) % 13.0 < 0.5 && far < 130.0 {
                    dots.push((q, far));
                }
                if far > 130.0 && end.is_none() && far < 131.5 {
                    dots.push((q, -1.0));
                }
            }
            let open = dots.iter().find(|d| d.1 < 0.0).map(|d| d.0);
            let mark = end.or(open).unwrap_or(q);
            let site = end.and_then(|q| terrain.site_at(q.truncate() + Vec2::Y * 0.8)).filter(|&i| sites.standing(i) && terrain.sites[i].kind != Built::Pad);
            let col = if site.is_some() { Vec3::new(2.0, 1.15, 0.30) } else { Vec3::new(0.45, 1.25, 1.15) };
            out.mark(0, mark - Vec3::Y * 0.8, sized(mark), false, 0.0, col * 1.4, 1.0, true);
            for (q, d) in dots.iter().filter(|d| d.1 > 0.0 && d.1 < far - 4.0) {
                out.glow(*q, 0.45 + d * 0.002, col * 0.7, 0.55, 0.0);
            }
        }
        // What you fly into if you do nothing.
        if v.y.abs() > 3.0 {
            let hit = (2..30).map(|i| at + v * (i as f32 * 0.04)).find(|q| terrain.surface(q.truncate()) >= q.z);
            let pad = hit.and_then(|q| terrain.site_at(q.truncate())).is_some_and(|i| terrain.sites[i].kind == Built::Pad);
            if let Some(q) = hit.filter(|_| !pad) {
                out.mark(0, q - Vec3::Y * 0.8, 3.4, false, 0.0, Vec3::new(2.6, 0.30, 0.18) * (0.75 + 0.45 * (now * 17.0).sin()), 1.0, true);
            }
        }
        // Where a bomb would fall.
        let spot = bomb_spot(&terrain, at - Vec3::Z * t::RACK, bomb_start(v), Vec2::ZERO);
        let ready = p.bomb_ready();
        out.mark(1, spot + Vec3::Z * 0.7, 4.2, true, now * 0.4, if ready { Vec3::new(2.0, 1.0, 0.25) } else { Vec3::new(0.6, 0.45, 0.5) }, if ready { 0.9 } else { 0.45 }, true);
    }

    // Machines.
    for (f, b) in &foes {
        let pos = b.prev.lerp(b.pos, k);
        let z = view.project(pos).1;
        if !(10.0..430.0).contains(&z) {
            continue;
        }
        let st = f.stats();
        let q = f.turn();
        // A gun glows brighter the closer it is to firing, and full on while it waits for a shot.
        let charge = ((f.loaded() - 0.55) / 0.45).max(0.0);
        let charge = charge * charge;
        // Enough to see that it was hit, never so much that you can't see what it is.
        let fl = f.flash * if matches!(f.kind, FoeKind::Rival(_)) { 0.42 } else { 0.62 };
        let hue = REDDISH * 1.1;
        // Lamps for the night: one that shows the machine itself, and headlights for what drives or sails.
        let on = lit(night, (b.id as f32 * 0.618).fract());
        if on > 0.0 {
            let own = led(0.62 + 0.30 * (b.id as f32 * 0.377).fract());
            let top = pos + Vec3::new(0.0, -st.size * 0.55, st.size * 0.80);
            if !matches!(f.kind, FoeKind::Mine | FoeKind::Seeker) {
                lamps.add(top, own.lerp(Vec3::splat(0.8), 0.35) * 0.75 * on, st.size * 1.7 + 5.0, 1.6);
            }
            match f.kind {
                FoeKind::Tank | FoeKind::Boat | FoeKind::Golem => {
                    let high = if f.kind == FoeKind::Golem { st.size * 0.35 } else { 2.4 };
                    let nose = pos + q * Vec3::new(0.0, st.size * 0.70, high);
                    lamps.spot(nose, q * Vec3::new(0.0, 0.97, -0.10 - high * 0.02), Vec3::new(1.15, 1.05, 1.40) * on, 62.0, 24.0, 1.7);
                    for side in [-1.0, 1.0] {
                        out.glow(nose + q * Vec3::X * side * st.size * 0.22, 0.9, Vec3::new(1.2, 1.15, 1.5), 0.9 * on, 0.4);
                    }
                }
                FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta | FoeKind::Rival(_) => lamps.add(pos - Vec3::Z * 3.0, own * 0.8 * on, 30.0, 1.2),
                _ => {}
            }
        }
        let harm = 1.0 - f.hull / st.hull;
        let from = out.list.len();
        match f.kind {
            FoeKind::Crystal { .. } => {
                out.stamped(f.number, Pic::Crystal, pos, st.size, q, Vec4::ONE, fl, 0.8 + charge * 1.6);
                // It loses its light as it breaks, but still shows when it is about to fire.
                out.halo(pos, 9.0 + charge * 6.0, hue, 0.30 * (1.0 - 0.8 * harm) + charge * 0.6);
                lamps.add(pos, hue * (1.0 - 0.6 * harm + charge * 2.0), 34.0, 2.5);
                cast(&mut casters, Pic::Crystal, pos, st.size, q, 0.5);
            }
            FoeKind::Tank => {
                out.stamped(f.number, Pic::Crawler, pos, st.size, q, Vec4::ONE, fl, 1.0);
                let gq = gun_turn(f.aim);
                out.stamped(f.number, Pic::Cannon, pos + q * gun_height(f), st.size * 0.70, gq, Vec4::ONE, fl, 1.0 + charge * 1.5);
                if charge > 0.0 {
                    out.halo(pos + q * gun_height(f) + f.aim * st.size * 0.65, 2.0 + charge * 2.6, hue, charge);
                }
                cast(&mut casters, Pic::Crawler, pos, st.size, q, 0.75);
            }
            FoeKind::Boat => {
                out.stamped(f.number, Pic::Gunboat, pos + Vec3::Z * 0.9, st.size, q, Vec4::ONE, fl, 1.0);
                let gq = gun_turn(f.aim);
                let seat = pos + q * Vec3::new(0.0, 3.0, 2.3);
                out.stamped(f.number, Pic::Cannon, seat, st.size * 0.32, gq, Vec4::ONE, fl, 1.0 + charge * 1.5);
                if charge > 0.0 {
                    out.halo(seat + f.aim * 3.0, 1.6 + charge * 2.4, hue, charge);
                }
                lamps.add(pos + Vec3::Z * 8.0, hue * 0.9, 26.0, 1.5);
                cast(&mut casters, Pic::Gunboat, pos + Vec3::Z * 0.9, st.size, q, 0.7);
                // A wake behind it.
                for i in 0..5 {
                    let d = 5.5 + i as f32 * 2.4;
                    let s = q * Vec3::Y;
                    out.ring((pos - s * d).with_z(WATER + 0.1), 1.6 + i as f32 * 0.75, Quat::IDENTITY, Vec3::new(0.30, 0.42, 0.52), 0.55 - i as f32 * 0.10, 0.4, i as f32 + now * 0.05);
                }
            }
            FoeKind::Prism { .. } => {
                let gq = gun_turn(f.aim);
                let heat = f.charge / t::BEAM_CHARGE;
                out.stamped(f.number, Pic::Prism, pos, st.size, gq, Vec4::ONE, fl, 0.9 + charge * 0.6 + heat * 2.2);
                let eye = pos + f.aim * st.size * 0.5;
                out.halo(eye, 5.0 + heat * 9.0, REDDISH, 0.30 * (1.0 - 0.6 * harm) + 0.25 * charge + heat * 0.6);
                lamps.add(pos, REDDISH * (0.8 - 0.5 * harm + heat * 4.0), 34.0, 2.5);
                cast(&mut casters, Pic::Prism, pos, st.size, gq, 0.6);
                if f.charge > 0.0 {
                    // The line it is about to burn, brighter and steadier as it fills.
                    let mut end = eye;
                    while eye.distance(end) < st.range * 1.15 && end.z > terrain.surface(end.truncate()) {
                        end += f.aim * 3.0;
                    }
                    let blink = if heat > 0.7 { 0.75 + 0.25 * (now * 60.0).sin() } else { 1.0 };
                    out.fired(Fired::Beam, eye, end, 0.16 + heat * 0.26, RED, (0.35 + heat * 0.65) * blink, heat * 0.42, 0.0);
                    // Light gathers at the eye.
                    for i in 0..6 {
                        let a = i as f32 * 1.047 + now * 3.0;
                        let r = (1.0 - (heat * 3.0 + i as f32 / 6.0).fract()) * 7.0;
                        let side = f.aim.any_orthonormal_vector();
                        let up = f.aim.cross(side);
                        out.glow(eye + (side * a.cos() + up * a.sin()) * r, 0.7, REDDISH * 1.4, heat, 0.4);
                    }
                }
            }
            FoeKind::Golem => {
                // It rocks from foot to foot as it walks.
                let walking = f.vel.length_squared() > 0.5;
                let step = (f.age * 5.2).sin();
                let q = if walking { q * Quat::from_rotation_y(step * 0.085) * Quat::from_rotation_z(step * 0.06) } else { q };
                let pos = pos + if walking { Vec3::Z * (f.age * 5.2).cos().abs() * 0.7 } else { Vec3::ZERO };
                out.stamped(f.number, Pic::Golem, pos, st.size, q, Vec4::ONE, fl, 0.9 + charge * 1.4);
                let pot = pos + q * Vec3::new(0.0, -0.02, 0.78) * st.size;
                out.halo(pot, 3.5 + charge * 5.0, FIRE, 0.35 + charge * 0.65);
                lamps.add(pot, FIRE * (1.0 + charge * 2.5), 32.0, 2.2);
                cast(&mut casters, Pic::Golem, pos, st.size, q, 0.75);
            }
            FoeKind::Manta => {
                // Its wings beat slowly.
                let q = q * Quat::from_rotation_x((now * 2.6 + pos.y * 0.01).sin() * 0.05);
                out.stamped(f.number, Pic::Manta, pos, st.size, q, Vec4::ONE, fl, 0.9 + charge * 0.8);
                cast(&mut casters, Pic::Manta, pos, st.size, q, 0.75);
                for side in [-1.0, 1.0] {
                    out.halo(pos + q * Vec3::new(side * 4.6, 2.4, -1.1), 1.8 + charge * 3.4, LIME, 0.35 + charge * 0.65);
                }
                lamps.add(pos, LIME * (0.6 + charge), 26.0, 1.2);
                height_cue(&mut out, &terrain, pos, LIME);
            }
            FoeKind::Seeker => {
                let gq = gun_turn(f.vel.normalize_or(-Vec3::Y));
                out.picture(Pic::Seeker, pos, st.size, gq, Vec4::ONE, fl, 1.4);
                let back = pos - f.vel.normalize_or(Vec3::Y) * st.size * 0.7;
                out.halo(pos, 5.4, LIME, 0.6);
                out.streak(back - f.vel * 0.11, back, 0.8, LIME * 1.2, 0.9, 0.0);
                lamps.add(pos, LIME * 1.6, 20.0, 1.9);
                if live && bits.roll() < dt * 34.0 {
                    let mut p = Bit::new(Look::Smoke { heat: 0.2 }, back, Vec3::Z * 1.5, 0.7, (0.6, 1.7), Vec3::new(0.10, 0.16, 0.09));
                    p.alpha = 0.6;
                    bits.add(p);
                }
                height_cue(&mut out, &terrain, pos, LIME);
            }
            FoeKind::Wraith | FoeKind::Scarab => {
                let scarab = f.kind == FoeKind::Scarab;
                let pic = if scarab { Pic::Scarab } else { Pic::Wraith };
                out.stamped(f.number, pic, pos, st.size, q, Vec4::ONE, fl, 1.0 + charge);
                cast(&mut casters, pic, pos, st.size, q, 0.7);
                let eye = pos + q * if scarab { Vec3::new(0.0, 5.0, 0.6) } else { Vec3::new(0.0, 2.9, 0.7) };
                let c = if scarab { FIRE } else { hue };
                out.halo(eye, 2.2 + charge * 4.0, c, 0.35 + charge * 0.65);
                if !scarab {
                    out.streak(pos + Vec3::Y * 13.0, pos + Vec3::Y * 4.5, 0.6, hue * 0.8, 0.55, 0.0);
                }
                height_cue(&mut out, &terrain, pos, c);
            }
            FoeKind::Rival(kind) => {
                let pic = rival_pic(kind);
                out.rival(f.number, pic, pos, st.size, q, Vec4::ONE, fl, 1.0 + charge);
                cast(&mut casters, pic, pos, st.size, q, 0.8);
                let tail = pos + q * Vec3::new(0.0, -0.9 * st.size, 0.0);
                out.streak(tail - q * Vec3::Y * 6.0, tail, 0.9, REDDISH * 1.2, 0.9, 0.0);
                // The weapon glows up just before it lets go.
                let hot = (f.charge / t::RIVAL_CHARGE).clamp(0.0, 1.0);
                if kind == Kind::Scythe {
                    arms::blade(&mut out, &mut lamps, &f.swing, if live { (k - 1.0) / 60.0 } else { 0.0 }, t::SWING_LONG[0], pos, q, true, f.number);
                }
                for m in arms::muzzles(kind) {
                    let at = pos + q * (*m * st.size);
                    out.halo(at, 1.8 + 6.5 * hot, REDDISH * 1.3, 0.35 + 0.65 * hot);
                    if hot > 0.0 {
                        out.glow(at, 0.8 + 1.8 * hot, REDDISH * 1.5, hot, 0.6);
                    }
                }
                lamps.add(pos + q * Vec3::Y * st.size, REDDISH * (0.7 + 2.2 * hot), 24.0 + 8.0 * hot, 1.6);
                height_cue(&mut out, &terrain, pos, hue);
            }
            FoeKind::Mine => {
                out.stamped(f.number, Pic::Mine, pos, st.size, q * Quat::from_rotation_x(0.35), Vec4::ONE, fl, 0.8 + 0.5 * (now * 4.0 + pos.x).sin());
                out.halo(pos, 7.0, hue, (0.28 + 0.14 * (now * 4.0 + pos.x).sin()) * (1.0 - 0.5 * harm));
                cast(&mut casters, Pic::Mine, pos, st.size, q, 0.7);
                height_cue(&mut out, &terrain, pos, hue);
            }
        }
        // Whatever was drawn for it shows what it has taken, of every kind.
        out.worn(from, harm, false, b.id);
        if f.burns.on() {
            ablaze(&mut out, &mut bits, &mut lamps, live, dt, pos, st.size, f.vel, now);
        }
        harm::machine(&mut out, &mut bits, &mut lamps, if live { dt } else { 0.0 }, f, pos, q, harm, now);
    }

    // What was shot down, still going.
    for (w, b) in &wrecks {
        let pos = b.prev.lerp(b.pos, k);
        let pic = match w.what {
            What::Plane(kind) => plane_pic(kind),
            What::Foe(FoeKind::Scarab) => Pic::Scarab,
            What::Foe(FoeKind::Manta) => Pic::Manta,
            What::Foe(FoeKind::Rival(kind)) => rival_pic(kind),
            What::Foe(_) => Pic::Wraith,
        };
        let burnt = Vec4::new(0.42, 0.34, 0.36, 1.0);
        let from = out.list.len();
        if matches!(w.what, What::Foe(FoeKind::Rival(_))) {
            out.rival(w.number, pic, pos, w.size, w.turn, burnt, 0.0, 0.4);
        } else {
            out.stamped(w.number, pic, pos, w.size, w.turn, burnt, 0.0, 0.4);
        }
        out.worn(from, 1.0, false, b.id);
        cast(&mut casters, pic, pos, w.size, w.turn, 0.7);
        out.halo(pos, w.size * 0.9, FIRE, 0.55 + 0.2 * (now * 31.0).sin());
        lamps.add(pos, FIRE * 2.0, w.size * 3.4, 2.4);
        if live {
            for _ in 0..(dt * 60.0 + bits.roll()) as i32 {
                let off = bits.way() * w.size * 0.35;
                let mut p = Bit::new(Look::Smoke { heat: 1.0 }, pos + off, w.vel * 0.45 + Vec3::Z * 4.0, bits.within(0.6, 1.3), (w.size * 0.22, w.size * 0.50), Vec3::new(0.07, 0.055, 0.075));
                p.drag = 1.2;
                bits.add(p);
            }
        }
    }

    // Shots.
    for (s, b) in &shots {
        let pos = b.prev.lerp(b.pos, k);
        let dir = s.vel.normalize_or(Vec3::Y);
        match s.sort {
            Sort::Bolt { done, keep, .. } => {
                // Heavy bullets are thicker and hotter. After a bounce they turn green.
                let heavy = (keep - t::BOLT_KEEP[0]) / (t::BOLT_KEEP[3] - t::BOLT_KEEP[0]);
                let col = if done > 0 { Vec3::new(0.35, 1.75, 0.95) } else { Vec3::new(1.7, 1.12, 0.20).lerp(Vec3::new(2.4, 1.25, 0.55), heavy) };
                let long = (s.vel.length() * 0.043).clamp(3.0, 9.0 + 3.0 * heavy);
                out.streak(pos - dir * long, pos, 0.44 + 0.34 * heavy, col, 1.0, 0.0);
                if heavy > 0.0 {
                    out.halo(pos - dir * long * 0.3, 1.3 + heavy * 0.7, col, 0.22);
                }
                lamps.add(pos, col * 0.64, 15.0, 1.0 - (pos.y - scroll.y) * 0.002);
            }
            Sort::Flame { .. } => {}
            Sort::Slug { .. } | Sort::Ball { .. } | Sort::Missile { .. } | Sort::Bomb { big: 1.., .. } => {
                arms::shot(&mut out, &mut bits, &mut lamps, &terrain, s, b.id, pos, pos.y - scroll.y, live, dt, now);
                if matches!(s.sort, Sort::Missile { .. } | Sort::Bomb { .. }) {
                    cast(&mut casters, Pic::Missile, pos, 2.8, gun_turn(dir), 0.7);
                }
            }
            Sort::Bomb { .. } => {
                out.picture(Pic::Mine, pos, 1.9, Quat::from_rotation_x(now * 9.0), Vec4::new(1.4, 1.2, 0.8, 1.0), 0.0, 1.4);
                out.halo(pos, 3.4, GOLD, 0.6);
                cast(&mut casters, Pic::Mine, pos, 2.2, Quat::IDENTITY, 0.75);
            }
            Sort::Shell { fuse, .. } => {
                // It swells and turns white just before it bursts.
                let soon = (1.0 - fuse / 0.45).clamp(0.0, 1.0);
                let r = 2.1 + soon * 1.1;
                out.fired(Fired::Burr, pos, pos, r, RED, 1.0, 0.36 + soon * 0.34, b.id as f32);
                shade(&mut out, &terrain, pos, r * 1.25);
                lamps.add(pos, REDDISH * (1.4 + soon * 4.0), 22.0, 2.2);
                if live && bits.roll() < dt * 26.0 {
                    let mut p = Bit::new(Look::Smoke { heat: 0.0 }, pos - dir * r, Vec3::ZERO, 0.7, (0.7, 1.9), Vec3::new(0.09, 0.07, 0.08));
                    p.alpha = 0.55;
                    bits.add(p);
                }
            }
            Sort::Foe { by } => {
                let (shape, r, long, heart) = match by {
                    Gun::Crystal => (Fired::Splinter, 1.25, 4.2, 0.40),
                    Gun::Tank => (Fired::Slug, 1.45, 1.6, 0.42),
                    Gun::Boat => (Fired::Hoop, 1.55, 0.0, 0.0),
                    Gun::Wraith => (Fired::Dart, 1.15, 6.0, 0.34),
                    Gun::Scarab => (Fired::Bead, 1.20, 0.0, 0.44),
                };
                out.fired(shape, pos - dir * long, pos, r, RED, 1.0, heart, 0.0);
                shade(&mut out, &terrain, pos, r * 1.25);
                lamps.add(pos, REDDISH * 0.9, 13.0, 1.8);
            }
        }
    }

    // Jets of flame: the puffs of a nozzle, one behind the other, with more of them drawn in between.
    let mut puffs: Vec<_> = shots.iter().filter_map(|(s, b)| if let Sort::Flame { age, hot, jet, .. } = s.sort { Some(((s.foe, s.lead, jet), b.id, b.prev.lerp(b.pos, k), age, hot)) } else { None }).collect();
    puffs.sort_unstable_by_key(|x| (x.0, x.1));
    for (i, p) in puffs.iter().enumerate() {
        let next = puffs.get(i + 1).filter(|n| n.0 == p.0 && n.3 < p.3 && p.3 - n.3 < 0.1 && n.2.distance(p.2) < 30.0);
        let hue = if p.0.0 { -1.0 } else { HUES[p.4 as usize] };
        let col = Vec3::new(1.9, 0.75, 0.16).lerp(Vec3::new(1.5, 1.35, 1.1), (hue * 2.0).clamp(0.0, 1.0)).lerp(Vec3::new(0.35, 0.85, 2.3), (hue * 2.0 - 1.0).max(0.0));
        let col = if p.0.0 { REDDISH * 1.4 } else { col };
        let n = next.map_or(1, |n| (n.2.distance(p.2) / (0.8 + flame_size(p.3) * 0.7)).ceil().clamp(1.0, 6.0) as i32);
        for j in 0..n {
            let u = j as f32 / n as f32;
            let (pos, age) = next.map_or((p.2, p.3), |n| (p.2.lerp(n.2, u), p.3 + (n.3 - p.3) * u));
            let f = ((age + (k - 1.0) / 60.0) / t::FLAME_LIFE).clamp(0.0, 1.0);
            let name = p.1 as f32 + u * 0.83;
            // It flutters more the farther it is from the nozzle.
            let wild = Vec3::new((name * 5.1 + now * 9.0).sin(), (name * 3.7 + now * 7.0).sin(), (name * 4.3 - now * 8.0).cos()) * f * 1.5;
            let r = flame_size(f * t::FLAME_LIFE) * (1.25 + 0.35 * (name * 2.9).sin());
            out.flame(pos + wild, r, SOOT, 1.0 - f * f * f, name * 2.4 + f * 1.5, (name * 7.31) % 40.0, 0.15 + f * 0.6, 1.18 - 0.80 * f, hue);
            if f < 0.40 {
                // Close to the nozzle it is one bright jet.
                let back = next.map_or(pos, |to| p.2.lerp(to.2, (u + 1.0 / n as f32).min(1.0)));
                out.streak(back, pos, 0.35 + f * 2.2, col, (1.0 - f / 0.40) * 0.8, 1.0);
            }
        }
        if p.1 % 3 == 0 {
            lamps.add(p.2, Vec3::new(col.x, col.y * 0.72, col.z) * 1.05 * (1.0 - 0.7 * p.3 / t::FLAME_LIFE), 30.0, 2.3);
        }
    }

    // Fire on the ground, and the light of it on the land around.
    for (i, f) in blaze.list.iter().enumerate() {
        if (-40.0..230.0).contains(&(f.at.y - scroll.y)) {
            let half = crate::game::blaze::CELL * 0.5;
            for n in 0..if f.trees { 3 } else { 2 } {
                let seed = f.at.x * 0.731 + f.at.y * 1.237 + n as f32 * 3.71;
                let (a, b) = ((seed * 1.7).sin(), (seed * 2.9).cos());
                let high = f.high() * if f.trees { 3.6 } else { 2.3 } * (0.75 + 0.25 * (seed * 5.3).sin()) * (0.86 + 0.14 * (now * 11.0 + seed * 9.0).sin());
                if high > 0.3 {
                    let q = f.at + Vec3::new(a * half, b * half, 0.0);
                    out.tongue(q.with_z(terrain.solid(q.truncate()).min(f.at.z + 5.0)), high, seed.rem_euclid(17.0), 0.95);
                }
            }
        }
        if i % 3 == 0 && (-40.0..210.0).contains(&(f.at.y - scroll.y)) {
            let flick = 0.8 + 0.2 * (now * 13.0 + f.at.x * 3.1 + f.at.y).sin();
            lamps.add(f.at + Vec3::Z * 3.0, EMBER * 1.15 * f.high() * flick, 25.0, 1.7);
        }
    }
    for (i, s) in sites.list.iter().enumerate().filter(|x| x.1.burns.on()) {
        let (at, k) = (terrain.sites[i], s.burns.left.min(1.0));
        if (-40.0..230.0).contains(&(at.pos.y - scroll.y)) {
            let flick = 0.8 + 0.2 * (now * 11.0 + i as f32).sin();
            // Flames climb the walls that you can see.
            for n in 0..11 {
                let seed = i as f32 * 1.37 + n as f32 * 2.399;
                let (across, up) = ((seed * 3.3).sin(), 0.06 + 0.80 * ((seed * 0.618).fract()));
                let grip = at.r * (1.0 - 0.35 * up);
                let from = if at.kind == Built::Wall { Quat::from_rotation_z(at.rot) * Vec3::new(across * at.r, -3.4, 0.0) } else { Vec3::new(across, -(1.0 - across * across).sqrt(), 0.0) * grip };
                let r = k * (1.9 + 1.5 * (seed * 4.1).sin().abs()) * (0.84 + 0.16 * (now * 12.0 + seed * 7.0).sin());
                out.tongue(at.pos.extend(at.base + at.tall * up) + from, r, seed.rem_euclid(17.0), 0.95 * k);
            }
            lamps.add((at.pos - Vec2::Y * at.r).extend(at.base + at.tall * 0.4), EMBER * 2.2 * k * flick, at.r * 3.0 + 14.0, 2.6);
        }
    }

    // Lightning, drawn anew each frame so it never stands still.
    let arcs = std::mem::take(&mut bits.arcs);
    for a in &arcs {
        let fade = 1.0 - a.age / 0.11;
        // More jumps show as more strands, a faster rhythm as whiter light, a longer reach as thicker bolts.
        let [jumps, fast, long] = a.level.map(|l| l as f32 / 3.0);
        let blue = if a.foe { Vec3::new(2.4, 0.16, 0.42) } else { Vec3::new(0.30, 0.75, 1.7).lerp(Vec3::new(1.25, 0.75, 2.3), fast) };
        for w in a.points.windows(2) {
            let d = w[1] - w[0];
            let n = ((d.length() / 6.0) as usize).clamp(3, 14);
            let side = d.normalize_or(Vec3::Y).any_orthonormal_vector();
            let up = d.normalize_or(Vec3::Y).cross(side);
            for strand in 0..2 + a.level[0].div_ceil(2) {
                let mut from = w[0];
                let amp = d.length() * 0.055 * [1.0, 1.5, 0.75, 1.15][strand];
                for i in 1..=n {
                    let f = i as f32 / n as f32;
                    let env = (f * std::f32::consts::PI).sin();
                    let (r1, r2) = (bits.within(-1.0, 1.0), bits.within(-1.0, 1.0));
                    let to = if i == n { w[1] } else { w[0] + d * f + (side * r1 + up * r2) * amp * (0.4 + env) };
                    let wide = if strand == 0 { 0.95 + 0.85 * long } else { [0.5, 0.42, 0.34][strand - 1] + 0.15 * long };
                    out.bolt(from, to, wide, blue, fade * if strand == 0 { 1.0 } else { 0.7 });
                    if strand == 0 && bits.roll() < 0.12 + 0.16 * jumps {
                        let v = to + bits.way() * 6.0 + d.normalize_or(Vec3::Y) * 3.0;
                        out.bolt(to, v, 0.35, blue, fade * 0.8);
                    }
                    from = to;
                }
            }
        }
    }
    bits.arcs = arcs;
    for b in &bits.beams {
        let k = 1.0 - b.age / BEAM_TIME;
        let wide = 0.5 + 2.4 * k * k;
        out.fired(Fired::Beam, b.from, b.to, wide, RED, k.sqrt(), 0.55, 0.0);
        out.halo(b.to, 9.0 * k, REDDISH, k);
        for i in 0..6 {
            lamps.add(b.from.lerp(b.to, i as f32 / 5.0), REDDISH * 4.0 * k, 26.0, 3.0);
        }
    }

    // Smoke and sparks.
    for b in &bits.list {
        if b.age < 0.0 {
            continue;
        }
        let f = b.age / b.life;
        let size = b.size.0 + (b.size.1 - b.size.0) * (1.0 - (1.0 - f) * (1.0 - f));
        match b.look {
            Look::Smoke { heat } => out.smoke(b.pos, size, b.col, b.alpha * (1.0 - f * f), b.turn, b.seed, f, heat * (1.0 - f * 1.7).max(0.0)),
            Look::Flame { heat, hue } => out.flame(b.pos, size, b.col, b.alpha * (1.0 - f * f), b.turn, b.seed, f, heat * (1.0 - f * 1.3).max(0.0), hue),
            Look::Glow { core } => out.glow(b.pos, size, b.col, b.alpha * (1.0 - f), core),
            Look::Halo => out.halo(b.pos, size, b.col, b.alpha * (1.0 - f) * (1.0 - f)),
            Look::Spark => out.streak(b.pos - b.vel * 0.035, b.pos, size.max(0.05), b.col, 1.0 - f * f, 0.0),
            Look::Ring { thick, flat } => out.ring(b.pos, size, flat, b.col, (1.0 - f) * (1.0 - f), thick, b.seed),
            Look::Rock => {
                let q = Quat::from_euler(EulerRot::XYZ, b.turn, b.turn * 0.7 + b.seed, b.seed);
                out.picture(Pic::Rock, b.pos, size, q, (b.col * 0.8).extend((4.0 * (1.0 - f)).min(1.0)), 0.0, 1.0 - f);
            }
            Look::Coin => {
                out.picture(Pic::Coin, b.pos, size, Quat::from_rotation_z(b.turn) * Quat::from_rotation_x(-0.5), Vec4::ONE, 0.0, 1.1);
                out.halo(b.pos, size * 1.7, GOLD, 0.35);
            }
        }
    }
    for f in &bits.flashes {
        let k = 1.0 - f.age / f.life;
        lamps.add(f.pos, f.col * k * k, f.reach, 5.0 + f.reach * 0.1);
    }

    // Arrows over pads that are still open.
    if live {
        for (i, s) in terrain.sites.iter().enumerate() {
            if s.kind == Built::Pad && !sites.list[i].mine {
                let at = s.pos.extend(s.base + s.tall + 13.0 + (now * 2.6).sin() * 1.6);
                out.mark(3, at, 4.0, false, std::f32::consts::PI, Vec3::new(1.9, 1.05, 0.28), 0.95, false);
            }
        }
    }

    // Embers glow in the ruins.
    blook.0.clear();
    for (i, s) in sites.list.iter().enumerate() {
        let ruin = if s.used { 1.0 - s.power } else { s.fall.map_or(0.0, |f| (f * 1.6).min(1.0)) };
        let at = terrain.sites[i];
        // The lights of the night go on one building after the other. Hard hits make them flicker.
        let seed = (i as f32 * 0.618).fract();
        let whole = 1.0 - harm::share(s, at.kind);
        let shaky = at.kind != Built::Pad && whole < 0.45 && ((now * 13.0 + i as f32).sin() + (now * 7.3).sin()) > 0.9;
        let neon = lit(night, 0.10 + 0.75 * seed) * (1.0 - ruin) * if at.kind == Built::Pad { if s.used { 0.0 } else { 1.0 } } else { s.power * s.built } * if shaky { 0.15 } else { 1.0 };
        blook.0.push(BuildingState { power: s.power, flash: s.flash, ruin, heat: s.heat, neon, harm: (1.0 - whole) * (1.0 - ruin) });
        let z = view.project(at.pos.extend(at.base)).1;
        if !(20.0..400.0).contains(&z) {
            continue;
        }
        if s.fall.is_none() {
            harm::fires(&mut out, &mut lamps, &terrain, i, 1.0 - whole, now);
        }
        if ruin > 0.5 && s.heat > 0.05 {
            lamps.add(at.pos.extend(at.base + 5.0), Vec3::new(1.5, 0.45, 0.10) * s.heat * (0.85 + 0.15 * (now * 9.0 + i as f32).sin()), at.r * 2.2, 0.8);
        }
        if neon <= 0.0 {
            continue;
        }
        let hue = neon_hue(at.kind as u32, i) + now * 0.03;
        match at.kind {
            Built::Pad => {
                let col = if s.mine { Vec3::new(0.85, 0.50, 0.14) } else { Vec3::new(1.00, 0.16, 0.44) };
                lamps.add(at.pos.extend(at.base + at.tall + 5.0), col * neon * (0.9 + 0.1 * (now * 2.4).sin()), at.r * 2.4 + 8.0, 1.6);
            }
            _ => {
                // Two colours, one on each side of the front.
                let r = at.r * if at.kind == Built::Wall { 0.9 } else { 1.05 };
                for (side, turn) in [(-1.0, 0.0), (1.0, 0.28)] {
                    let p = at.pos + Vec2::new(side * r, -r.min(16.0) * 0.8 - 2.0);
                    let z = (at.base + (at.tall * 0.35).min(11.0)).max(terrain.surface(p) + 5.0);
                    lamps.add(p.extend(z), led(hue + turn) * 0.62 * neon, at.r.min(16.0) * 1.7 + 14.0, 1.0);
                }
            }
        }
    }

    // Only so many lamps fit. The ones next in line to be left out are dimmed, so that none of them
    // goes on and off when their order changes.
    let mut lights = lamps.list;
    lights.retain_mut(|(w, l)| {
        let z = view.project(l.pos.truncate()).1;
        *w -= z * 0.004;
        z > 1.0
    });
    lights.sort_by(|a, b| b.0.total_cmp(&a.0));
    let cut = lights.get(MAX_LIGHTS).map_or(f32::MIN, |l| l.0);
    look.lights.clear();
    look.lights.extend(lights.iter().take(MAX_LIGHTS).map(|(w, l)| LightU { col: l.col * ((w - cut) * 4.0).min(1.0), ..*l }));
    look.beams = lamps.beams;
    casters.sort_by(|a, b| a.0.total_cmp(&b.0));
    look.casters.clear();
    look.casters.extend(casters.iter().take(MAX_CASTERS).map(|x| x.1));
    look.time = now;

    // Fade out after the last plane is lost, and in again at the pad.
    let want = if gone.wait > 0.0 && gone.wait < GONE_TIME * 0.32 { 1.0 } else { 0.0 };
    let rate = if want > bits.dark { 1.9 } else { 1.5 };
    bits.dark += (want - bits.dark).clamp(-rate * dt, rate * dt);
    look.finish.a = Vec4::new(bits.hurt, bits.dark, 0.0, bits.white * 0.8);
}

/// Lamps of this moment.
/// At night each one reaches farther and shows more.
struct Lamps {
    night: f32,
    /// How much each one matters,
    /// for when there are too many.
    list: Vec<(f32, LightU)>,
    beams: Vec<LightU>,
}
impl Lamps {
    fn add(&mut self, pos: Vec3, col: Vec3, reach: f32, weight: f32) {
        let (more, far) = (1.0 + 0.9 * self.night, 1.0 + 0.35 * self.night);
        self.list.push((weight, LightU { pos: pos.extend(reach * far), col: (col * more).extend(0.0), way: Vec4::ZERO }));
    }
    /// A cone of light,
    /// `half` degrees to each side.
    fn spot(&mut self, pos: Vec3, way: Vec3, col: Vec3, reach: f32, half: f32, weight: f32) {
        self.list.push((weight, LightU { pos: pos.extend(reach), col: col.extend(0.0), way: way.normalize_or(Vec3::Y).extend(half.to_radians().cos()) }));
    }
    /// The same,
    /// but whatever stands in it throws a shadow.
    /// Only for your own planes.
    fn beam(&mut self, pos: Vec3, way: Vec3, col: Vec3, reach: f32, half: f32) {
        self.beams.push(LightU { pos: pos.extend(reach), col: col.extend(0.0), way: way.normalize_or(Vec3::Y).extend(half.to_radians().cos()) });
    }
}
/// How bright a lamp burns that goes on when the night is this deep.
/// It flickers when it starts.
fn lit(night: f32, when: f32) -> f32 {
    let x = (night - 0.12 - when * 0.70) / 0.06;
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else if (x * 5.0 + when * 7.0).fract() < x {
        0.35 + 0.65 * x
    } else {
        0.0
    }
}

/// Flames all over a machine or a plane that burns.
#[allow(clippy::too_many_arguments)]
fn ablaze(out: &mut Sprites, bits: &mut Bits, lamps: &mut Lamps, live: bool, dt: f32, at: Vec3, size: f32, vel: Vec3, now: f32) {
    lamps.add(at, EMBER * 1.9 * (0.8 + 0.2 * (now * 17.0 + at.x).sin()), size * 3.4, 2.4);
    for n in 0..5 {
        let seed = n as f32 * 2.399 + size;
        let q = at + Vec3::new((seed * 1.9).sin() * 0.42, (seed * 2.7).cos() * 0.42, 0.10) * size;
        out.tongue(q, size * (0.24 + 0.12 * (seed * 3.1).sin().abs()) * (0.85 + 0.15 * (now * 13.0 + seed * 5.0).sin()), seed.rem_euclid(17.0), 0.95);
    }
    if !live {
        return;
    }
    if bits.roll() < dt * 14.0 {
        let from = at + bits.way() * size * 0.5;
        let s = size * bits.within(0.14, 0.24);
        let p = Bit::new(Look::Flame { heat: 1.2, hue: 0.0 }, from, vel * 0.5 + Vec3::Z * bits.within(5.0, 9.0), bits.within(0.3, 0.6), (s, s * 0.6), SOOT);
        bits.add(p);
    }
    if bits.roll() < dt * 7.0 {
        let mut p = Bit::new(Look::Smoke { heat: 0.2 }, at + Vec3::Z * size * 0.4, vel * 0.5 + Vec3::Z * 6.0, 1.2, (size * 0.2, size * 0.6), Vec3::new(0.07, 0.058, 0.08));
        p.alpha = 0.6;
        bits.add(p);
    }
}

/// Turn a gun picture so that its barrel points along `aim`.
fn gun_turn(aim: Vec3) -> Quat {
    let yaw = (-aim.x).atan2(aim.y);
    let rise = aim.z.clamp(-1.0, 1.0).asin();
    Quat::from_rotation_z(yaw) * Quat::from_rotation_x(rise)
}

/// The shade of a shot,
/// right below it:
/// close to the shot when it flies low,
/// far from it when high.
fn shade(out: &mut Sprites, terrain: &Terrain, at: Vec3, r: f32) {
    let g = terrain.surface(at.truncate());
    if at.z - g > 1.5 {
        out.shade(at.with_z(g + 0.35), r, 0.95);
    }
}

/// A faint line down to the land shows how high something flies.
fn height_cue(out: &mut Sprites, terrain: &Terrain, at: Vec3, col: Vec3) {
    let g = terrain.surface(at.truncate());
    if at.z - g > 5.0 {
        out.streak(at.with_z(g + 0.4), at - Vec3::Z * 3.0, 0.14, col, 0.32, 0.9);
        out.mark(2, at.with_z(g + 0.5), 2.0, true, 0.0, col, 0.45, false);
    }
}

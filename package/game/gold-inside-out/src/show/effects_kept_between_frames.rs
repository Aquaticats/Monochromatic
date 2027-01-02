//! What:
//!     The effects of a frame that the game keeps from one frame to the next:
//!     the colour constants every effect is made of,
//!     the shape of one bit,
//!     the records of a light flash,
//!     a lightning arc,
//!     a prism's beam,
//!     a burning tree and a falling ruin,
//!     and the `Bits` resource that holds them all.
//! Why:
//!     Smoke,
//!     sparks,
//!     rings and light last for seconds over many frames,
//!     so the message reader,
//!     the per-frame mover and the picture painter all share one list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The state every effect lives in, shared by the three files that read and move it.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     `Vec3` is a three-number vector,
///     `Quat` is a rotation,
///     `Entity` names one thing in the world,
///     and `Resource` marks a type the game keeps one value of.
/// Why:
///     The effects here are positions,
///     velocities,
///     colours,
///     rotations and the one global list,
///     so they need exactly those names and nothing else from Bevy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Vec3, Quat, Entity } from '@bevy/prelude';
/// ```
use bevy::prelude::*;

/// What:
///     `GOLD` is the colour of a coin or a captured building:
///     a warm yellow three times brighter than an ordinary colour,
///     in the game's linear light scale where each share of red,
///     green and blue may pass one.
/// Why:
///     Coins and the lamps of a captured site share one gold,
///     so the player reads both as the same reward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOLD = [1.0, 0.62, 0.16];
/// ```
pub(super) const GOLD: Vec3 = Vec3::new(1.0, 0.62, 0.16);
/// Enemy fire.
/// Measured against the whole valley,
/// this red differs most from green,
/// purple,
/// water,
/// burnt ground and explosions,
/// and yours never uses it.
pub(super) const RED: Vec3 = Vec3::new(1.55, 0.025, 0.012);
/// The same red as light.
pub(super) const REDDISH: Vec3 = Vec3::new(1.0, 0.09, 0.05);
/// What:
///     `FIRE` is the orange of a burning flame and of any small fire light.
/// Why:
///     The wreck of a machine,
///     a golem's pot and the rings of a burst use this one orange,
///     so a fire looks the same wherever it burns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRE = [1.0, 0.42, 0.10];
/// ```
pub(super) const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.10);
/// The light of a fire on what is around it.
pub(super) const EMBER: Vec3 = Vec3::new(1.05, 0.33, 0.07);
/// What fire leaves in the air.
pub(super) const SOOT: Vec3 = Vec3::new(0.10, 0.065, 0.075);
/// Colour of a flame for each step of "Hotter flame":
/// orange,
/// yellow,
/// white,
/// blue.
pub(super) const HUES: [f32; 4] = [0.0, 0.30, 0.55, 0.92];
/// What:
///     `LIME` is the bright yellow-green of the enemy's flying machines and of Manta wings.
/// Why:
///     The player learns to read this green as enemy fire,
///     and it stands apart from your own blue and the red of the big guns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIME = [0.55, 1.0, 0.20];
/// ```
pub(super) const LIME: Vec3 = Vec3::new(0.55, 1.0, 0.20);

/// What:
///     `enum Look` says which picture one bit draws while it lives:
///     a puff of smoke,
///     a tongue of flame,
///     a glow,
///     a halo,
///     a spark,
///     a ring,
///     a rock or a coin.
/// Why:
///     One bit list carries everything the eye sees burn,
///     and the picture painter switches on this tag to pick the shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Look =
///   | { kind: 'Smoke'; heat: number }
///   | { kind: 'Flame'; heat: number; hue: number }
///   | { kind: 'Glow'; core: number }
///   | { kind: 'Halo' }
///   | { kind: 'Spark' }
///   | { kind: 'Ring'; thick: number; flat: Quat }
///   | { kind: 'Rock' }
///   | { kind: 'Coin' };
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Look {
    /// A dark puff that drifts up and fades.
    Smoke { /** How hot the puff starts where a positive heat glows orange before it cools. */heat: f32 },
    /// Fire out of a flamethrower.
    Flame { /** How hot the flame starts. */heat: f32, /** Which step of "Hotter flame" its colour is. */hue: f32 },
    /// A round glow that fades quickly,
    /// with `core` as the bright centre share.
    Glow { /** How bright its centre is where one is full. */core: f32 },
    /// A soft ring of light around a glow.
    Halo,
    /// A thin bright streak that follows its velocity.
    Spark,
    /// A flat expanding ring,
    /// `thick` is its rim width and `flat` the plane it lies in.
    Ring { /** How wide the rim of the ring is. */thick: f32, /** The plane the ring lies in. */flat: Quat },
    /// A stone thrown up that bounces on the land.
    Rock,
    /// Flies out,
    /// then home to your plane.
    Coin,
}
/// What:
///     `struct Bit` is one effect at one moment:
///     what it looks like,
///     where it is,
///     how it moves,
///     how old it is and how long it lives,
///     its size,
///     colour and fading.
/// Why:
///     Every smoke puff and spark keeps its own age and velocity so the mover can advance it a little each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bit = {
///   look: Look;
///   pos: Vec3;
///   vel: Vec3;
///   age: number;
///   life: number;
///   size: [number, number];
///   col: Vec3;
///   alpha: number;
///   spin: number;
///   turn: number;
///   seed: number;
///   drag: number;
///   fall: number;
///   bounce: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub(super) struct Bit {
    /// Which picture this bit draws.
    pub(super) look: Look,
    /// Where it is now.
    pub(super) pos: Vec3,
    /// How fast it moves,
    /// in units a second.
    pub(super) vel: Vec3,
    /// Seconds it has lived,
    /// negative before it starts.
    pub(super) age: f32,
    /// Seconds it lives before it is dropped.
    pub(super) life: f32,
    /// Its two growing sizes in units:
    /// the start and the end of its life.
    pub(super) size: (f32, f32),
    /// The colour it is drawn in.
    pub(super) col: Vec3,
    /// How see-through it is,
    /// one being solid.
    pub(super) alpha: f32,
    /// How fast it turns,
    /// in radians a second.
    pub(super) spin: f32,
    /// How far it has turned so far,
    /// in radians.
    pub(super) turn: f32,
    /// A random number from the roll that made it,
    /// for steady shapes.
    pub(super) seed: f32,
    /// How quickly its speed dies away.
    pub(super) drag: f32,
    /// How fast it falls,
    /// in units a second squared.
    pub(super) fall: f32,
    /// Whether it bounces on the land instead of sinking into it.
    pub(super) bounce: bool,
}
/// What:
///     `impl Bit` holds the one constructor for a new bit.
/// Why:
///     Every effect creator fills its own fields afterwards,
///     so the shared start values live in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Bit {
///   export function create(look: Look, pos: Vec3, vel: Vec3, life: number, size: [number, number], col: Vec3): Bit;
/// }
/// ```
impl Bit {
    /// What:
    ///     `Bit::new` builds a bit of the given look at a place with a velocity,
    ///     living a given time,
    ///     sized and coloured as told.
    /// Why:
    ///     Every caller leaves the age at zero,
    ///     the alpha solid,
    ///     the spin,
    ///     turn and seed empty and the drag,
    ///     fall and bounce off until it changes them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Bit.create = (look, pos, vel, life, size, col) => ({
    ///   look, pos, vel, age: 0, life, size, col, alpha: 1, spin: 0, turn: 0, seed: 0, drag: 0, fall: 0, bounce: false,
    /// });
    /// ```
    pub(super) fn new(look: Look, pos: Vec3, vel: Vec3, life: f32, size: (f32, f32), col: Vec3) -> Self {
        return Bit { look, pos, vel, age: 0.0, life, size, col, alpha: 1.0, spin: 0.0, turn: 0.0, seed: 0.0, drag: 0.0, fall: 0.0, bounce: false }
    }
}
/// What:
///     `struct Flash` is one burst of light on a place for a short time:
///     where it is,
///     its colour,
///     how far it reaches and how old and how long-lived it is.
/// Why:
///     A bomb,
///     a muzzle and a prism beam each light their surroundings for a moment,
///     and the picture turns each into a point of light that fades.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flash = { pos: Vec3; col: Vec3; reach: number; age: number; life: number };
/// ```
pub(super) struct Flash {
    /// Where the light comes from.
    pub(super) pos: Vec3,
    /// The colour of the light.
    pub(super) col: Vec3,
    /// How far the light reaches in units.
    pub(super) reach: f32,
    /// Seconds it has lived.
    pub(super) age: f32,
    /// Seconds it lives before it is dropped.
    pub(super) life: f32,
}
/// What:
///     `struct Arc` is one lightning bolt from the rules:
///     the corners it jumps through,
///     how it is drawn,
///     whether the enemy fired it and how old it is.
/// Why:
///     A bolt is redrawn with new bends every frame while it lives,
///     so its corners must outlive the message that brought them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arc = { points: Vec3[]; level: [number, number, number]; foe: boolean; age: number };
/// ```
pub(super) struct Arc {
    /// The places the bolt jumps through,
    /// in order.
    pub(super) points: Vec<Vec3>,
    /// The three upgrades of the gun that fired it:
    /// jumps,
    /// speed and reach.
    pub(super) level: [usize; 3],
    /// The enemy fired it.
    pub(super) foe: bool,
    /// Seconds it has lived.
    pub(super) age: f32,
}
/// A prism's beam,
/// for a moment after it burned.
pub(super) struct Beam {
    /// Where the beam starts.
    pub(super) from: Vec3,
    /// Where the beam ends.
    pub(super) to: Vec3,
    /// Seconds it has lived.
    pub(super) age: f32,
}
/// What:
///     `BEAM_TIME` is how many seconds a prism's beam stays in the air.
/// Why:
///     The beam fades over that time,
///     and the mover drops it once its age passes the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_TIME = 0.42;
/// ```
pub(super) const BEAM_TIME: f32 = 0.42;
/// A tree that burns for a while,
/// then smokes.
pub(super) struct Fire {
    /// Where on the ground the tree stands.
    pub(super) at: Vec3,
    /// How tall the flame reaches,
    /// in units.
    pub(super) tall: f32,
    /// Seconds it has burned.
    pub(super) age: f32,
    /// Seconds it burns in all,
    /// zero until the mover picks a length.
    pub(super) life: f32,
}
/// What:
///     `struct Ruin` is one building that came down:
///     which site it was and how long ago it fell.
/// Why:
///     The mover keeps blowing dust from a falling building until its fall time ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ruin = { site: number; age: number };
/// ```
pub(super) struct Ruin {
    /// The index of the site in the terrain's site list.
    pub(super) site: usize,
    /// Seconds since it collapsed.
    pub(super) age: f32,
}

/// Smoke,
/// sparks and everything else that is only for the eye.
#[derive(Resource, Default)]
pub struct Bits {
    /// The smoke puffs,
    /// flames,
    /// sparks,
    /// glows,
    /// rings,
    /// rocks and coins alive now.
    pub(super) list: Vec<Bit>,
    /// The bursts of light fading now.
    pub(super) flashes: Vec<Flash>,
    /// The lightning bolts fading now.
    pub(super) arcs: Vec<Arc>,
    /// The prism beams fading now.
    pub(super) beams: Vec<Beam>,
    /// The buildings coming down and still blowing dust.
    pub(super) ruins: Vec<Ruin>,
    /// The trees that are burning.
    pub(super) fires: Vec<Fire>,
    /// The trail of each plane that flies,
    /// its recent wing tip pairs with how hard it turned.
    pub(super) trails: Vec<(Entity, Vec<(Vec3, Vec3, f32)>)>,
    /// The state of the random rolls that give every effect its spread.
    pub(super) seed: u32,
    /// How hard the screen shakes now,
    /// from zero to one.
    pub shake: f32,
    /// How much the view is tinted red from a hit,
    /// from zero to one.
    pub hurt: f32,
    /// How white the screen is from a crash,
    /// from zero to one.
    pub white: f32,
    /// 0 clear,
    /// 1 dark.
    pub dark: f32,
    /// How much the planes' speed pulls the viewpoint ahead.
    pub(super) swell: f32,
    /// How far the viewpoint is behind the plane you fly.
    pub(super) back: f32,
    /// Extra seconds for things that move with the clock.
    pub clock: f32,
}
/// What:
///     `impl Bits` holds the random rolls,
///     the adding of bits and flashes,
///     the clearing of the whole list and the two big effect builders `boom` and `rocks`.
/// Why:
///     Every effect creator shares the same seed-driven spread and the same length cap on the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Bits {
///   export function roll(b: Bits): number;
///   export function within(b: Bits, a: number, c: number): number;
///   // ...and so on.
/// }
/// ```
impl Bits {
    /// What:
    ///     `roll` steps the seed with a fixed multiply-add and returns a share between zero and one.
    /// Why:
    ///     Effects need a repeatable spread that does not touch the system's random generator.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function roll(b: Bits): number {
    ///   b.seed = (Math.imul(b.seed, 1664525) + 1013904223) >>> 0;
    ///   return (b.seed >>> 8) / 16777216;
    /// }
    /// ```
    pub(super) fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (self.seed >> 8) as f32 / 16_777_216.0
    }
    /// A share between 0 and 1 that goes with the next roll.
    pub(super) fn seed_share(&self) -> f32 {
        return (self.seed >> 9 & 1023) as f32 / 1023.0
    }
    /// What:
    ///     `within` returns a random number between `a` and `b` from one roll.
    /// Why:
    ///     Effects vary their speed,
    ///     size and life by a small range around a typical value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function within(b: Bits, a: number, c: number): number {
    ///   return a + (c - a) * roll(b);
    /// }
    /// ```
    pub(super) fn within(&mut self, a: f32, b: f32) -> f32 {
        return a + (b - a) * self.roll()
    }
    /// What:
    ///     `way` returns a random direction on the unit sphere from two rolls:
    ///     an angle round the vertical and a height between the poles.
    /// Why:
    ///     A burst throws its smoke and sparks in every direction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function way(b: Bits): Vec3 {
    ///   const a = roll(b) * Math.PI * 2;
    ///   const z = roll(b) * 2 - 1;
    ///   const r = Math.sqrt(1 - z * z);
    ///   return [Math.cos(a) * r, Math.sin(a) * r, z];
    /// }
    /// ```
    pub(super) fn way(&mut self) -> Vec3 {
        let a = self.roll() * std::f32::consts::TAU;
        let z = self.roll() * 2.0 - 1.0;
        let r = (1.0 - z * z).sqrt();
        return Vec3::new(a.cos() * r, a.sin() * r, z)
    }
    /// What:
    ///     `add` gives a bit its seed and random turn and spin and appends it to the list,
    ///     unless the list already holds 3500 bits.
    /// Why:
    ///     Bits made by plain `Bit::new` get their random spread here in one place,
    ///     and the cap keeps a long game off a runaway list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function add(b: Bits, bit: Bit): void {
    ///   bit.seed = roll(b) * 40;
    ///   bit.turn = roll(b) * Math.PI * 2;
    ///   if (bit.spin === 0) bit.spin = within(b, -0.9, 0.9);
    ///   if (b.list.length < 3500) b.list.push(bit);
    /// }
    /// ```
    pub(super) fn add(&mut self, mut b: Bit) {
        b.seed = self.roll() * 40.0;
        b.turn = self.roll() * std::f32::consts::TAU;
        if b.spin == 0.0 {
            b.spin = self.within(-0.9, 0.9);
        }
        if self.list.len() < 3500 {
            self.list.push(b);
        }
    }
    /// What:
    ///     `flash` appends a new light flash at a place,
    ///     of a colour,
    ///     reaching so far and living so long.
    /// Why:
    ///     A gun shot and a bomb both cast their light through the same short list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flash(b: Bits, pos: Vec3, col: Vec3, reach: number, life: number): void {
    ///   b.flashes.push({ pos, col, reach, age: 0, life });
    /// }
    /// ```
    pub(super) fn flash(&mut self, pos: Vec3, col: Vec3, reach: f32, life: f32) {
        self.flashes.push(Flash { pos, col, reach, age: 0.0, life });
    }
    /// What:
    ///     `clear` empties every effect list at once.
    /// Why:
    ///     Starting a new game must not leave the smoke of the last one in the air.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function clear(b: Bits): void {
    ///   b.list = []; b.flashes = []; // ...every list cleared
    /// }
    /// ```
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
    /// What:
    ///     `rocks` throws `n` stones of a colour from a point over a spread at a speed and size,
    ///     carried by the movement `vel`.
    /// Why:
    ///     A bomb,
    ///     a crash and a collapsing building all throw the same bouncing stones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rocks(b: Bits, at: Vec3, spread: number, n: number, speed: number, size: number, col: Vec3, vel: Vec3): void {
    ///   for (let i = 0; i < n; i++) { ...add a Rock bit... }
    /// }
    /// ```
    pub(super) fn rocks(&mut self, at: Vec3, spread: f32, n: i32, speed: f32, size: f32, col: Vec3, vel: Vec3) {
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

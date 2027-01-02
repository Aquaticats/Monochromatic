//! Two small repeating pictures of damage,
//! and what each picture of a machine is made of.
//! The shaders lay them over whatever has lost some of its hull:
//! see marks.wgsl.
//!
//! What:
//!     This file makes the two damage textures:
//!     `wall` draws cracks,
//!     holes and soot for buildings and metal,
//!     and `crystal` draws straight cracks and dulling splinters for crystal.
//!     It also maps every baked picture to the kind of damage material it shows.
//! Why:
//!     The marks of a fight are drawn by the shaders from these small repeating formulas,
//!     so no damage picture has to be stored or drawn on the processor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function stuff(picture: Pic): Stuff;
//! // export function marksImage(): Image;
//! ```
/// Import the helper that builds a mipmapped Bevy image from float pixels.
/// What:
///     `mipped` takes a list of pixels,
///     a width,
///     a height and a `TextureFormat`,
///     and returns a Bevy `Image` with every smaller size averaged down from the full one.
/// Why:
///     `marks_image` builds both damage pictures with it,
///     so the shaders can sample them at any distance without shimmering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mipped } from './grain';
/// ```
use super::grain::mipped;
/// Import the list of baked pictures.
/// What:
///     `Pic` is the enum of every picture in the game's sheets:
///     the eight player planes,
///     their six enemy copies,
///     the enemy machines and flyers,
///     and rocks,
///     coins,
///     missiles and blades.
/// Why:
///     `stuff` matches every variant of `Pic` to the kind of damage its machine gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pic } from './sprites';
/// ```
use super::sprites::Pic;
/// Import the repeatable grid noise of the valley.
/// What:
///     `rand2(x, y, seed)` returns a repeatable pseudo-random number from 0 to 1 for one whole-number grid cell,
///     the same on every run and computer.
/// Why:
///     The damage patterns need random-looking spots that never change between runs,
///     so `net`,
///     `wave`,
///     `late`,
///     `wall` and `crystal` all place their cracks,
///     holes and splinters with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rand2 } from '../world/noise';
/// ```
use crate::world::noise::rand2;
/// Import two-number vectors and the helper that makes one.
/// What:
///     `Vec2` is Bevy's vector of two 32-bit floats,
///     the sibling of `Vec3` and `Vec4`,
///     and `vec2(a, b)` builds one from two numbers.
/// Why:
///     The damage patterns work on a flat square of the picture,
///     where a position is a pair of coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec2, vec2 } from '@bevy';
/// ```
use bevy::math::{Vec2, vec2};
/// Import the names that Bevy's prelude offers to every program.
/// What:
///     Here the prelude brings `IVec2`,
///     a vector of two signed integers,
///     `Image`,
///     the texture asset of Bevy,
///     and `default()`,
///     which fills in a struct's default values.
/// Why:
///     `net`,
///     `wave`,
///     `late`,
///     `wall` and `crystal` handle whole grid cells as `IVec2`,
///     and `marks_image` returns an `Image`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IVec2, Image, default } from '@bevy';
/// ```
use bevy::prelude::*;
/// Import the texture description types of Bevy's render resources.
/// What:
///     `TextureDataOrder` says how the layers of a multi-layer texture are laid out in memory,
///     and `LayerMajor` puts one whole layer before the next.
///     `TextureFormat::Rgba8Unorm` is four 8-bit channels in the usual order.
///     `TextureViewDescriptor` describes how the texture is viewed in a shader,
///     `TextureViewDimension::D2Array` views the layers as a stack of 2D pictures.
/// Why:
///     `marks_image` returns one texture with the wall picture as its first layer and the crystal picture as its second,
///     and these names set that up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextureDataOrder, TextureFormat, TextureViewDescriptor, TextureViewDimension } from '@bevy';
/// ```
use bevy::render::render_resource::{TextureDataOrder, TextureFormat, TextureViewDescriptor, TextureViewDimension};

/// What:
///     `const N: usize` is the side of each damage picture in pixels,
///     which is 512.
///     `usize` is the address-sized unsigned integer,
///     the sibling of `u32` and `u64`.
/// Why:
///     The textures repeat and halve evenly down to one pixel,
///     and `usize` is the type array lengths and indices already use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const N = 512;
/// ```
const N: usize = 512;
/// What:
///     `const FAR: f32` is the farthest distance a crack is told of,
///     as a share of the picture's side,
///     which is 0.06.
///     `f32` is the 32-bit floating-point type,
///     the sibling of `f64` with more precision and twice the size.
/// Why:
///     `wall` and `crystal` divide their crack distance by it so the red channel reaches 1 where no crack is near,
///     and the shader draws no crack there.
///     The same number stands in marks.wgsl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAR = 0.06;
/// ```
/// The farthest a crack is told of,
/// as a share of the picture's side.
/// The same number stands in marks.wgsl.
const FAR: f32 = 0.06;

/// What:
///     `pub enum Stuff` names what a machine is made of,
///     as far as the damage marks care:
///     none for things without a hull,
///     metal for planes and light machines,
///     crystal for crystal things,
///     and armour for thick machines.
///     Each variant has a number that the shaders read.
/// Why:
///     The shaders choose how holes,
///     soot and glow look from this number,
///     and `stuff` gives the right one for each picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Stuff { None = 0, Metal = 1, Crystal = 2, Armour = 3 }
/// ```
/// What a machine is made of,
/// for the marks that a fight leaves on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Stuff {
    /// Has no hull of its own:
    /// a coin,
    /// a stone,
    /// a shot.
    None = 0,
    /// Holes,
    /// bare metal,
    /// soot and torn plates.
    Metal = 1,
    /// Cracks,
    /// splinters gone dull,
    /// and less light.
    Crystal = 2,
    /// Like metal,
    /// but thick:
    /// bigger holes,
    /// more soot,
    /// less glow.
    Armour = 3,
}
/// What:
///     `pub fn stuff(p: Pic) -> Stuff` picks the damage material for one baked picture:
///     metal for every plane and its enemy copy and for the light flyers,
///     armour for ground machines and towers,
///     crystal for crystal things,
///     and none for what has no hull.
/// Why:
///     The shaders need one number per drawn machine to choose how its damage looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stuff(p: Pic): Stuff {
///   // switch over all Pic variants
/// }
/// ```
/// No kind of picture can be left out here.
pub fn stuff(p: Pic) -> Stuff {
    match p {
        Pic::Kestrel | Pic::Tempest | Pic::Cinder | Pic::Anvil | Pic::Longbow | Pic::Scythe | Pic::Broadside | Pic::Falcon => return Stuff::Metal,
        Pic::RivalTempest | Pic::RivalCinder | Pic::RivalLongbow | Pic::RivalScythe | Pic::RivalBroadside | Pic::RivalFalcon => return Stuff::Metal,
        Pic::Wraith | Pic::Scarab | Pic::Manta | Pic::Seeker => return Stuff::Metal,
        Pic::Crawler | Pic::Cannon | Pic::Gunboat | Pic::Golem | Pic::Mine => return Stuff::Armour,
        Pic::Crystal | Pic::Prism => return Stuff::Crystal,
        Pic::Rock | Pic::Coin | Pic::Missile | Pic::Blade => return Stuff::None,
    }
}

/// What:
///     `fn net(p: Vec2, n: i32, seed: u32) -> (f32, [IVec2; 2])` builds a repeating net of `n` by `n` cells with one random point in each cell,
///     and for the position `p` returns the distance to the border between the two nearest points and the grid numbers of both.
///     `p` runs from 0 to 1 over the picture.
/// Why:
///     `net` gives `wall` and `crystal` their crack lines:
///     near a border between two cells is where a crack runs,
///     and the two cell numbers give each crack its own random opening and timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function net(p: Vec2, n: number, seed: number): [number, [IVec2, IVec2]] { ... }
/// ```
/// The nearest points of a net of cells that repeats after `n` of them:
/// the way to the border between the two nearest,
/// and the numbers of both.
fn net(p: Vec2, n: i32, seed: u32) -> (f32, [IVec2; 2]) {
    let q = p * n as f32;
    let c = q.floor().as_ivec2();
    let point = |k: IVec2| {
        let w = k.rem_euclid(IVec2::splat(n));
        return k.as_vec2() + vec2(rand2(w.x, w.y, seed), rand2(w.x, w.y, seed + 1)) * 0.86 + 0.07
    };
    let (mut best, mut near) = (9.0, IVec2::ZERO);
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let d = point(k).distance_squared(q);
            if d < best {
                (best, near) = (d, k);
            }
        }
    }
    let a = point(near);
    let (mut gap, mut next) = (9.0f32, near);
    for y in -2..=2 {
        for x in -2..=2 {
            let k = near + IVec2::new(x, y);
            if k == near {
                continue;
            }
            let b = point(k);
            let d = ((a + b) * 0.5 - q).dot((b - a).normalize());
            if d < gap {
                (gap, next) = (d, k);
            }
        }
    }
    let wrap = |k: IVec2| return k.rem_euclid(IVec2::splat(n));
    return (gap / n as f32, [wrap(near), wrap(next)])
}
/// What:
///     `fn wave(p: Vec2, n: i32, seed: u32) -> f32` gives smooth repeating noise between -1 and 1 that repeats after `n` cells,
///     by mixing random cell values smoothly between cell corners.
/// Why:
///     `ragged` adds several of these waves so cracks and holes bend irregularly instead of running straight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wave(p: Vec2, n: number, seed: number): number { /* smooth value noise */ }
/// ```
/// Smooth noise between -1 and 1 that repeats after `n` cells.
fn wave(p: Vec2, n: i32, seed: u32) -> f32 {
    let q = p * n as f32;
    let c = q.floor();
    let from = q - c;
    let f = from * from * (Vec2::splat(3.0) - 2.0 * from);
    let g = |x: i32, y: i32| return rand2((c.x as i32 + x).rem_euclid(n), (c.y as i32 + y).rem_euclid(n), seed);
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * f.x;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * f.x;
    return (a + (b - a) * f.y) * 2.0 - 1.0
}
/// What:
///     `fn ragged(p: Vec2, seed: u32) -> Vec2` gives a soft two-number bend between about -1 and 1 at position `p`,
///     built from three waves of different sizes.
/// Why:
///     `wall` adds it to the cellular nets so cracks and holes are not straight,
///     and uses it to shape each hole's outline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ragged(p: Vec2, seed: number): Vec2 { /* sum of three waves per axis */ }
/// ```
fn ragged(p: Vec2, seed: u32) -> Vec2 {
    let one = |s: u32| return wave(p, 14, s) * 0.55 + wave(p, 31, s + 1) * 0.30 + wave(p, 67, s + 2) * 0.15;
    return vec2(one(seed), one(seed + 10))
}
/// What:
///     `fn late(p: Vec2, spots: i32, seed: u32) -> f32` gives how late the harm reaches position `p` on a scale from 0 to 1,
///     growing with the distance from the nearest of a few random spots.
/// Why:
///     `wall` and `crystal` use it so damage starts in a few places and spreads outward as the hull gets worse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function late(p: Vec2, spots: number, seed: number): number { /* distance to nearest spot, clamped */ }
/// ```
/// How late the harm gets to a place,
/// 0 to 1:
/// it spreads from a few spots.
fn late(p: Vec2, spots: i32, seed: u32) -> f32 {
    let q = p * spots as f32;
    let c = q.floor().as_ivec2();
    let mut best = 9.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let w = k.rem_euclid(IVec2::splat(spots));
            best = best.min((k.as_vec2() + vec2(rand2(w.x, w.y, seed), rand2(w.x, w.y, seed + 1))).distance(q));
        }
    }
    return (best / 0.95).min(1.0)
}

/// What:
///     `fn wall(p: Vec2) -> [f32; 4]` gives the four channels of the wall damage picture at position `p`:
///     the distance to the nearest crack in red,
///     the share of hull lost when that crack opens in green,
///     the distance to the middle of the nearest hole in blue,
///     and when that hole appears in alpha.
/// Why:
///     The shader reads these four numbers to draw cracks,
///     holes and soot over buildings and metal machines as their hull gets worse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wall(p: Vec2): [number, number, number, number] { ... }
/// ```
/// For walls.
/// Red:
/// how far the nearest crack is.
/// Green:
/// the share of the hull that is gone when it opens.
/// Blue:
/// how far the middle of the nearest hole is,
/// 0.5 at its rim.
/// Alpha:
/// when that one comes.
fn wall(p: Vec2) -> [f32; 4] {
    let bend = ragged(p, 300);
    let when = |id: [IVec2; 2], n: i32, seed: u32, from: f32| {
        let mid = |k: IVec2| return (k.as_vec2() + 0.5) / n as f32;
        let own = rand2(id[0].x + id[1].x + 40 * (id[0].y + id[1].y), id[0].x * id[1].x + 40 * id[0].y * id[1].y, seed);
        let there = if id[0].as_vec2().distance(id[1].as_vec2()) < 2.5 { (mid(id[0]) + mid(id[1])) * 0.5 } else { mid(id[0]) };
        return (from + (0.92 - from) * (late(there, 3, 330) * 0.62 + own * 0.38)).min(0.95)
    };
    // Long cracks, and thin ones between them that come later.
    let (wide, ia) = net(p + bend * 0.012, 5, 310);
    let (thin, ib) = net(p + bend * 0.012 + 0.37, 13, 320);
    let (ta, tb) = (when(ia, 5, 311, 0.02), when(ib, 13, 321, 0.22));
    let spaced = thin * 1.7 + 0.0022;
    let (crack, open) = if wide < spaced { (wide, ta) } else { (spaced, tb) };
    // Holes where shots went in, near the same spots first: a few big ones, many small ones, none of them round.
    let n = 9;
    let tear = ragged(p * 2.0, 360) * 0.5 + ragged(p * 3.0 + 0.5, 380) * 0.5;
    let q = p * n as f32 + tear * 0.13;
    let c = q.floor().as_ivec2();
    let (mut hole, mut comes) = (1.0f32, 1.0f32);
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let w = k.rem_euclid(IVec2::splat(n));
            let at = k.as_vec2() + vec2(rand2(w.x, w.y, 340), rand2(w.x, w.y, 341));
            // Wherever you look, one of them comes with the first hit.
            let first = w.x % 3 == 1 && w.y % 3 == 1 || rand2(w.x, w.y, 344) < 0.06;
            let arrives = if first { 0.0 } else { (late((w.as_vec2() + 0.5) / n as f32, 3, 330) * 0.55 + rand2(w.x, w.y, 343) * 0.60 - 0.32).clamp(0.0, 0.95) };
            // The first ones are big enough to be seen at once.
            let r = (0.11 + 0.36 * rand2(w.x, w.y, 342).powi(4)).max(0.30 - arrives * 2.0);
            // The dark sits high in it, so its lower edge shows.
            let to = (q - at) / r;
            let d = (to - Vec2::Y * 0.34 * (1.0 - to.length()).max(-0.4)).length() * 0.5;
            if d < hole {
                (hole, comes) = (d, arrives);
            }
        }
    }
    return [(crack / FAR).min(1.0), open, hole, comes]
}
/// What:
///     `fn crystal(p: Vec2) -> [f32; 4]` gives the four channels of the crystal damage picture at position `p`:
///     the distance to the nearest straight crack in red,
///     the share of hull lost when it opens in green,
///     when this splinter goes dull in blue,
///     and a random timing number in alpha.
/// Why:
///     The shader uses it to crack crystals and dull their splinters one after another as they lose hull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crystal(p: Vec2): [number, number, number, number] { ... }
/// ```
/// For crystal.
/// Red and green as above,
/// with straight cracks.
/// Blue:
/// when this splinter goes dull.
fn crystal(p: Vec2) -> [f32; 4] {
    let (a, id) = net(p, 6, 350);
    let own = |k: IVec2, s: u32| return rand2(k.x, k.y, s);
    let open = (own(id[0] + id[1], 352) * 0.86).max(0.0);
    let dull = 0.10 + 0.88 * own(id[0], 353);
    return [(a / FAR).min(1.0), open, dull, own(id[0], 354)]
}

/// What:
///     `pub fn marks_image() -> Image` draws both damage pictures:
///     `wall` as the first layer and `crystal` as the second,
///     each 512 by 512 pixels,
///     and returns them as one two-layer Bevy image with all mip levels.
///     It draws the rows on several threads at once to keep startup short.
/// Why:
///     The render code loads this one texture and the shader picks the layer by the machine's `Stuff`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function marksImage(): Image {
///   // fill two 512x512 RGBA buffers from wall and crystal, then mipped() and stack as D2Array
/// }
/// ```
/// Both pictures,
/// one behind the other.
pub fn marks_image() -> Image {
    let draw = |f: fn(Vec2) -> [f32; 4]| {
        let mut px = vec![[0.0; 4]; N * N];
        let rows = N / 4;
        std::thread::scope(|s| {
            for (i, part) in px.chunks_mut(rows * N).enumerate() {
                s.spawn(move || {
                    for (k, o) in part.iter_mut().enumerate() {
                        *o = f(vec2((k % N) as f32 + 0.5, (i * rows + k / N) as f32 + 0.5) / N as f32);
                    }
                });
            }
        });
        return mipped(px, N, N, TextureFormat::Rgba8Unorm)
    };
    let (mut img, second) = (draw(wall), draw(crystal));
    if let (Some(a), Some(b)) = (&mut img.data, &second.data) {
        a.extend_from_slice(b);
    }
    img.texture_descriptor.size.depth_or_array_layers = 2;
    img.data_order = TextureDataOrder::LayerMajor;
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    return img
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `marks.rs`,
///     and the `#[path]` attribute takes them from the separate file `marks_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // marks.test.ts beside marks.rs
/// ```
#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;

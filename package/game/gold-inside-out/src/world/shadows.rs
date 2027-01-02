//! Shadows of the land for a light that moves.
//! For every spot of a piece of the map:
//! how high the edge of the shadow stands there.
//! Whatever lies lower is dark.
/// Import the terrain constants that the height map uses.
/// What:
///     `H_SCALE` is how many height steps make one world unit,
///     which is 256,
///     `HALF_W` is half the width of the valley in world units,
///     and `WATER` is the height of the water surface in world units,
///     which is 4.
/// Why:
///     `cast` turns stored heights into world units with `H_SCALE`,
///     and both `cast` and `sweep` measure the sides and the shadow height from `HALF_W` and `WATER`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { H_SCALE, HALF_W, WATER } from './terrain';
/// ```
use super::terrain::{H_SCALE, HALF_W, WATER};
/// Import the deterministic sine.
/// What:
///     `Same` is this repository's trait that adds `sine` and the other maths functions,
///     which always give the same bits on every computer,
///     in place of the processor's own functions.
/// Why:
///     `reach` calls `.sine()` on the valley's position so the shadow edge is the same in every game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Same } from '../maths';
/// ```
use crate::maths::Same;
/// Import Bevy's three-number vector.
/// What:
///     `Vec3` is Bevy's vector of three 32-bit floats,
///     the sibling of `Vec2` (two numbers) and of `Vec4` (four),
///     and it is a plain struct here rather than a reference.
/// Why:
///     `cast` takes the direction to the sun as a `Vec3` and reads its three parts `x`,
///     `y` and `z`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Vec3 } from '@bevy';
/// ```
use bevy::math::Vec3;

/// What:
///     `const SIDE: f32` is the distance from the valley's middle line,
///     in world units,
///     at which the valley's side walls begin,
///     and the most their own shadows may reach into the valley.
///     `f32` is the 32-bit floating-point type,
///     the sibling of `f64` with more precision and twice the size.
/// Why:
///     Without that end the whole valley would lie in the dark while the sun is low.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE = 60.0;
/// ```
/// Where the sides of the valley begin,
/// and how far into it their own shadows may reach.
/// Without
/// that end the whole valley would lie in the dark while the sun is low.
const SIDE: f32 = 60.0;
/// What:
///     `fn reach(y: f32) -> f32` gives how far into the valley the side shadow reaches at the valley position `y`,
///     in world units,
///     as the sum of three sine waves of different lengths.
/// Why:
///     It makes the shadow edge go up and down along the valley like the shadow of a row of peaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reach(y: number): number {
///   const peaks = (k: number, off: number) => Math.abs(Math.sin(y * k + off)) * 2 - 1;
///   return 26 + 9 * peaks(0.046, 1.3) + 6 * peaks(0.131, 0.4) + 2.5 * peaks(0.37, 2.0);
/// }
/// ```
/// It goes up and down along the valley,
/// as the shadow of a row of peaks does.
fn reach(y: f32) -> f32 {
    let peaks = |k: f32, off: f32| return (y * k + off).sine().abs() * 2.0 - 1.0;
    return 26.0 + 9.0 * peaks(0.046, 1.3) + 6.0 * peaks(0.131, 0.4) + 2.5 * peaks(0.37, 2.0)
}

/// What:
///     `pub fn cast` works out the shadow height for every sample of a block of the height map.
///     It takes `h` as the packed heights of `rows` rows of `w` samples,
///     two samples per world unit and `H_SCALE` steps per world unit.
///     `first` is the valley position of the first row in samples,
///     and `sun` is the vector that points to the light.
/// Why:
///     `render::stream` calls it for a stretch of the land's ring every quarter hour of the valley,
///     and the shader darkens every spot that lies below the height it gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cast(h: Uint16Array, w: number, first: bigint, sun: Vec3): Float32Array {
///   // cap the side walls and call sweep in the right orientation
/// }
/// ```
/// `h` holds `rows` rows of `w` heights,
/// two samples for each unit,
/// `H_SCALE` steps high for one unit.
/// `first` is the place of the first row in the valley,
/// in samples.
/// `sun` points to the light.
/// The rows run along the valley,
/// and the light may come from any side.
pub fn cast(h: &[u16], w: usize, first: i64, sun: Vec3) -> Vec<f32> {
    let rows = h.len() / w;
    // The slopes on the side of the light throw no longer shadows than `reach` allows.
    let slope = sun.z / sun.x.abs().max(1e-3);
    let cap: Vec<f32> = (0..w)
        .map(|i| {
            let x = i as f32 * 0.5 - HALF_W;
            if x * sun.x <= 0.0 || x.abs() < SIDE { return f32::MAX } else { return WATER + (x.abs() - SIDE) * slope }
        })
        .collect();
    let mut tall = Vec::with_capacity(h.len());
    for (n, r) in h.chunks(w).enumerate() {
        let more = reach((first + n as i64) as f32 * 0.5) * slope;
        tall.extend(r.iter().zip(&cap).map(|(&v, &c)| return (v as f32 / H_SCALE).min(c + more)));
    }
    if sun.y.abs() >= sun.x.abs() {
        return sweep(&tall, w, sun.x, sun.y, sun.z)
    } else {
        // The same with the sides of the map swapped.
        return flip(&sweep(&flip(&tall, w), rows, sun.y, sun.x, sun.z), rows)
    }
}

/// What:
///     `fn sweep` walks the block one row at a time going away from the light,
///     and carries along a line of the highest shadow edge found so far on each ray.
///     `side` is the light's direction across the rows,
///     `along` its direction along them,
///     and `up` its height.
/// Why:
///     A single pass over the rows gives every sample the height of the shadow edge from everything nearer to the light.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweep(h: Float32Array, w: number, side: number, along: number, up: number): Float32Array { ... }
/// ```
/// Go away from the light one row at a time and carry the edge of the shadow along.
/// The edge is kept along the rays,
/// not along the map,
/// so it stays sharp however far it goes.
fn sweep(h: &[f32], w: usize, side: f32, along: f32, up: f32) -> Vec<f32> {
    let rows = h.len() / w;
    let k = along.abs().max(1e-3);
    let drop = up / k * 0.5;
    let t = (side.abs() / k).min(1.0);
    let mut out = vec![0.0f32; h.len()];
    // Every number in it is `drop` too high for each row gone by.
    let mut edge = vec![0.0f32; w + rows + 3];
    let mut here = vec![0.0f32; w + 1];
    for n in 0..rows {
        let row = if along < 0.0 { n } else { rows - n - 1 } * w;
        let shift = if side > 0.0 { n } else { rows - n } as f32 * t;
        let (at, f) = (shift as usize, shift.fract());
        let sunk = n as f32 * drop;
        for ((o, a), b) in out[row..][..w].iter_mut().zip(&edge[at..]).zip(&edge[at + 1..]) {
            *o = (a + (b - a) * f - sunk).max(0.0);
        }
        // This row's heights, moved onto the rays.
        let row_heights = &h[row..][..w];
        (here[0], here[w]) = (row_heights[0], row_heights[w - 1]);
        for ((o, a), b) in here[1..w].iter_mut().zip(row_heights).zip(&row_heights[1..]) {
            *o = b + (a - b) * f;
        }
        for (e, v) in edge[at..][..w + 1].iter_mut().zip(&here) {
            *e = e.max(v + sunk);
        }
    }
    return out
}

/// What:
///     `fn flip` turns a block of `w`-wide rows into the same block with the rows and columns swapped,
///     so the far side of the block becomes the first column.
/// Why:
///     When the light comes more from the side than along the valley,
///     `cast` runs the same `sweep` on the flipped block and flips the result back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flip(a: Float32Array, w: number): Float32Array {
///   const rows = a.length / w;
///   const out = new Float32Array(a.length);
///   for (let y = 0; y < rows; y++) for (let x = 0; x < w; x++) out[x * rows + y] = a[y * w + x];
///   return out;
/// }
/// ```
fn flip(a: &[f32], w: usize) -> Vec<f32> {
    let rows = a.len() / w;
    let mut out = vec![0.0f32; a.len()];
    /// What:
    ///     `const B: usize = 32` is the side of the square blocks that `flip` copies,
    ///     in samples.
    ///     `usize` is the address-sized unsigned integer,
    ///     the sibling of `u32` and `u64`.
    /// Why:
    ///     32 keeps each inner loop short enough to stay in the processor's cache,
    ///     and `usize` indexes slices without casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const B = 32;
    /// ```
    const B: usize = 32;
    for y0 in (0..rows).step_by(B) {
        for x0 in (0..w).step_by(B) {
            for y in y0..(y0 + B).min(rows) {
                for x in x0..(x0 + B).min(w) {
                    out[x * rows + y] = a[y * w + x];
                }
            }
        }
    }
    return out
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `shadows.rs`,
///     and the `#[path]` attribute takes them from the separate file `shadows_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shadows.test.ts beside shadows.rs
/// ```
#[cfg(test)]
#[path = "shadows_tests.rs"]
mod tests;

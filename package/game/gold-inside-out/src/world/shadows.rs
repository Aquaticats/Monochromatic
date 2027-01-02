//! Shadows of the land for a light that moves.
//! For every spot of a piece of the map:
//! how high the
//! edge of the shadow stands there.
//! Whatever lies lower is dark.
use super::terrain::{H_SCALE, HALF_W, WATER};
use crate::maths::Same;
use bevy::math::Vec3;

/// Where the sides of the valley begin,
/// and how far into it their own shadows may reach.
/// Without
/// that end the whole valley would lie in the dark while the sun is low.
const SIDE: f32 = 60.0;
/// It goes up and down along the valley,
/// as the shadow of a row of peaks does.
fn reach(y: f32) -> f32 {
    let peaks = |k: f32, off: f32| (y * k + off).sine().abs() * 2.0 - 1.0;
    26.0 + 9.0 * peaks(0.046, 1.3) + 6.0 * peaks(0.131, 0.4) + 2.5 * peaks(0.37, 2.0)
}

/// `h` holds `rows` rows of `w` heights,
/// two samples for each unit,
/// `H_SCALE` steps high for one unit.
/// `first` is the place of the first row in the valley,
/// in samples.
/// `sun` points to the light.
/// The rows
/// run along the valley,
/// and the light may come from any side.
pub fn cast(h: &[u16], w: usize, first: i64, sun: Vec3) -> Vec<f32> {
    let rows = h.len() / w;
    // The slopes on the side of the light throw no longer shadows than `reach` allows.
    let slope = sun.z / sun.x.abs().max(1e-3);
    let cap: Vec<f32> = (0..w)
        .map(|i| {
            let x = i as f32 * 0.5 - HALF_W;
            if x * sun.x <= 0.0 || x.abs() < SIDE { f32::MAX } else { WATER + (x.abs() - SIDE) * slope }
        })
        .collect();
    let mut tall = Vec::with_capacity(h.len());
    for (n, r) in h.chunks(w).enumerate() {
        let more = reach((first + n as i64) as f32 * 0.5) * slope;
        tall.extend(r.iter().zip(&cap).map(|(&v, &c)| (v as f32 / H_SCALE).min(c + more)));
    }
    if sun.y.abs() >= sun.x.abs() {
        sweep(&tall, w, sun.x, sun.y, sun.z)
    } else {
        // The same with the sides of the map swapped.
        flip(&sweep(&flip(&tall, w), rows, sun.y, sun.x, sun.z), rows)
    }
}

/// Go away from the light one row at a time and carry the edge of the shadow along.
/// The edge is kept
/// along the rays,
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
        let h = &h[row..][..w];
        (here[0], here[w]) = (h[0], h[w - 1]);
        for ((o, a), b) in here[1..w].iter_mut().zip(h).zip(&h[1..]) {
            *o = b + (a - b) * f;
        }
        for (e, v) in edge[at..][..w + 1].iter_mut().zip(&here) {
            *e = e.max(v + sunk);
        }
    }
    out
}

fn flip(a: &[f32], w: usize) -> Vec<f32> {
    let rows = a.len() / w;
    let mut out = vec![0.0f32; a.len()];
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
    out
}

#[cfg(test)]
#[path = "shadows_tests.rs"]
mod tests;

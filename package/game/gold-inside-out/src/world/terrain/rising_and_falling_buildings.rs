//! How a building rises from the ground and falls into a heap.
//!
//! What:
//!     The `Terrain` methods `start_rise`,
//!     `set_rise`,
//!     `start_fall`,
//!     `shape`,
//!     `set_fall`,
//!     `relight` and `open_skies`:
//!     preparing a building's falling shape,
//!     moving its height between ground and full,
//!     dropping it to rubble,
//!     and marking changed ground for repacking and sky updates.
//! Why:
//!     Buildings change the height map over many frames,
//!     and these methods keep the heights,
//!     shadows and packed map blocks in step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Terrain.prototype methods: startRise, setRise, startFall, shape, setFall, relight, openSkies
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Terrain`,
///     `Built`,
///     `Falling`,
///     the map constants,
///     `HALF_W` and `H_SCALE`.
/// Why:
///     These methods move whole building blocks through the height map using these records and scales.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     Two names from `super::buildings`:
///     `profile` gives a standing building's height above its base,
///     and `rubble` gives the height of its heap after it falls.
/// Why:
///     `shape` stores both heights for every cell of a building's block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { profile, rubble } from './buildings';
/// ```
use super::super::buildings::{profile, rubble};
/// What:
///     `noise` is the deterministic noise function of `super::noise` that returns
///     a repeatable value around 0.5 at a position.
/// Why:
///     `shape` uses it to give each cell of a falling building its own uneven give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noise } from './noise';
/// ```
use super::super::noise::noise;
/// What:
///     `vec2` from Bevy's math module builds a flat valley-floor point from two floats.
/// Why:
///     `shape` converts every map cell of a building block to a local point with `vec2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vec2(x: number, y: number): [number, number] { return [x, y]; }
/// ```
use bevy::math::vec2;

/// What:
///     The `impl Terrain` block moves buildings through the height map:
///     it starts and advances a rise,
///     starts and advances a fall,
///     prepares a building's falling shape,
///     marks changed ground and opens its sky block.
/// Why:
///     A building changes over many frames,
///     and these methods keep heights,
///     shadows and queued sky updates together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   startRise(site: number): void; setRise(site: number, k: number): void;
///   startFall(site: number): void; shape(site: number): Falling; setFall(site: number, k: number): void;
///   relight(area: number[], sky: boolean): void; openSkies(): number[] | undefined;
/// }
/// ```
impl Terrain {
    // --- Buildings that rise and fall --------------------------------------------------------

    /// Start to build what was only planned.
    pub fn start_rise(&mut self, site: usize) {
        if self.state[site] != Built::Planned {
            return;
        }
        self.start_fall(site);
        self.claim(site);
        self.state[site] = Built::Rises;
        let f = self.falling.last_mut().expect("the building is in the falling list after start_fall");
        // Craters and trees that got in the way stay under its feet.
        for (n, left) in f.left.iter_mut().enumerate() {
            *left = self.h[(f.y0 + n / f.w) * MAP_W + f.x0 + n % f.w];
        }
    }

    /// Move a rising building to `k` between nothing (0) and done (1).
    pub fn set_rise(&mut self, site: usize, k: f32) {
        let Some(at) = self.falling.iter().position(|f| return f.site == site) else { return };
        let f = &self.falling[at];
        let tall = self.sites[site].tall;
        let rows = f.full.len() / f.w;
        let sunk = (tall * (1.0 - k) * H_SCALE) as u16;
        for n in 0..f.full.len() {
            if f.full[n] > 0 {
                self.h[(f.y0 + n / f.w) * MAP_W + f.x0 + n % f.w] = f.full[n].saturating_sub(sunk).max(f.left[n]);
            }
        }
        let area = [f.x0, f.x0 + f.w, f.y0, f.y0 + rows];
        if k >= 1.0 {
            self.falling.remove(at);
            self.state[site] = Built::Stands;
        }
        self.relight(area, true);
    }

    /// Get a building ready to fall.
    pub fn start_fall(&mut self, site: usize) {
        if self.falling.iter().any(|f| return f.site == site) {
            return;
        }
        self.state[site] = Built::Falls;
        self.falling.push(self.shapes[site].clone());
    }

    /// Heights of a building from whole to heap.
    pub(super) fn shape(&self, site: usize) -> Falling {
        let q = self.sites[site];
        let reach = q.reach();
        let c = CELLS as f32;
        let x0 = ((q.pos.x - reach + HALF_W) * c).max(0.0) as usize;
        let x1 = (((q.pos.x + reach + HALF_W) * c) as usize + 1).min(MAP_W);
        let y0 = ((q.pos.y - reach) * c).max(0.0) as usize;
        let y1 = (((q.pos.y + reach) * c) as usize + 1).min(self.rows);
        let w = x1 - x0;
        let mut f = Falling { site, x0, y0, w, full: Vec::new(), left: Vec::new(), give: Vec::new() };
        for y in y0..y1 {
            for x in x0..x1 {
                let p = q.to_local(vec2(x as f32 / c - HALF_W, y as f32 / c));
                let full = profile(&q, p);
                let left = rubble(&q, p);
                let n = 0.5 + 0.5 * noise(p.x * 0.30 + q.pos.x, p.y * 0.30, 3) + 0.25 * noise(p.x * 1.1, p.y * 1.1, 4);
                f.full.push(if full > 0.0 { ((q.base + full) * H_SCALE) as u16 } else { 0 });
                f.left.push(((q.base + left) * H_SCALE) as u16);
                f.give.push((n.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        return f
    }

    /// Move a falling building to `k` between standing (0) and heap (1).
    pub fn set_fall(&mut self, site: usize, k: f32) {
        let Some(at) = self.falling.iter().position(|f| return f.site == site) else { return };
        let f = &self.falling[at];
        let q = self.sites[site];
        let rows = f.full.len() / f.w;
        let drop = q.tall * k * k * H_SCALE;
        for j in 0..rows {
            for i in 0..f.w {
                let n = j * f.w + i;
                if f.full[n] == 0 {
                    continue;
                }
                let sink = drop * (0.75 + f.give[n] as f32 / 255.0 * 0.9);
                let dropped = (f.full[n] as f32 - sink).max(0.0) as u16;
                let v = dropped.max(f.left[n]);
                self.h[(f.y0 + j) * MAP_W + f.x0 + i] = if k >= 1.0 { f.left[n] } else { v };
            }
        }
        let area = [f.x0, f.x0 + f.w, f.y0, f.y0 + rows];
        if k >= 1.0 {
            self.falling.remove(at);
            self.state[site] = Built::Lies;
        }
        // The shadow reaches as far as the tower was tall.
        self.relight(area, true);
    }

    /// Heights in a block of cells changed:
    /// send the block again.
    /// `sky` says that they changed how open the sky is around them.
    /// That is only for the eye,
    /// so it is worked out later:
    /// see `open_skies`.
    pub(crate) fn relight(&mut self, area: [usize; 4], sky: bool) {
        self.find_tops(area);
        self.changed.push(area);
        if sky && !self.unseen && !self.skies.contains(&area) {
            self.skies.push(area);
        }
    }

    /// Work out how open the sky is around one of the blocks that changed,
    /// the one that waits longest.
    /// Gives the block,
    /// in cells,
    /// whose normals have to be sent again.
    pub fn open_skies(&mut self) -> Option<[usize; 4]> {
        if self.skies.is_empty() {
            return None;
        }
        let mut a = self.skies.remove(0);
        // What lies in it, or is nearly the same, goes along.
        self.skies.retain(|b| {
            let both = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])];
            let size = |area: &[usize; 4]| return (area[1] - area[0]) * (area[3] - area[2]);
            let along = size(&both) <= size(&a) + size(b) / 2;
            if along {
                a = both;
            }
            return !along
        });
        let pad = 11;
        let u = [(a[0] / CELLS).saturating_sub(pad), (a[1] / CELLS + pad).min(UNITS_W), (a[2] / CELLS).saturating_sub(pad), (a[3] / CELLS + pad).min(self.rows / CELLS)];
        self.open_sky(u[0], u[1], u[2], u[3]);
        return Some(u.map(|v| return v * CELLS))
    }
}

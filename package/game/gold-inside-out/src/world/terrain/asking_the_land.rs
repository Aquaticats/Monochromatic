//! The questions the game asks the land.
//!
//! What:
//!     The `Terrain` methods `length`,
//!     `solid`,
//!     `surface`,
//!     `slope`,
//!     `site_at`,
//!     `tinder`,
//!     `fresh` and `claim`:
//!     ground and water height,
//!     surface direction,
//!     which building is at a point,
//!     how well a spot burns,
//!     whether the land is untouched,
//!     and marking ground squares as a building's own.
//! Why:
//!     Planes,
//!     weapons,
//!     fires and building code need these read-only checks in every step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Terrain.prototype methods: length, solid, surface, slope, siteAt, tinder, fresh, claim
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Terrain`,
///     `Built`,
///     the map constants,
///     `HALF_W`,
///     `WATER` and `H_SCALE`.
/// Why:
///     Every method here reads the `Terrain` fields and converts between cells and world units with these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     Two names from `super::buildings`:
///     `Kind` is the enum of building kinds,
///     and `profile` gives a standing building's height above its base.
/// Why:
///     `site_at` checks whether a point is on a building footprint with `profile`,
///     and `claim` treats walls differently from other kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, profile } from './buildings';
/// ```
use super::super::buildings::{Kind, profile};
/// What:
///     `TreeState` is the enum in `super::scars` that says whether a tree is whole,
///     burnt or gone.
/// Why:
///     `tinder` counts only whole round or pine trees as burnable wood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TreeState } from './scars';
/// ```
use super::super::scars::TreeState;
/// What:
///     `super::noise::*` brings the deterministic noise helpers used here into scope:
///     `smoothstep` and `lerp`.
/// Why:
///     `solid` interpolates heights with `lerp` and `tinder` fades rock and sand in with `smoothstep`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lerp, smoothstep } from './noise';
/// ```
use super::super::noise::*;
/// What:
///     Three vector names from Bevy's math module:
///     `Vec2` is a point on the valley floor,
///     `Vec3` is a 3D direction,
///     and `vec2(x, y)` builds a flat point.
/// Why:
///     `solid`,
///     `surface`,
///     `slope` and `tinder` take `Vec2` points,
///     `slope` returns a `Vec3` normal,
///     and `claim` builds points with `vec2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; type Vec3 = [number, number, number]; function vec2(x: number, y: number): Vec2 { return [x, y]; }
/// ```
use bevy::math::{Vec2, Vec3, vec2};

/// What:
///     The `impl Terrain` block answers game questions about the land:
///     length,
///     solid and surface heights,
///     slope,
///     the building at a point,
///     how well a spot burns,
///     freshness and claiming ground squares.
/// Why:
///     These methods all read the `Terrain` arrays to answer what planes,
///     weapons and fires ask every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   length(): number; solid(p: Vec2): number; surface(p: Vec2): number; slope(p: Vec2): Vec3;
///   siteAt(p: Vec2): number | undefined; tinder(p: Vec2, half: number): [number, boolean];
///   fresh(): boolean; claim(i: number): void;
/// }
/// ```
impl Terrain {
    // --- Questions the game asks -------------------------------------------------------------

    /// Length of the grown land in units.
    pub fn length(&self) -> f32 {
        return (self.rows / CELLS) as f32
    }

    /// Height of the solid ground or building top.
    pub fn solid(&self, p: Vec2) -> f32 {
        let x = ((p.x + HALF_W) * CELLS as f32).clamp(0.0, MAP_W as f32 - 2.0);
        let y = (p.y * CELLS as f32).clamp(0.0, self.rows as f32 - 2.0);
        let (ix, iy) = (x as usize, y as usize);
        let (tx, ty) = (x - ix as f32, y - iy as f32);
        let at = |a: usize, b: usize| return self.h[b * MAP_W + a] as f32;
        let a = lerp(at(ix, iy), at(ix + 1, iy), tx);
        let b = lerp(at(ix, iy + 1), at(ix + 1, iy + 1), tx);
        return lerp(a, b, ty) / H_SCALE
    }

    /// Height of whatever a plane would hit,
    /// water included.
    pub fn surface(&self, p: Vec2) -> f32 {
        return self.solid(p).max(WATER)
    }

    /// Which way the surface faces at a spot,
    /// walls included.
    pub fn slope(&self, p: Vec2) -> Vec3 {
        /// What:
        ///     `D` is the distance in world units from the point to each of the four
        ///     height samples that make the slope.
        /// Why:
        ///     A small sample distance gives a local surface direction instead of a whole-hill average.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const D = 0.6;
        /// ```
        const D: f32 = 0.6;
        let gx = self.surface(p + Vec2::X * D) - self.surface(p - Vec2::X * D);
        let gy = self.surface(p + Vec2::Y * D) - self.surface(p - Vec2::Y * D);
        return Vec3::new(-gx, -gy, 2.0 * D).normalize()
    }

    /// The building at a spot,
    /// if the spot is on its footprint.
    pub fn site_at(&self, p: Vec2) -> Option<usize> {
        let x = (p.x + HALF_W + 0.5) as usize;
        let y = (p.y + 0.5) as usize;
        let id = *self.ids.get(y * UNITS_W + x.min(UNITS_W - 1))?;
        let i = (id as usize).checked_sub(1)?;
        let s = &self.sites[i];
        return (profile(s, s.to_local(p)) > 0.0).then_some(i)
    }

    /// How well a patch of ground burns,
    /// 1 for a meadow,
    /// and whether trees stand on it.
    /// Water,
    /// rock,
    /// sand,
    /// roads and stone do not burn.
    pub fn tinder(&self, p: Vec2, half: f32) -> (f32, bool) {
        let z = self.solid(p);
        if z < WATER + 0.9 || self.site_at(p).is_some() || self.roads.iter().any(|r| return r.distance(p) < 4.0) {
            return (0.0, false);
        }
        let rows = self.scars.tree_rows.len();
        let row = |y: f32| return ((y / 8.0).max(0.0) as usize).min(rows - 1);
        let trees = (row(p.y - half)..=row(p.y + half)).flat_map(|r| return &self.scars.tree_rows[r]).any(|&i| {
            let t = &self.trees[i as usize];
            return t.state == TreeState::Whole && t.shape < 2 && (t.p - p).abs().max_element() <= half
        });
        if trees {
            return (1.5, true);
        }
        let rock = self.low.rock[self.low.idx((p.x + HALF_W) as i32, p.y as i32)];
        let flat = self.slope(p).z;
        let sand = 1.0 - smoothstep(WATER + 0.9, WATER + 1.9, z);
        return ((1.0 - smoothstep(0.35, 0.65, rock)) * smoothstep(0.55, 0.75, flat) * (1.0 - 0.8 * sand), false)
    }

    /// As it was grown:
    /// no scars,
    /// nothing fallen and nothing new.
    pub fn fresh(&self) -> bool {
        return self.scars.is_empty() && self.falling.is_empty() && self.sites.iter().zip(&self.state).all(|(s, b)| return *b == if s.kind == Kind::Turret { Built::Planned } else { Built::Stands })
    }

    /// Mark the squares that a building stands on as its own.
    pub(super) fn claim(&mut self, i: usize) {
        let q = &self.sites[i];
        let reach = q.reach() + 1.0;
        for y in (q.pos.y - reach) as usize..=(q.pos.y + reach) as usize {
            for x in (q.pos.x + HALF_W - reach) as usize..=((q.pos.x + HALF_W + reach) as usize).min(UNITS_W - 1) {
                let p = vec2(x as f32 - HALF_W, y as f32);
                let l = q.to_local(p);
                let near = if q.kind == Kind::Wall { l.y.abs() < 8.5 } else { l.length() < reach };
                // Only where some part of the square is built on, so no stone is painted on grass.
                let built = || return (0..36).any(|k| return profile(q, q.to_local(p + vec2((k % 6) as f32, (k / 6) as f32) * 0.2 - 0.5)) > 0.0);
                if near && y < self.rows / CELLS && built() {
                    self.ids[y * UNITS_W + x] = i as u8 + 1;
                }
            }
        }
    }
}

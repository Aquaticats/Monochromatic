//! The shared numbers and records of the land.
//!
//! What:
//!     The map sizes `CELLS`,
//!     `MAP_W`,
//!     `UNITS_W`,
//!     `HALF_W`,
//!     `RING`,
//!     `VIEW_AHEAD`,
//!     `WATER`,
//!     `H_SCALE`,
//!     `SUN` and `HALF`,
//!     the `Terrain` resource with all it stores,
//!     the records `Tops`,
//!     `Built`,
//!     `Falling`,
//!     `Patch`,
//!     `Tex` and `Tree`,
//!     the colour helpers `hex` and `mix3`,
//!     and the tree height function `tree_height`.
//! Why:
//!     Every other terrain part builds on these definitions,
//!     so they sit in one file that none of the other parts import from each other,
//!     which keeps the terrain folder free of loops.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export the map constants, the Terrain store, its small record types and the colour helpers
//! ```

/// What:
///     `Same` is the trait that gives `f32` the deterministic `sine`,
///     `cosine`,
///     `arctangent` and `power` of this game.
/// Why:
///     The tree height curve uses `power`,
///     and the game must grow the same trees with the same shape on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.pow wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     `Site` is the record in `super::buildings` that places one building in the valley:
///     its kind,
///     position,
///     size,
///     base height and the rest the building formulas read.
/// Why:
///     The `Terrain` store keeps a list of the sites that stand on the land,
///     so every terrain part can read and change them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Site } from './buildings';
/// ```
use super::super::buildings::Site;
/// What:
///     `Road` is the record in `super::level` that describes one road:
///     its two end points and width.
/// Why:
///     `Terrain` keeps the valley's roads to flatten the land under them and to check what burns beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Road } from './level';
/// ```
use super::super::level::Road;
/// What:
///     `super::noise::*` brings the land noise functions into scope,
///     here `lerp` and `smoothstep` used by tree height and tree ground height.
/// Why:
///     The tree shapes blend between heights and finish at soft edges,
///     so they use the same noise helpers as the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lerp, smoothstep } from './noise';
/// ```
use super::super::noise::*;
/// What:
///     Two names from `super::scars`:
///     `Scars` is the record that indexes craters,
///     burnt ground and burnt trees by stretch of the valley,
///     and `TreeState` says whether a tree is whole,
///     burnt or gone.
/// Why:
///     `Terrain` holds the scar record and every tree stores its state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Scars, TreeState } from './scars';
/// ```
use super::super::scars::{Scars, TreeState};
/// What:
///     Two flat and 3D vector names from Bevy's math module:
///     `Vec2` is a point on the valley floor,
///     and `Vec3` is a 3D direction or colour.
/// Why:
///     A tree stands at a `Vec2` point,
///     and `SUN` and tree colours are `Vec3` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; type Vec3 = [number, number, number];
/// ```
use bevy::math::{Vec2, Vec3};
/// What:
///     `Resource` is Bevy's marker trait for a type stored as one world-wide resource.
/// Why:
///     `Terrain` is inserted once in the game world and changed by systems through `ResMut<Terrain>`,
///     so it derives `Resource`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Terrain extends Resource {}
/// ```
use bevy::prelude::Resource;
/// What:
///     `Arc` is a reference-counted pointer that several owners may share without copying its contents,
///     and it is thread-safe unlike its sibling `Rc`.
///     Its other sibling `Box` owns a single heap value.
/// Why:
///     The precomputed falling shapes are built on several threads and then shared read-only by the terrain,
///     so an `Arc<[Falling]>` can be handed out without cloning the array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared immutable reference; plain object references serve the same purpose.
/// ```
use std::sync::Arc;

/// Map cells per world unit.
pub const CELLS: usize = 4;
/// Map width in cells,
/// and in units.
pub const MAP_W: usize = 2048;
/// What:
///     `UNITS_W` is the width of the map in world units,
///     which is `MAP_W` divided by `CELLS`.
/// Why:
///     Positions,
///     plane distances and the small maps are measured in units,
///     while the height array is indexed in cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNITS_W = MAP_W / CELLS;
/// ```
pub const UNITS_W: usize = MAP_W / CELLS;
/// What:
///     `HALF_W` is half the map width in world units,
///     the x coordinate of the map's left edge.
/// Why:
///     A point `x` on the valley floor is stored in the height grid at column `x + HALF_W`,
///     so the grid starts at 0 and the valley is centred on zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF_W = UNITS_W / 2;
/// ```
pub const HALF_W: f32 = UNITS_W as f32 / 2.0;
/// Rows of the map that sit on the graphics card at once.
/// Must stay a power of two.
pub const RING: usize = 2048;
/// Land is grown this far past the last place a plane can reach,
/// to fill the view.
pub const VIEW_AHEAD: f32 = 330.0;
/// Height of the water surface.
pub const WATER: f32 = 4.0;
/// What:
///     `H_SCALE` is how many stored height units make one world unit:
///     256,
///     so a height is stored as 1/256ths of a unit.
/// Why:
///     The height map stores whole 16-bit numbers for speed,
///     and this scale converts them to and from the game's float heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const H_SCALE = 256;
/// ```
pub const H_SCALE: f32 = 256.0;
/// The light of the small map in the corner,
/// not normalised.
pub const SUN: Vec3 = Vec3::new(-0.62, -0.25, 0.62);

/// What:
///     `HALF` is half the map width in height cells,
///     which is also the number of colour samples across one row of the map.
/// Why:
///     Colours are stored two samples per world unit,
///     so one colour row is `HALF` samples wide and map columns are offset by `HALF`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF = MAP_W / 2;
/// ```
pub(crate) const HALF: usize = MAP_W / 2;

/// What:
///     `Low` is the coarse land grid:
///     one height and one rock value per world unit,
///     with a small margin around the map.
/// Why:
///     The fine height map is built from this coarse grid,
///     and rock and tree falloff read it again when painting and checking tinder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Low = { w: number; h: number[]; rock: number[] };
/// ```
#[derive(Clone)]
pub(super) struct Low {
    /// What:
    ///     `w` is the coarse grid's width in samples,
    ///     including the margin on both sides.
    /// Why:
    ///     `Low::idx` multiplies a row by this width to flatten the grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// w: number;
    /// ```
    pub(super) w: usize,
    /// What:
    ///     `h` is the coarse land height at each sample,
    ///     in world units.
    /// Why:
    ///     The fine height map interpolates ground heights from this grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// h: number[];
    /// ```
    pub(super) h: Vec<f32>,
    /// What:
    ///     `rock` is how rocky the land is at each sample,
    ///     from 0 to 1.
    /// Why:
    ///     Painting and height detail use rock amount to choose colour and bump shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rock: number[];
    /// ```
    pub(super) rock: Vec<f32>,
}
/// What:
///     `LM` is the margin in samples of `Low` on each side of the map.
/// Why:
///     The cubic height sampling looks one sample beyond a cell,
///     and the margin keeps that sample inside the coarse grid at the edges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LM = 2;
/// ```
pub(super) const LM: usize = 2; // margin of the coarse grid

/// What:
///     The `impl Low` block indexes the coarse land grid and samples its height at a point.
/// Why:
///     Every terrain part reads coarse heights and rock through the same two lookups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Low {
///   idx(x: number, y: number): number;
///   at(p: Vec2): number;
/// }
/// ```
impl Low {
    /// What:
    ///     `Low::idx` turns coarse grid coordinates `x` and `y` into one flat array index,
    ///     clamping them to the grid's margin.
    /// Why:
    ///     Height and rock arrays are flat,
    ///     and clamping keeps edge samples inside the grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// idx(x: number, y: number): number { const xi = clamp(x + LM, 0, this.w - 1); const hh = this.h.length / this.w; const yi = clamp(y + LM, 0, hh - 1); return yi * this.w + xi; }
    /// ```
    #[inline]
    pub(super) fn idx(&self, x: i32, y: i32) -> usize {
        let hh = self.h.len() / self.w;
        let xi = (x + LM as i32).clamp(0, self.w as i32 - 1) as usize;
        let yi = (y + LM as i32).clamp(0, hh as i32 - 1) as usize;
        return yi * self.w + xi
    }
    /// What:
    ///     `Low::at` samples the coarse land height at point `p` on the valley
    ///     floor by interpolating its four nearest grid samples.
    /// Why:
    ///     Tree placement and road leveling need the bare ground height at a point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(p: Vec2): number { const x = p.x + HALF_W; const y = p.y; const ix = Math.floor(x); const iy = Math.floor(y); const tx = x - ix; const ty = y - iy; return bilinear(this.h[this.idx(ix, iy)], ...); }
    /// ```
    pub(super) fn at(&self, p: Vec2) -> f32 {
        let (x, y) = (p.x + HALF_W, p.y);
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let (tx, ty) = (x - ix as f32, y - iy as f32);
        let a = lerp(self.h[self.idx(ix, iy)], self.h[self.idx(ix + 1, iy)], tx);
        let b = lerp(self.h[self.idx(ix, iy + 1)], self.h[self.idx(ix + 1, iy + 1)], tx);
        return lerp(a, b, ty)
    }
}

/// What:
///     `Terrain` is the Bevy resource that holds the whole grown valley:
///     heights,
///     colours,
///     open-sky values,
///     building ids and sites,
///     falling shapes,
///     top grid,
///     changed and repaint blocks,
///     the coarse land,
///     roads,
///     trees,
///     building states and scars.
/// Why:
///     One resource holds every fact about the land that gameplay and drawing read,
///     and every change goes through its methods so the height,
///     colour and sky data stay in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   rows: number; h: number[]; col: number[][]; ao: number[]; ids: number[]; sites: Site[];
///   changed: number[][]; repaint: number[][]; trees: Tree[]; state: Built[]; scars: Scars;
/// }
/// ```
#[derive(Resource, Clone)]
pub struct Terrain {
    /// Rows of cells in the whole stage.
    pub rows: usize,
    /// What:
    ///     `h` is the height map itself:
    ///     one unsigned 16-bit height per map cell,
    ///     in 1/256ths of a world unit.
    /// Why:
    ///     The shader and every terrain method read heights from this flat array,
    ///     and 16 bits per cell keeps the map small enough for the graphics card.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// h: Uint16Array;
    /// ```
    pub h: Vec<u16>,
    /// Colour and glow,
    /// two samples per unit.
    pub col: Vec<[u8; 4]>,
    /// How open the sky is above a spot.
    /// One sample per unit.
    pub ao: Vec<u8>,
    /// Blocks of cells around which the open sky has to be worked out again.
    pub(super) skies: Vec<[usize; 4]>,
    /// Which building stands here,
    /// plus one.
    /// One sample per unit.
    pub ids: Vec<u8>,
    /// Nobody looks:
    /// colours stay as they are.
    /// Test games run faster like that,
    /// and end the same.
    pub unseen: bool,
    /// What:
    ///     `sites` is the list of building sites in the valley,
    ///     each with its kind,
    ///     position,
    ///     size and base height.
    /// Why:
    ///     The land levels the ground under every site at start-up and checks the footprint of each one when painting,
    ///     so the terrain keeps them by index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sites: Site[];
    /// ```
    pub sites: Vec<Site>,
    /// Buildings that are falling right now.
    pub(super) falling: Vec<Falling>,
    /// How each building stands and lies,
    /// worked out before the game starts:
    /// a big one takes longer
    /// than a frame lasts.
    pub(super) shapes: Arc<[Falling]>,
    /// What:
    ///     `tops` is the coarse grid of highest land values for pilots,
    ///     stored in a `Tops` record.
    /// Why:
    ///     Pilots ask many times per step whether the land below them is high,
    ///     and this grid answers quickly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tops: Tops;
    /// ```
    pub(super) tops: Tops,
    /// Blocks that changed and must be sent again,
    /// as x0,
    /// x1,
    /// y0,
    /// y1 in cells.
    pub changed: Vec<[usize; 4]>,
    /// The same for blocks where only the colour changed,
    /// in half units.
    pub repaint: Vec<[usize; 4]>,
    /// The bare land and what grows on it,
    /// for working out heights again.
    pub(super) low: Low,
    /// What:
    ///     `seed` is the random seed the valley was grown from,
    ///     which came from the `Level`.
    /// Why:
    ///     Painting and regrowing details use the same seed as growing so the land looks the same every run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seed: number;
    /// ```
    pub(super) seed: u32,
    /// What:
    ///     `roads` is the list of the valley's roads,
    ///     each with its two ends and width.
    /// Why:
    ///     Painting draws wheel ruts along each road and tinder checks whether a point lies on one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// roads: Road[];
    /// ```
    pub(super) roads: Vec<Road>,
    /// What:
    ///     `trees` is the list of every tree,
    ///     crystal shard and boulder standing on the valley,
    ///     each with its shape and state.
    /// Why:
    ///     `world::scars` keeps the tree list to find trees near a blast and to paint burnt trees,
    ///     so it is visible in the world module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trees: Tree[];
    /// ```
    pub(crate) trees: Vec<Tree>,
    /// What:
    ///     `state` is one `Built` state per building site:
    ///     planned,
    ///     rising,
    ///     standing,
    ///     falling or lying.
    /// Why:
    ///     `world::scars` reads and changes building states to rebuild the land under a building,
    ///     so it is visible in the world module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state: Built[];
    /// ```
    pub(crate) state: Vec<Built>,
    /// What:
    ///     `scars` is the record of craters,
    ///     burnt ground and burnt trees left by the fight.
    /// Why:
    ///     The marks stay for the rest of the game and this resource owns them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scars: Scars;
    /// ```
    pub scars: Scars,
}

/// The highest land under a plane's wings,
/// on a coarse grid,
/// so that pilots can check many ways quickly.
#[derive(Clone, Default)]
pub(super) struct Tops {
    /// The land at each spot of the grid,
    /// and the highest near it.
    pub(super) raw: Vec<f32>,
    /// What:
    ///     `top` is the highest land near each grid spot,
    ///     the maximum over the surrounding spots a plane's wings reach.
    /// Why:
    ///     `Terrain::top` answers pilots from this smoothed grid instead of
    ///     checking many raw height samples every time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// top: number[];
    /// ```
    pub(super) top: Vec<f32>,
}
/// What:
///     `TOP_X` is the spacing of the top grid in world units along x.
/// Why:
///     `find_tops` and `top` convert a world x coordinate to a grid column by dividing by this spacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOP_X = 3;
/// ```
pub(super) const TOP_X: f32 = 3.0;
/// What:
///     `TOP_Y` is the spacing of the top grid in world units along y.
/// Why:
///     `find_tops` and `top` convert a world y coordinate to a grid row by dividing by this spacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOP_Y = 4;
/// ```
pub(super) const TOP_Y: f32 = 4.0;
/// What:
///     `TOP_HALF` is half the width the top grid covers in world units.
/// Why:
///     The grid is centred on zero x like the map,
///     so a world x is offset by this half width before dividing by `TOP_X`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOP_HALF = 63;
/// ```
pub(super) const TOP_HALF: f32 = 63.0;
/// What:
///     `TOPS` is how many columns the top grid has across the valley.
/// Why:
///     The top grid is stored as one flat array with `TOPS` columns per row,
///     so row offsets and column clamps use this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOPS = (TOP_HALF * 2 / TOP_X) + 1;
/// ```
pub(super) const TOPS: usize = (TOP_HALF * 2.0 / TOP_X) as usize + 1;

/// How a building stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Built {
    /// Not there yet:
    /// only the level ground for it.
    Planned,
    /// What:
    ///     `Rises` says the building is being built up from the ground.
    /// Why:
    ///     While a building rises its height is moved between the ground and its full shape,
    ///     so the land and the building's standing state must be told apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'rising'
    /// ```
    Rises,
    /// What:
    ///     `Stands` says the building is complete and at its full height.
    /// Why:
    ///     Only standing buildings claim their ground squares and count as targets,
    ///     so the symbol separates them from planned and falling ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'stands'
    /// ```
    Stands,
    /// What:
    ///     `Falls` says the building is collapsing under its own height.
    /// Why:
    ///     `set_fall` moves the collapsing shape from full to rubble while this state marks the site as in motion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'falls'
    /// ```
    Falls,
    /// What:
    ///     `Lies` says the building has fallen into a heap of rubble.
    /// Why:
    ///     A fallen building stays in the valley as a low rubble shape and this
    ///     state tells the land and gameplay that it is down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'lies'
    /// ```
    Lies,
}

/// What:
///     `Falling` is the working copy of one building while it rises or falls:
///     the block of map cells it covers,
///     its full height,
///     the height left under it and the per-cell give of a collapse.
/// Why:
///     Moving a building to an intermediate height changes only the cells in its block,
///     so the shapes and cell bounds are kept ready before the first frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Falling = { site: number; x0: number; y0: number; w: number; full: number[]; left: number[]; give: number[] };
/// ```
#[derive(Clone, Default)]
pub(super) struct Falling {
    /// What:
    ///     `site` is the index of the building site this moving shape belongs to.
    /// Why:
    ///     `set_rise` and `set_fall` find the moving shape in the falling list by matching this site number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// site: number;
    /// ```
    pub(super) site: usize,
    /// What:
    ///     `x0` and `y0` are the first map cell column and row of the building's block.
    /// Why:
    ///     Every cell of the block is written at `x0 + n % w` and `y0 + n / w` in the flat height array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// x0: number;
    /// ```
    pub(super) x0: usize,
    /// What:
    ///     `y0` is the first map cell row of the building's block.
    /// Why:
    ///     Together with `x0` it places every stored cell of the moving shape in the flat height array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// y0: number;
    /// ```
    pub(super) y0: usize,
    /// What:
    ///     `w` is the width in cells of the building's block.
    /// Why:
    ///     Cell number `n` is at row `n / w` and column `n % w`,
    ///     so this width turns one flat index into a block position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// w: number;
    /// ```
    pub(super) w: usize,
    /// What:
    ///     `full` is the building's full standing height at every cell of its block,
    ///     in stored height units,
    ///     with zero where the building has no wall.
    /// Why:
    ///     Rising sinks these heights into the ground and falling drops them to the rubble heights.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// full: number[];
    /// ```
    pub(super) full: Vec<u16>,
    /// What:
    ///     `left` is the ground height under the building at every cell of its block,
    ///     the height that remains when it is gone.
    /// Why:
    ///     A rising or falling building never sinks below what craters and trees left under its feet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// left: number[];
    /// ```
    pub(super) left: Vec<u16>,
    /// What:
    ///     `give` is a per-cell randomness byte from 0 to 255 used while a building falls.
    /// Why:
    ///     Adding this per-cell value makes the collapse uneven instead of the
    ///     whole building sinking as one flat block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// give: number[];
    /// ```
    pub(super) give: Vec<u8>,
}

/// A piece of map data on its way to the graphics card.
pub struct Patch {
    /// What:
    ///     `tex` says which of the map's textures this patch belongs to.
    /// Why:
    ///     The renderer picks the target image by this `Tex` value when it uploads the patch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tex: Tex;
    /// ```
    pub tex: Tex,
    /// What:
    ///     `mip` is the mip level of the smaller copy this patch belongs to,
    ///     with zero being the full-size image.
    /// Why:
    ///     The renderer uploads each patch to its matching mip level of the texture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mip: number;
    /// ```
    pub mip: u32,
    /// What:
    ///     `x` and `y` are where the patch starts in the map texture,
    ///     in cells of its mip level.
    /// Why:
    ///     The renderer writes the patch into the texture rectangle at this position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// x: number;
    /// ```
    pub x: u32,
    /// What:
    ///     `y` is the starting row of the patch in the map texture,
    ///     in cells of its mip level.
    /// Why:
    ///     The patch rectangle is placed at `(x, y)` in the texture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// y: number;
    /// ```
    pub y: u32,
    /// What:
    ///     `w` is the patch's width in texels of its mip level.
    /// Why:
    ///     The renderer needs the rectangle size to upload the patch rows correctly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// w: number;
    /// ```
    pub w: u32,
    /// What:
    ///     `h` is the patch's height in texels of its mip level.
    /// Why:
    ///     The renderer needs the rectangle height to upload the patch rows correctly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// h: number;
    /// ```
    pub h: u32,
    /// What:
    ///     `data` is the packed patch bytes,
    ///     in the texture format of `tex`.
    /// Why:
    ///     The renderer copies this byte buffer straight into the GPU texture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// data: Uint8Array;
    /// ```
    pub data: Vec<u8>,
}

/// What:
///     `Tex` names the six textures that carry the land to the graphics card:
///     height,
///     normal,
///     colour,
///     shade for one moment of the light,
///     shade for the next,
///     and building ids.
/// Why:
///     Each packed patch says which texture it belongs to so the renderer can route it to the right image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tex = 'Height' | 'Normal' | 'Colour' | 'ShadeA' | 'ShadeB' | 'Id';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tex {
    /// What:
    ///     `Height` is the texture of ground heights together with the highest corner of each cell.
    /// Why:
    ///     The ground shader marches rays against this height texture to find the land surface.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'Height'
    /// ```
    Height,
    /// What:
    ///     `Normal` is the texture of surface directions,
    ///     open-sky values and sharp edges.
    /// Why:
    ///     Its four channels tell the ground shader how to light each spot of the valley.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'Normal'
    /// ```
    Normal,
    /// What:
    ///     `Colour` is the texture of ground colours and glow.
    /// Why:
    ///     The ground shader reads the painted colours of the valley from this image,
    ///     one sample every half unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'Colour'
    /// ```
    Colour,
    /// Shadows for one moment of the light,
    /// and for the next.
    ShadeA,
    /// What:
    ///     `ShadeB` is the second shadow texture,
    ///     the one the light moves to next.
    /// Why:
    ///     The ground blends between the two shade textures as the sun turns,
    ///     so the shadows move smoothly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'ShadeB'
    /// ```
    ShadeB,
    /// What:
    ///     `Id` is the texture of building ids,
    ///     one sample per world unit.
    /// Why:
    ///     The ground shader paints windows and trim of buildings from the id at each spot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'Id'
    /// ```
    Id,
}

/// A tree,
/// a crystal shard or a boulder.
#[derive(Clone, Copy)]
pub struct Tree {
    /// What:
    ///     `p` is the tree's centre on the valley floor.
    /// Why:
    ///     Painting stamps its colour at this point and gameplay checks distance from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// p: Vec2;
    /// ```
    pub p: Vec2,
    /// What:
    ///     `z` is the ground height at the tree's centre.
    /// Why:
    ///     The tree's top starts from the ground and grows up by `tall`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// z: number;
    /// ```
    pub z: f32,
    /// What:
    ///     `r` is the tree's radius on the ground.
    /// Why:
    ///     Height and colour stamps fall off outside this radius and the terrain
    ///     uses it to touch only cells near the tree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// r: number;
    /// ```
    pub r: f32,
    /// What:
    ///     `tall` is how high the tree's shape rises above the ground.
    /// Why:
    ///     Tree height scales with this value and burnt trees keep a shorter part of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tall: number;
    /// ```
    pub tall: f32,
    /// 0 round tree,
    /// 1 pine,
    /// 2 crystal,
    /// 3 boulder.
    pub shape: u8,
    /// What:
    ///     `col` is the tree's colour in red,
    ///     green and blue channels from 0 to 1.
    /// Why:
    ///     Painting stamps this colour over the ground under and around the tree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// col: [number, number, number];
    /// ```
    pub col: [f32; 3],
    /// What:
    ///     `glow` is how much the tree's colour glows,
    ///     from 0 for an ordinary tree to 0.75 for a crystal.
    /// Why:
    ///     The colour texture stores glow beside colour so crystals shine in their own shade.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// glow: number;
    /// ```
    pub glow: f32,
    /// What:
    ///     `state` says whether the tree is whole,
    ///     burnt down to a spike,
    ///     or gone.
    /// Why:
    ///     Fires and blasts change the state and painting skips a tree that is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state: TreeState;
    /// ```
    pub state: TreeState,
}
/// What:
///     The `impl Tree` block builds a whole tree,
///     gives the tree as it stands now and measures the tree's height at a spot.
/// Why:
///     Tree records are made by the land grower and read by painting and the scar code,
///     so their small behaviour lives beside the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Tree {
///   static new(p: Vec2, z: number, r: number, tall: number, shape: number, col: [number, number, number], glow: number): Tree;
///   shown(): Tree | undefined;
///   over(q: Vec2, z: number): number;
/// }
/// ```
impl Tree {
    /// What:
    ///     `Tree::new` creates a whole tree at `p` with ground height `z`,
    ///     radius `r`,
    ///     height `tall`,
    ///     shape number `shape`,
    ///     colour `col` and glow `glow`.
    /// Why:
    ///     Every tree starts whole,
    ///     and this constructor keeps the caller from repeating the state field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(p, z, r, tall, shape, col, glow) { return { p, z, r, tall, shape, col, glow, state: 'Whole' }; }
    /// ```
    pub(super) fn new(p: Vec2, z: f32, r: f32, tall: f32, shape: u8, col: [f32; 3], glow: f32) -> Self {
        return Tree { p, z, r, tall, shape, col, glow, state: TreeState::Whole }
    }
    /// What stands there now,
    /// if anything.
    /// A burnt tree is a thin black spike.
    pub fn shown(&self) -> Option<Tree> {
        match self.state {
            TreeState::Whole => return Some(*self),
            TreeState::Burnt => return Some(Tree { r: (self.r * 0.36).max(0.55), tall: self.tall * 0.62, shape: 2, ..*self }),
            TreeState::Gone => return None,
        }
    }
    /// Height at a spot where the ground alone is `z` high.
    pub fn over(&self, q: Vec2, z: f32) -> f32 {
        let d = q.distance(self.p);
        let k = (0.5 - (d - self.r) / 0.30).clamp(0.0, 1.0);
        if k <= 0.0 { return z } else { return z.max(lerp(z, self.z + tree_height(self, d.min(self.r * 0.999)), k)) }
    }
}

/// What:
///     `hex` turns a 24-bit screen colour,
///     written as `0xRRGGBB`,
///     into red,
///     green and blue channels from 0 to 1.
/// Why:
///     Terrain painting and scars write colours in screen notation,
///     and the colour textures store float channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hex(s: number): [number, number, number] { return [(s >> 16) & 255, (s >> 8) & 255, s & 255].map(v => v / 255); }
/// ```
pub(crate) fn hex(s: u32) -> [f32; 3] {
    return [((s >> 16) & 255) as f32 / 255.0, ((s >> 8) & 255) as f32 / 255.0, (s & 255) as f32 / 255.0]
}
/// What:
///     `mix3` blends two colours `a` and `b` by share `t`,
///     clamped to 0 and 1,
///     channel by channel.
/// Why:
///     Terrain painting and scars blend ground colours with one helper so the same palette rules hold everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mix3(a: number[], b: number[], t: number): number[] { const k = Math.min(1, Math.max(0, t)); return a.map((v, i) => v + (b[i] - v) * k); }
/// ```
pub(crate) fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k = t.clamp(0.0, 1.0);
    return [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)]
}
/// What:
///     `tree_height` gives the height of tree `t` at distance `d` from its centre:
///     zero at or beyond the radius,
///     and a rounded,
///     pine or crystal curve inside it.
/// Why:
///     `Tree::over` uses this height to raise the ground under each tree,
///     so the land's surface follows the tree crowns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeHeight(t: Tree, d: number): number { const q = d / t.r; if (q >= 1) return 0; /* curve by t.shape */ }
/// ```
pub(super) fn tree_height(t: &Tree, d: f32) -> f32 {
    let q = d / t.r;
    if q >= 1.0 {
        return 0.0;
    }
    match t.shape {
        0 => return t.tall * (0.42 + 0.58 * (1.0 - q * q).sqrt()),
        1 => {
            // Three skirts, one above the other.
            let k = (1.0 - q) * 3.0;
            let st = (k.floor() + smoothstep(0.0, 0.8, k.fract()).max(0.0)) / 3.0;
            return t.tall * (0.16 + 0.84 * lerp(1.0 - q, st, 0.55))
        }
        2 => return t.tall * (1.0 - q).power(0.75).min(1.0),
        _ => return t.tall * (1.0 - q * q).power(0.7),
    }
}

//! Sizes,
//! layer limits and numbering of the larger pictures.
//!
//! What:
//!     The side of a large picture,
//!     the memory limits,
//!     the finer grids for the mine and the crystal,
//!     and the functions that turn a model and a view into a picture number and its three nearest views.
//! Why:
//!     The picture generator,
//!     the memory budget and the card upload read the same grid,
//!     so the numbering,
//!     sizes and view weights cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Constants and pure helpers that map a model and a view to a picture index and its view weights.
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     `PICTURES` and `Pic` from the picture table,
///     `Views` from `bake::models`,
///     and the Bevy prelude vector and math types.
/// Why:
///     The grid is computed from the picture table's columns and rows,
///     and its view layout is one of the bake views.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICTURES, Pic } from './pictures';
/// import type { Views } from '../bake/models';
/// ```
use super::*;

/// Side of the large pictures.
/// Four of half that size go on one layer as well.
pub(super) const SIDE: usize = 768;
/// The most layers on the card,
/// and the fewest that are worth it.
pub(super) const MOST: usize = 160;
/// What:
///     `FEWEST` is the smallest number of large-picture layers worth taking on the card.
/// Why:
///     Below this many layers the memory saved matters more than the sharper close-ups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEWEST = 32;
/// ```
pub(super) const FEWEST: usize = 32;
/// Sizes of each picture:
/// the full one,
/// half of it,
/// and so on.
pub(super) const MIPS: usize = 4;
/// The surface has half as many pixels along a side.
pub(super) const SURFACE_MIPS: usize = MIPS - 1;
/// From how many times the size of the picture that is there on,
/// a larger one is made.
pub(super) const WORTH: f32 = 1.12;

/// These have few pictures,
/// 33 degrees apart,
/// and fall to pieces between them:
/// spikes and rings leave no way to guess.
/// Up close they get four times as many.
const FINER: [Pic; 2] = [Pic::Mine, Pic::Crystal];

/// Columns and rows of the large pictures of a thing.
pub fn grid(model: usize) -> UVec2 {
    let n = UVec2::new(PICTURES[model].5, PICTURES[model].6);
    if FINER.iter().any(|p| return *p as usize == model) { return n * 2 - 1 } else { return n }
}
/// The number of each picture among all of them,
/// from this one of its kind on.
pub fn first(model: usize) -> usize {
    return (0..model).map(|m| return grid(m).element_product() as usize).sum()
}
/// What:
///     `fn views` reads the view layout number stored in the picture table's fifth slot
///     and turns it into the `Views` shape that the picture baker draws.
/// Why:
///     The bake step takes its camera layout as a `Views` value,
///     while the table stores one small number per model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function views(model: number): Views {
///   const n = grid(model);
///   if (PICTURES[model][4] === 0) return { kind: 'Chase', cols: n.x, rows: n.y };
///   if (PICTURES[model][4] === 1) return { kind: 'Above', n: n.x };
///   return { kind: 'Half', cols: n.x, rows: n.y };
/// }
/// ```
pub(super) fn views(model: usize) -> Views {
    let n = grid(model);
    match PICTURES[model].4 {
        0 => return Views::Chase { cols: n.x, rows: n.y },
        1 => return Views::Above { n: n.x },
        _ => return Views::Half { cols: n.x, rows: n.y },
    }
}

/// The three pictures of a thing that show when it is seen from `eye`,
/// in its own axes,
/// and how much each of them counts.
/// The shader does the same (see pictures.wgsl).
pub(super) fn seen(model: usize, mut eye: Vec3) -> [(UVec2, f32); 3] {
    let views = views(model);
    if model == Pic::Mine as usize && eye.z < 0.0 {
        eye = -eye;
    } else if !matches!(views, Views::Above { .. }) {
        eye.x = eye.x.abs();
    }
    let n = grid(model).as_vec2() - 1.0;
    let g = bake::place(views, eye) * n;
    let base = g.floor().min(n - 1.0);
    let t = g - base;
    let b = base.as_uvec2();
    let near = if t.x + t.y < 1.0 { (b, 1.0 - t.x - t.y, t.x, t.y) } else { (b + 1, t.x + t.y - 1.0, 1.0 - t.y, 1.0 - t.x) };
    let list = [(near.0, near.1), (b + UVec2::X, near.2), (b + UVec2::Y, near.3)];
    let sum: f32 = list.iter().map(|l| return l.1 * l.1).sum();
    return list.map(|(at, w)| return (at, w * w / sum))
}
/// What:
///     `fn which` turns one picture number into the model it belongs to,
///     its column and row in that model's grid,
///     by finding the last model whose first picture number is not past it.
/// Why:
///     The picture table stores all views of all models in one flat list,
///     and drawing or packing one picture needs its model and grid cell back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function which(view: number): [number, number, number] {
///   const model = PICTURES.findIndex((_, m) => m >= 0 && first(m) <= view); // searched from the end
///   const at = view - first(model);
///   const cols = grid(model).x;
///   return [model, at % cols, Math.floor(at / cols)];
/// }
/// ```
pub(super) fn which(view: usize) -> (usize, u32, u32) {
    let model = (0..PICTURES.len()).rev().find(|&m| return first(m) <= view).unwrap();
    let (at, cols) = ((view - first(model)) as u32, grid(model).x);
    return (model, at % cols, at / cols)
}

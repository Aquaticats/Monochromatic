//! Drawing one large picture and packing its pixels for the card.
//!
//! What:
//!     The `Made` record that holds one drawn picture's colour,
//!     surface,
//!     glow and depth data,
//!     and `make`,
//!     which draws one view at one side length and halves it through its mip levels.
//! Why:
//!     Every large picture is produced the same way whether it is drawn on a background thread
//!     or all at once for films and tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // make(all: Model[], view: number, side: number): Made
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     the picture limits `SIDE`,
///     `MIPS` and `SURFACE_MIPS` from `picture_grid`,
///     the grid helpers `views` and `which` from the same part,
///     and the picture helpers `squeeze`,
///     `halve` and `bake`.
/// Why:
///     Drawing needs the model and view behind a picture number,
///     then squeezes its colours and surface data into the card's texture formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SIDE, MIPS, SURFACE_MIPS, views, which } from './picture_grid';
/// import { squeeze } from './squeeze';
/// ```
use super::*;

/// One picture,
/// drawn and packed.
pub(super) struct Made {
    /// What:
    ///     `view` is the flat picture number this drawing belongs to.
    /// Why:
    ///     The finished picture is matched back to its `One` slot by this number.
    pub(super) view: usize,
    /// What:
    ///     `side` is the side length in pixels of the largest colour mip level that was drawn.
    /// Why:
    ///     The texture upload needs the side length to compute bytes per row and mip sizes.
    pub(super) side: usize,
    /// What:
    ///     `colour` is the squeezed colour data for every mip level of the picture.
    /// Why:
    ///     The colour texture upload copies these bytes directly to the graphics card.
    pub(super) colour: Vec<u8>,
    /// What:
    ///     `faces` is the squeezed data for which way the surface faces,
    ///     in block-compressed form for each mip level.
    /// Why:
    ///     The surface texture upload copies these bytes into its face channel.
    pub(super) faces: Vec<u8>,
    /// What:
    ///     `glow` is the squeezed surface data for how much each point glows,
    ///     in block-compressed form for each mip level.
    /// Why:
    ///     The surface texture upload copies these bytes into its glow channel.
    pub(super) glow: Vec<u8>,
    /// What:
    ///     `depth` is the signed 16-bit depth of every surface point for each mip level.
    /// Why:
    ///     The surface texture upload copies these bytes into its depth channel.
    pub(super) depth: Vec<u8>,
    /// The depths of its back and its front.
    pub(super) slab: Vec2,
}
/// Draw one picture.
pub(super) fn make(all: &[Model], view: usize, side: usize) -> Made {
    let (model, i, j) = which(view);
    let px = bake::draw_fast(&Model { views: views(model), ..all[model] }, i, j, side);
    let q8 = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let mut full: Vec<u8> = px.iter().flat_map(|p| return [q8(p.col.x), q8(p.col.y), q8(p.col.z), q8(p.a)]).collect();
    let (mut colour, mut w) = (Vec::with_capacity(side * side * 4 / 3), side);
    for m in 0..MIPS {
        if m > 0 {
            full = halve(&full, w, true);
            w /= 2;
        }
        colour.extend(squeeze::squeeze(&full, w));
    }
    drop(full);
    let mut skin = bake::surface(&px, side);
    // Finer than a 255th: a step of that size would shift a line by a pixel.
    let mut deep = bake::depth(&px, side);
    let (mut faces, mut glow, mut depth, mut surface_width) = (Vec::new(), Vec::new(), Vec::new(), side / 2);
    for m in 0..SURFACE_MIPS {
        if m > 0 {
            skin = halve(&skin, surface_width, false);
            deep = (0..surface_width * surface_width / 4).map(|k| return k / (surface_width / 2) * 2 * surface_width + k % (surface_width / 2) * 2).map(|k| return (deep[k] + deep[k + 1] + deep[k + surface_width] + deep[k + surface_width + 1]) * 0.25).collect();
            surface_width /= 2;
        }
        faces.extend(squeeze::parts(&skin, surface_width, &[0, 1]));
        glow.extend(squeeze::parts(&skin, surface_width, &[3]));
        depth.extend(deep.iter().flat_map(|d| return signed(*d).to_le_bytes()));
    }
    let slab = px.iter().filter(|p| return p.a > 0.0).fold(Vec2::new(1.0, -1.0), |s, p| return Vec2::new(s.x.min(p.depth), s.y.max(p.depth)));
    return Made { view, side, colour, faces, glow, depth, slab }
}
/// A 16-bit float with its sign.
fn signed(v: f32) -> u16 {
    return crate::world::terrain::half_float(v.abs()) | (v.is_sign_negative() as u16) << 15
}

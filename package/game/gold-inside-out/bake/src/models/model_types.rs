//! The shared types and small helpers of every model.
//!
//! What:
//!     The paint record `Paint`,
//!     the model record `Model` and the view list `Views`,
//!     plus `hex`,
//!     `p`,
//!     `g`,
//!     `best` and `line` used by every shape and paint function in the model parts.
//! Why:
//!     Every model part and the model catalogue agree on these few types and helpers,
//!     so they sit in one file that every other part can use without looping between the model files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Paint = { alb: Vec3; glow: number };
//! export type Model = { name: string; shape: (q: Vec3) => [number, number]; paint: (m: number, q: Vec3, n: Vec3) => Paint; views: Views };
//! export type Views = { kind: 'Chase'; cols: number; rows: number } | { kind: 'Above'; n: number } | { kind: 'Half'; cols: number; rows: number };
//! ```

/// Import the 3D vector type and constructor used by every paint and model.
/// What:
///     `glam` is a small and fast linear algebra crate for 2D and 3D vectors,
///     used widely in Rust graphics programs.
///     `Vec3` is a triple of 32-bit floats,
///     and `vec3(x, y, z)` builds one.
///     The sibling vector types are `Vec2` for two floats and `DVec3` for three 64-bit floats.
/// Why:
///     A paint stores a colour as three channels in a `Vec3`,
///     and `hex` builds that vector from one 24-bit screen colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector3, vec3 } from 'three';
/// ```
use glam::{Vec3, vec3};

/// What:
///     `Paint` says how one material number of a model looks at one surface point:
///     `alb` is its surface colour as three channels from 0 to 1,
///     and `glow` is how much light it gives off in its own colour,
///     from 0 to 1.
/// Why:
///     The ray walker calls a model's paint function at the point a ray hits,
///     and this record carries the colour and glow back to the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Paint = { alb: [number, number, number]; glow: number };
/// ```
#[derive(Clone, Copy)]
pub struct Paint {
    /// What:
    ///     `alb` is the surface colour (`albedo`) as red,
    ///     green and blue channels from 0 to 1,
    ///     stored as a `Vec3` rather than a `Vec2` or `DVec3` because a colour has three float channels.
    /// Why:
    ///     The paint function returns the colour of the surface before the renderer adds lighting and glow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// alb: Vector3;
    /// ```
    pub alb: Vec3,
    /// What:
    ///     `glow` is how strongly the surface shines in its own colour,
    ///     from 0 for a matte surface to 1 for a light.
    /// Why:
    ///     Glowing parts such as engines,
    ///     eyes and light veins are shaded differently from their surrounding colour,
    ///     and this stage needs the strength beside the colour.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Glow strength 0..1; the glow takes the surface colour.
    /// glow: number;
    /// ```
    /// Glow strength 0..1.
    /// The glow takes the surface colour.
    pub glow: f32,
}
/// What:
///     `Model` is the catalogue entry of one moving thing:
///     its name,
///     a function giving the distance and material number at a point,
///     a function giving the paint of a material at a point and surface direction,
///     and the `Views` directions its pictures are drawn from.
/// Why:
///     The picture program loops over these entries to draw every sheet,
///     and the game's close-up renderer uses the same shape and paint functions to draw larger pictures on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Model = { name: string; shape: (q: Vec3) => [number, number]; paint: (m: number, q: Vec3, n: Vec3) => Paint; views: Views };
/// ```
pub struct Model {
    /// What:
    ///     `name` is the model's lowercase name in the game,
    ///     such as `kestrel` or `golem`,
    ///     stored as a borrowed string literal that lives for the whole program.
    /// Why:
    ///     The `look` and `only` arguments of the picture program select models by this name,
    ///     and the table in `main.rs` writes it into the picture list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: &'static str,
    /// What:
    ///     `shape` is a function pointer to the model's signed-distance function:
    ///     given a point `q` it returns the distance to the surface and the material number at that point.
    /// Why:
    ///     The ray walker calls this function repeatedly along each ray,
    ///     so the catalogue stores a plain function pointer instead of a whole trait object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shape: (q: Vec3) => [number, number];
    /// ```
    pub shape: fn(Vec3) -> (f32, u8),
    /// What:
    ///     `paint` is a function pointer giving a material's colour and glow at a
    ///     surface point `q` with surface direction `n`.
    /// Why:
    ///     Once the ray walker reaches the surface it calls this function to know what the surface looks like;
    ///     keeping it beside `shape` lets one model file own both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paint: (m: number, q: Vec3, n: Vec3) => Paint;
    /// ```
    pub paint: fn(u8, Vec3, Vec3) -> Paint,
    /// What:
    ///     `views` says which directions this model is drawn from:
    ///     a chase grid behind the plane,
    ///     an above disc,
    ///     or the right half of an above disc.
    /// Why:
    ///     The picture program and the game's close-up renderer both need the
    ///     grid size to place and read each picture,
    ///     and models such as planes and mines use different grids.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// views: Views;
    /// ```
    pub views: Views,
}
/// What:
///     `Views` names the three ways a model's directions are laid out on its picture sheet:
///     `Chase` is a grid of roll angle by tail angle from behind and above,
///     `Above` is a disc of directions from above,
///     and `Half` is the right half of that disc for shapes that are symmetric.
/// Why:
///     The picture program loops over the grid size given here,
///     and the game's shader and close-up code turn a direction into a place on
///     that grid in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Views = { kind: 'Chase'; cols: number; rows: number } | { kind: 'Above'; n: number } | { kind: 'Half'; cols: number; rows: number };
/// ```
/// Which directions a model is drawn from.
#[derive(Clone, Copy)]
pub enum Views {
    /// What:
    ///     `Chase` draws the model from behind and above on a grid:
    ///     one axis is roll angle and the other is tail angle,
    ///     with `cols` and `rows` pictures.
    /// Why:
    ///     Planes and machines seen in flight are mostly seen from behind and above,
    ///     and this view keeps that half of the sky sharp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Chase'; cols: number; rows: number }
    /// ```
    /// Seen from behind and above:
    /// roll angle by tail angle.
    /// Only the right side is drawn;
    /// the game mirrors it for the left.
    Chase { /** How many roll angles the chase grid has across its width to set each column. */cols: u32, /** How many tail angles the chase grid has from low to high to set each row. */rows: u32 },
    /// What:
    ///     `Above` draws the model from every direction above on a disc of `n`
    ///     by `n` picture positions.
    /// Why:
    ///     Round targets such as mines and crystals are seen from every side as
    ///     they tumble,
    ///     so a full disc of directions shows them without gaps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Above'; n: number }
    /// ```
    /// Seen from anywhere above,
    /// on a disc of directions.
    Above { /** How many picture positions each side of the disc grid has to cover every direction above. */n: u32 },
    /// What:
    ///     `Half` draws only the right half of the above disc on a rectangular
    ///     grid of `cols` by `rows` pictures.
    /// Why:
    ///     Shapes that are the same on both sides need half the pictures,
    ///     and the game mirrors the right side to draw the left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Half'; cols: number; rows: number }
    /// ```
    /// The right half of that disc,
    /// for shapes that are the same on both sides.
    Half { /** How many directions across the right half disc the grid has to set each column. */cols: u32, /** How many tilt directions up the right half disc the grid has to set each row. */rows: u32 },
}

/// What:
///     `hex` turns a 24-bit screen colour,
///     written as `0xRRGGBB` in the model paint functions,
///     into a `Vec3` of red,
///     green and blue channels from 0 to 1.
/// Why:
///     Colours in this crate are chosen the way a painter writes screen colours,
///     and the renderer needs them as float channels;
///     one conversion keeps every model's palette in the same form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hex(s: number): Vec3 { return vec3((s >> 16) & 255, (s >> 8) & 255, s & 255).map(v => v / 255); }
/// ```
pub fn hex(s: u32) -> Vec3 {
    // Colours are written as screen colours; the sheets are stored the same way.
    return vec3(((s >> 16) & 255) as f32, ((s >> 8) & 255) as f32, (s & 255) as f32) / 255.0
}
/// What:
///     `p` builds a plain `Paint` from a 24-bit colour `c`,
///     with no glow.
/// Why:
///     Most surfaces are matte,
///     so this short constructor keeps the paint functions readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function p(c: number): Paint { return { alb: hex(c), glow: 0 }; }
/// ```
pub fn p(c: u32) -> Paint {
    return Paint { alb: hex(c), glow: 0.0 }
}
/// What:
///     `g` builds a glowing `Paint` from a 24-bit colour `c` and a glow strength `glow`.
/// Why:
///     Engines,
///     eyes and lit veins shine in their own colour,
///     so they need the same constructor with a glow amount beside the colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function g(c: number, glow: number): Paint { return { alb: hex(c), glow }; }
/// ```
pub fn g(c: u32, glow: f32) -> Paint {
    return Paint { alb: hex(c), glow }
}
/// What:
///     `best` picks the nearest shape from a list of `(distance, material)` pairs,
///     starting from a very large distance and material 0.
/// Why:
///     Every model shape unions its primitives with `min`,
///     and this fold is the one place that picks which material owns the nearest surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function best(list: [number, number][]): [number, number] { return list.reduce((a, b) => b[0] < a[0] ? b : a, [9e9, 0]); }
/// ```
pub fn best(list: &[(f32, u8)]) -> (f32, u8) {
    return list.iter().copied().fold((9e9, 0), |a, b| if b.0 < a.0 { return b } else { return a })
}
/// What:
///     `line` is true when coordinate `x` lies within `w` of zero,
///     which paints a band of that half-width across a surface.
/// Why:
///     Stripes,
///     panel seams and glowing lines are all bands of one coordinate,
///     and this tiny predicate keeps the paint functions short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function line(x: number, w: number): boolean { return Math.abs(x) < w; }
/// ```
pub fn line(x: f32, w: f32) -> bool {
    return x.abs() < w
}

//! The plain number blocks that the renderer hands to the shaders each frame.
//!
//! What:
//!     The limits on how many lights,
//!     beams and casters a frame may hold,
//!     the grid of land squares,
//!     and the four structs laid out to match the shader uniforms:
//!     `LightU`,
//!     `CasterU`,
//!     `SceneU` and `BuildingU`.
//! Why:
//!     The shaders read fixed-size arrays of these structs,
//!     so the numbers that size them and the field order must sit together in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // This module holds the limits and uniform-like record types shared with the shaders.
//! ```
// The libraries behind these derives write code that stands, for the compiler, at the place of our own lines:
// doc/troubleshooting/bevy-derives-for-shader-records-trip-two-clippy-rules.md.
// Renaming a field only moves the finding, so this file holds nothing but such records.
#![expect(clippy::shadow_reuse, reason = "ShaderType generates one `let` of the same name for each field and gives it the field's place")]

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here the math types `Vec4` and `UVec4` that the shader structs are built from.
/// Why:
///     The structs use those vector types in almost every field,
///     and Bevy re-exports them from the prelude for every module of a game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec4, UVec4 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ShaderType` is Bevy's derive macro for a struct whose fields are copied into a shader uniform buffer.
///     It lays the fields out in declaration order with the alignment GLSL and WGSL expect.
/// Why:
///     `LightU`,
///     `CasterU`,
///     `SceneU` and `BuildingU` cross from processor memory to the graphics card,
///     so their layout must match the shader declarations exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A decorator that marks a class as a packed struct for the GPU.
/// ```
use bevy::render::render_resource::ShaderType;

/// The most lamps one frame can hand to the shaders.
/// `SceneU::lights` holds this many and the shader loops over them.
pub const MAX_LIGHTS: usize = 128;
/// The most beams one frame can hand to the shaders.
/// `SceneU::beams` holds this many and other code clamps the count to it.
pub const MAX_BEAMS: usize = 2;
/// The land in view in squares of `GRID_CELL` units,
/// across and along.
/// The same numbers stand in common.wgsl.
pub(super) const GRID: (usize, usize) = (16, 22);
/// The side of one land square,
/// in game units.
/// It divides the ground the lamp grid covers into squares that `GRID` counts.
pub(super) const GRID_CELL: f32 = 20.0;
/// The most buildings one frame can mark as casting a shadow,
/// and the length of the shader's caster list.
pub const MAX_CASTERS: usize = 16;

/// What:
///     One lamp or beam as the shader reads it:
///     its place,
///     its colour,
///     and for a beam the direction and half-width that `way` carries.
/// Why:
///     The shader loops over an array of these in `SceneU` to light the land and draw beams,
///     so the processor packs each light into this fixed block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LightU = { pos: Vec4; col: Vec4; way: Vec4 };
/// ```
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct LightU {
    /// Where the light sits,
    /// with its radius in the fourth number.
    pub pos: Vec4,
    /// The colour of the light,
    /// with its strength in the fourth number.
    pub col: Vec4,
    /// Of a beam:
    /// where it points,
    /// and the cosine of half its width.
    pub way: Vec4,
}
/// What:
///     One building that casts a shadow,
///     as the shader reads it:
///     where it stands,
///     how it is turned,
///     and its shape.
/// Why:
///     `GroundMaterial` holds the list of casters as a shader buffer,
///     so each building needs one fixed block of four numbers per field group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CasterU = { pos: Vec4; rot: Vec4; model: Vec4 };
/// ```
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct CasterU {
    /// The building's place and width.
    pub pos: Vec4,
    /// How the building is turned,
    /// and the height its shadow reaches.
    pub rot: Vec4,
    /// What kind of building it is,
    /// and the sizes that shape its shadow.
    pub model: Vec4,
}
/// Everything the shaders need to know about this frame.
#[derive(ShaderType, Clone, Copy, Debug)]
pub struct SceneU {
    /// Where the camera is,
    /// with its field of view in the fourth number.
    pub cam: Vec4,
    /// Which way the camera looks,
    /// with the sideways jitter in the fourth number.
    pub fwd: Vec4,
    /// Which way is up for the camera,
    /// with the upward jitter in the fourth number.
    pub up: Vec4,
    /// The size of the picture being drawn,
    /// the window's shape,
    /// and the time of day.
    pub view: Vec4,
    /// The sun's direction,
    /// with the night share in the fourth number.
    pub sun: Vec4,
    /// The sun's colour,
    /// with the share that steady blending gives it.
    pub sun_col: Vec4,
    /// The colour of the sky,
    /// with a spare channel for the shader.
    pub sky_col: Vec4,
    /// The colour of the ground,
    /// with how much water is showing in the fourth number.
    pub gnd_col: Vec4,
    /// The colour of the haze,
    /// with how far it reaches.
    pub fog_col: Vec4,
    /// The colour of the lowest lamps,
    /// and how many lamps are lit.
    pub low_col: Vec4,
    /// The colour of the highest lamps,
    /// and the land brightness blend.
    pub high_col: Vec4,
    /// Four loose numbers the shaders read:
    /// a height bias,
    /// a height scale,
    /// the reflection steps,
    /// and the steady blend amount.
    pub misc: Vec4,
    /// How many beams,
    /// casters and other counted things this frame has.
    pub counts: UVec4,
    /// Where the lamp grid starts on the land,
    /// in game units.
    pub grid: Vec4,
    /// One entry per lamp,
    /// padded to `MAX_LIGHTS`.
    pub lights: [LightU; MAX_LIGHTS],
    /// One entry per beam,
    /// padded to `MAX_BEAMS`.
    pub beams: [LightU; MAX_BEAMS],
    /// One entry per shadow caster,
    /// padded to `MAX_CASTERS`.
    pub casters: [CasterU; MAX_CASTERS],
    /// Which lamps reach each square of the land,
    /// one bit per lamp in four 32-bit words per square.
    pub near: [UVec4; GRID.0 * GRID.1],
}
/// What:
///     `impl Default for SceneU` builds the all-zero frame that `..default()` fills in.
/// Why:
///     `compose` starts from this and overrides only the numbers that matter,
///     so a field added to `SceneU` needs no edit in every caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultSceneU(): SceneU { ... }
/// ```
impl Default for SceneU {
    /// What:
    ///     `default` returns a `SceneU` whose vectors are zero and whose arrays repeat the default light and caster.
    /// Why:
    ///     It is the base value for `compose`'s struct update syntax,
    ///     and `setup` stores it in a fresh material before the first frame is drawn.
    fn default() -> Self {
        let (v, l, c) = (Vec4::ZERO, LightU::default(), CasterU::default());
        return SceneU { cam: v, fwd: v, up: v, view: v, sun: v, sun_col: v, sky_col: v, gnd_col: v, fog_col: v, low_col: v, high_col: v, misc: v, counts: UVec4::ZERO, grid: v, lights: [l; MAX_LIGHTS], beams: [l; MAX_BEAMS], casters: [c; MAX_CASTERS], near: [UVec4::ZERO; GRID.0 * GRID.1] }
    }
}

/// What:
///     One building as the land shader sees it:
///     four groups of four numbers for its place,
///     look,
///     damage and night lights.
/// Why:
///     `send_buildings` writes one of these per standing site into a shader buffer,
///     so the shader can draw walls and lights without knowing the game's building types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildingU = { a: Vec4; b: Vec4; c: Vec4; d: Vec4 };
/// ```
#[derive(ShaderType, bytemuck::Pod, bytemuck::Zeroable, Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct BuildingU {
    /// Where the building stands,
    /// its base height and its height above that.
    pub a: Vec4,
    /// Its radius,
    /// rotation,
    /// kind and power.
    pub b: Vec4,
    /// Flash,
    /// ruin,
    /// heat and a per-building phase for the shader.
    pub c: Vec4,
    /// Neon amount,
    /// its night colour and the harm its hull has taken.
    pub d: Vec4,
}

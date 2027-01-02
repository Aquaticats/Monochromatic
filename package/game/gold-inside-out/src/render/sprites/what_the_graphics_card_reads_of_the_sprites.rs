//! The two records the graphics card reads to draw the sprites.
//!
//! What:
//!     `Quad` is one flat picture in the air as the shader reads it,
//!     and `SpriteMaterial` names every picture and list the shader has at hand.
//! Why:
//!     Their derives generate code that our clippy rules blame on the fields,
//!     so they stand in a file of their own,
//!     where the exception covers no other code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export interface Quad { pos: Vec4; rot: Vec4; col: Vec4; par: Vec4 }
//! export interface SpriteMaterial { scene: SceneU; sheet: Image; quads: StorageBuffer }
//! ```
// The libraries behind these derives write code that stands, for the compiler, at the place of our own lines:
// doc/troubleshooting/bevy-derives-for-shader-records-trip-two-clippy-rules.md.
// Renaming a field only moves the finding, so this file holds nothing but such records.
#![expect(clippy::shadow_reuse, reason = "ShaderType generates one `let` of the same name for each field and gives it the field's place")]
#![expect(clippy::disallowed_methods, reason = "AsBindGroup generates `buffer.write(...).unwrap()` and gives it the place of the derive")]

/// Import Bevy's everyday names.
///
/// What:
///     `Vec4`,
///     `Handle`,
///     `Image` and the `Asset` and `Clone` derives come from it.
/// Why:
///     Every field of the two records is one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Handle, type Image, type Vec4 } from 'bevy';
/// ```
use bevy::prelude::*;

/// What:
///     `TypePath` is Bevy's derive that gives a type a name the reflection and asset systems can quote.
/// Why:
///     `SpriteMaterial` is an `Asset`,
///     and Bevy identifies every asset type by its type path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A decorator that registers the class name for the asset system.
/// ```
use bevy::reflect::TypePath;

/// Import the two derives that turn a record into what the graphics card reads.
///
/// What:
///     `ShaderType` lays a record out as the shader expects it,
///     and `AsBindGroup` hands a record of pictures and buffers to the shader by number.
/// Why:
///     `Quad` needs the first and `SpriteMaterial` the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: in WebGPU you would fill an ArrayBuffer and call device.createBindGroup by hand.
/// ```
use bevy::render::render_resource::{AsBindGroup, ShaderType};

/// What:
///     `ShaderBuffer` is Bevy's handle type for a buffer of plain structs that a shader reads.
/// Why:
///     `SpriteMaterial` binds the sorted quad list as a read-only storage buffer named by a `Handle<ShaderBuffer>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShaderBuffer } from 'bevy';
/// ```
use bevy::render::storage::ShaderBuffer;

/// What:
///     `SceneU` is the block of per-frame camera,
///     light and colour numbers the sprite shader reads.
/// Why:
///     `SpriteMaterial` binds `SceneU` in its uniform slot so the sprite draw sees the same frame as the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SceneU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::super::SceneU;

/// What:
///     `Quad` is one sprite as the shader reads it:
///     where it sits and its size,
///     how it is turned,
///     its colour and opacity,
///     and four parameters that say which picture or effect it is.
/// Why:
///     `Sprites` pushes one `Quad` per drawn thing each frame,
///     and `send` writes the sorted list into the shader's storage buffer as these blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Quad = { pos: Vec4; rot: Vec4; col: Vec4; par: Vec4 };
/// ```
#[derive(ShaderType, bytemuck::Pod, bytemuck::Zeroable, Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct Quad {
    /// Its place in the world,
    /// with its radius in the fourth number.
    pub pos: Vec4,
    /// Its rotation,
    /// or for a line the direction to its end,
    /// with the effect-specific values.
    pub rot: Vec4,
    /// Its colour,
    /// with its opacity in the fourth number.
    pub col: Vec4,
    /// What kind of quad it is,
    /// its picture number or seed,
    /// and two values the shader reads per kind.
    pub par: Vec4,
}

/// What:
///     `SpriteMaterial` is the material that draws the sprite quads:
///     it binds the scene block,
///     the shade and grain maps,
///     the picture sheets and surface map,
///     the quad buffer,
///     the close-up pictures and buffers,
///     and the damage marks.
/// Why:
///     The sprite shader reads all of those to draw each quad,
///     so one material struct lists every binding its bind group needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SpriteMaterial {
///   scene: SceneU;
///   shadeA: Handle<Image>;
///   // ...the rest of the textures and buffers...
/// }
/// ```
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct SpriteMaterial {
    /// This frame's camera,
    /// lights and colours,
    /// at binding 0.
    #[uniform(0)]
    pub scene: SceneU,
    /// The first terrain shading map at binding 1,
    /// used to shade quads that stand on the land.
    #[texture(1)]
    pub shade_a: Handle<Image>,
    /// The second terrain shading map at binding 8,
    /// the shadow side of the range.
    #[texture(8)]
    pub shade_b: Handle<Image>,
    /// The tiled grain texture at binding 2,
    /// with its sampler at binding 3.
    #[texture(2)]
    #[sampler(3)]
    pub grain: Handle<Image>,
    /// The baked picture sheets as a texture array at binding 4.
    #[texture(4, dimension = "2d_array")]
    pub sheet: Handle<Image>,
    /// The surface normal and glow sheet as a texture array at binding 5,
    /// with the shared sampler at binding 6.
    #[texture(5, dimension = "2d_array")]
    #[sampler(6)]
    pub surface: Handle<Image>,
    /// The sorted quad list,
    /// read-only,
    /// at binding 7.
    #[storage(7, read_only)]
    pub quads: Handle<ShaderBuffer>,
    /// Larger pictures of what is close,
    /// and which of them are there:
    /// see closeups.rs.
    #[texture(9, dimension = "2d_array")]
    pub big: Handle<Image>,
    /// The face-direction maps of the close-up pictures at binding 10.
    #[texture(10, dimension = "2d_array")]
    pub big_faces: Handle<Image>,
    /// The glow maps of the close-up pictures at binding 14.
    #[texture(14, dimension = "2d_array")]
    pub big_glow: Handle<Image>,
    /// The depth maps of the close-up pictures at binding 13.
    #[texture(13, dimension = "2d_array")]
    pub big_depth: Handle<Image>,
    /// The list of which close-up picture is in each slot,
    /// read-only,
    /// at binding 11.
    #[storage(11, read_only)]
    pub closeups: Handle<ShaderBuffer>,
    /// The damage marks as a texture array at binding 12.
    #[texture(12, dimension = "2d_array")]
    pub marks: Handle<Image>,
}

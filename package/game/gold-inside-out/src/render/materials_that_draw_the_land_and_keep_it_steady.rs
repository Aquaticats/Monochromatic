//! The Bevy materials that the land and the steady-frame blend are drawn with,
//! and the handles of the shaders they name.
//!
//! What:
//!     Four shader handles (`ground`,
//!     `finish`,
//!     `steady` and `land`),
//!     `GroundMaterial` with its scene and land textures,
//!     `SteadyU` and `SteadyMaterial` that blend the land with the frame before,
//!     and `LandMaterial` that draws the finished land into the picture.
//! Why:
//!     Each material declares the texture,
//!     sampler and buffer bindings its shader reads,
//!     so the bindings and the struct that fills them belong in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Materials and shader handles for the ground, steady blend and completed land passes.
//! ```
// The libraries behind these derives write code that stands, for the compiler, at the place of our own lines:
// doc/troubleshooting/bevy-derives-for-shader-records-trip-two-clippy-rules.md.
// Renaming a field only moves the finding, so this file holds nothing but such records.
#![expect(clippy::shadow_reuse, reason = "ShaderType generates one `let` of the same name for each field and gives it the field's place")]
#![expect(clippy::disallowed_methods, reason = "AsBindGroup generates `buffer.write(...).unwrap()` and gives it the place of the derive")]

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Handle`,
///     `Image`,
///     `Vec4` and the derive `Asset`.
/// Why:
///     The material structs hold image and shader handles and vector fields,
///     and the prelude supplies their names without a long path each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Handle, Image, Vec4 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `TypePath` is Bevy's derive for giving a type a name the reflection and asset systems can quote.
/// Why:
///     `LandMaterial` is an `Asset`,
///     and Bevy identifies every asset type by its type path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A decorator that registers the class name for the asset system.
/// ```
use bevy::reflect::TypePath;
/// What:
///     `AsBindGroup` is Bevy's derive that turns a struct's annotated fields into shader bindings,
///     and `ShaderType` lays a plain struct out for a uniform buffer.
/// Why:
///     `GroundMaterial`,
///     `SteadyMaterial` and `LandMaterial` derive `AsBindGroup` to say which textures and buffers they bind,
///     and `SteadyU` derives `ShaderType` because it is the uniform block inside `SteadyMaterial`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Derive helpers that generate the GPU bind group and packed uniform layout.
/// ```
use bevy::render::render_resource::{AsBindGroup, ShaderType};
/// What:
///     `ShaderBuffer` is Bevy's handle type for a buffer of plain structs that a shader can read.
/// Why:
///     `GroundMaterial` binds the building list as a read-only storage buffer,
///     and a `Handle<ShaderBuffer>` is how the material names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Handle, ShaderBuffer } from 'bevy';
/// ```
use bevy::render::storage::ShaderBuffer;
/// What:
///     `ShaderRef` names a shader in a material as either a handle or a default.
/// Why:
///     `Material2d` asks each material which vertex and fragment shader it uses,
///     and the answer is a `ShaderRef`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShaderRef = Handle<Shader> | 'default';
/// ```
use bevy::shader::ShaderRef;
/// What:
///     `Material2d` is Bevy's trait for a material drawn on a flat 2D mesh.
/// Why:
///     `LandMaterial` implements it so Bevy's sprite and mesh pipeline draws the finished land quad with its shader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Material2d { vertexShader(): ShaderRef; fragmentShader(): ShaderRef; }
/// ```
use bevy::sprite_render::Material2d;

/// What:
///     `SceneU` is the per-frame block of lights,
///     camera and colours that `GroundMaterial` binds.
/// Why:
///     The ground shader needs the scene in its uniform slot,
///     and importing it here names the type of `GroundMaterial::scene`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SceneU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::SceneU;

/// What:
///     `GROUND_SHADER` is the fixed asset handle for the ground shader text that `DrawPlugin` inserts.
/// Why:
///     The material and the pipeline lookup refer to the shader by this handle,
///     and a fixed UUID lets them agree before any asset is loaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUND_SHADER = handle('shader', '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a01');
/// ```
pub(super) const GROUND_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a01");
/// What:
///     `FINISH_SHADER` is the fixed asset handle for the finishing shader text.
/// Why:
///     `finish.rs` and `DrawPlugin` both name the finishing shader through this handle,
///     so the inserted shader and the pipeline it feeds are the same asset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FINISH_SHADER = handle('shader', '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a02');
/// ```
pub(super) const FINISH_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a02");
/// What:
///     `STEADY_SHADER` is the fixed asset handle for the shader that blends two land frames.
/// Why:
///     `land.rs` builds its blend pipeline against this handle,
///     and `DrawPlugin` inserts the assembled WGSL text under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEADY_SHADER = handle('shader', '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a04');
/// ```
pub(super) const STEADY_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a04");
/// What:
///     `LAND_SHADER` is the fixed asset handle for the shader that draws the completed land quad.
/// Why:
///     `LandMaterial` asks for this shader in both its vertex and fragment stage,
///     and `DrawPlugin` inserts its text under the same handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAND_SHADER = handle('shader', '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a05');
/// ```
pub(super) const LAND_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a05");

/// What:
///     `GroundMaterial` is the material of the large ground quad:
///     it binds the per-frame `SceneU`,
///     the height,
///     normal,
///     colour,
///     shade and id maps,
///     the grain texture,
///     the building buffer,
///     the picture sheets and the damage marks.
/// Why:
///     The ground shader reads all of those to draw the land at the card's resolution,
///     so one material struct lists every binding its bind group needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GroundMaterial {
///   scene: SceneU;
///   height: Handle<Image>;
///   // ...the rest of the textures and buffers...
/// }
/// ```
#[derive(AsBindGroup, Clone)]
pub struct GroundMaterial {
    /// This frame's camera,
    /// lights and colours,
    /// at binding 0.
    #[uniform(0)]
    pub scene: SceneU,
    /// The land's height map,
    /// read as unsigned integers,
    /// at binding 1.
    #[texture(1, sample_type = "u_int")]
    pub(super) height: Handle<Image>,
    /// The land's normal map at binding 2.
    #[texture(2)]
    pub(super) normal: Handle<Image>,
    /// The land's colour map at binding 3.
    #[texture(3)]
    pub(super) colour: Handle<Image>,
    /// The first terrain shading map at binding 4.
    #[texture(4)]
    pub(super) shade_a: Handle<Image>,
    /// The second terrain shading map at binding 11,
    /// the shadow side of the range.
    #[texture(11)]
    pub(super) shade_b: Handle<Image>,
    /// The building and terrain id map,
    /// read as unsigned integers,
    /// at binding 5.
    #[texture(5, sample_type = "u_int")]
    pub(super) id: Handle<Image>,
    /// The tiled grain texture at binding 6,
    /// with its sampler at binding 7.
    #[texture(6)]
    #[sampler(7)]
    pub(super) grain: Handle<Image>,
    /// The list of buildings,
    /// read-only,
    /// at binding 8.
    #[storage(8, read_only)]
    pub(super) buildings: Handle<ShaderBuffer>,
    /// The baked picture sheets as a texture array at binding 9,
    /// with the shared sampler at binding 10.
    #[texture(9, dimension = "2d_array")]
    #[sampler(10)]
    pub(super) sheet: Handle<Image>,
    /// The damage marks as a texture array at binding 12.
    #[texture(12, dimension = "2d_array")]
    pub(super) marks: Handle<Image>,
}
/// This frame's camera and the last one's.
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct SteadyU {
    /// Where the camera is this frame.
    pub(super) cam: Vec4,
    /// Which way the camera looks this frame.
    pub(super) fwd: Vec4,
    /// Which way is up for the camera this frame.
    pub(super) up: Vec4,
    /// Where the camera was last frame.
    pub(super) was_cam: Vec4,
    /// Which way the camera looked last frame.
    pub(super) was_fwd: Vec4,
    /// Which way was up for the camera last frame.
    pub(super) was_up: Vec4,
    /// The blend share,
    /// the window's shape and the finished land's size.
    pub(super) b: Vec4,
}
/// What:
///     `SteadyMaterial` is the material of the steady-frame blend:
///     it binds this frame's raw land,
///     the last frame's raw land and the `SteadyU` block.
/// Why:
///     `land.rs` draws the blend with it so a pixel that moved a little keeps its old value from the frame before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SteadyMaterial { now: Handle<Image>; past: Handle<Image>; s: SteadyU; }
/// ```
#[derive(AsBindGroup, Clone)]
pub struct SteadyMaterial {
    /// This frame's raw land picture at binding 0.
    #[texture(0)]
    pub(super) now: Handle<Image>,
    /// The last frame's raw land picture at binding 1,
    /// with its shared sampler at binding 2.
    #[texture(1)]
    #[sampler(2)]
    pub(super) past: Handle<Image>,
    /// The two cameras and the blend share at binding 3.
    #[uniform(3)]
    pub(super) s: SteadyU,
}
/// What:
///     `LandMaterial` is the material of the quad that shows the finished land.
/// Why:
///     It binds one land picture and points both shader stages at `LAND_SHADER`,
///     so `land.rs` can swap the picture each frame without rebuilding the quad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LandMaterial { land: Handle<Image>; }
/// ```
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct LandMaterial {
    /// The finished land picture at binding 0.
    #[texture(0)]
    pub(super) land: Handle<Image>,
}
/// What:
///     `impl Material2d for LandMaterial` tells Bevy that both stages of this material use `LAND_SHADER`.
/// Why:
///     Without the trait implementation Bevy would not know which shader to build the pipeline from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // LandMaterial implements Material2d with vertexShader and fragmentShader both returning LAND_SHADER.
/// ```
impl Material2d for LandMaterial {
    /// What:
    ///     `vertex_shader` names the shader used to place the land quad on screen.
    /// Why:
    ///     The land quad covers the whole picture,
    ///     and `LAND_SHADER` carries both the vertex and the fragment code for it.
    fn vertex_shader() -> ShaderRef {
        return LAND_SHADER.into()
    }
    /// What:
    ///     `fragment_shader` names the shader used to fill the land quad's pixels.
    /// Why:
    ///     The same `LAND_SHADER` samples the finished land texture for each pixel.
    fn fragment_shader() -> ShaderRef {
        return LAND_SHADER.into()
    }
}

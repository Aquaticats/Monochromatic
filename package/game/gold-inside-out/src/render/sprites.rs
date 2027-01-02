//! Everything that moves,
//! glows or smokes:
//! flat quads drawn far to near over the land.
//!
//! The parts of this file,
//! in the order they build on each other:
//! `names_of_the_pictures_in_the_baked_sheets` names every picture and every shape of enemy fire;
//! `packing_the_sheets_the_way_the_graphics_card_reads_them` packs sheets into the blocks the card reads;
//! `cutting_small_pictures_of_planes_out_of_the_sheets_for_the_instruments` cuts the icons and loads the sheets;
//! `the_shader_tables_that_name_where_each_picture_sits_in_the_sheets` writes the picture tables as shader source;
//! and `one_numbered_mesh_holding_every_quad_and_the_order_they_are_drawn_in` builds the quad mesh and sorts this frame's quads by depth.

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Handle`,
///     `Shader`,
///     `Resource`,
///     `Image`,
///     `Vec4`,
///     `Vec3` and `Quat`.
/// Why:
///     The quad list and its material are built from those types,
///     and the prelude names them without a long path each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Handle, Shader, Resource, Image, Vec4, Vec3, Quat } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAssetUsages` says whether a picture is kept on the processor side,
///     on the card,
///     or both.
/// Why:
///     `unpack` decodes each baked sheet into a picture that lives only on the card,
///     since the compressed bytes are never needed again after upload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderAssetUsages } from 'bevy';
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     `CompressedImageFormats`,
///     `ImageSampler` and `ImageType` describe the formats a card can read,
///     how a picture is sampled,
///     and the file type of bytes handed to Bevy's image loader.
/// Why:
///     `unpack` decodes the baked WebP bytes with no compressed format,
///     and `Packing` asks the card's format set to pick its packing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompressedImageFormats, ImageSampler, ImageType } from 'bevy';
/// ```
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
/// What:
///     `MeshVertexBufferLayoutRef` is the vertex layout the mesh being drawn with a material provides.
/// Why:
///     `Material2d::specialize` takes it as a parameter so a material can choose a pipeline per vertex layout,
///     even though `SpriteMaterial` ignores it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MeshVertexBufferLayoutRef } from 'bevy';
/// ```
use bevy::mesh::MeshVertexBufferLayoutRef;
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
/// What:
///     `bevy::render::render_resource` holds the render pipeline and shader binding types:
///     `AsBindGroup`,
///     `ShaderType`,
///     `BlendState`,
///     `RenderPipelineDescriptor` and `SpecializedMeshPipelineError`.
/// Why:
///     `SpriteMaterial` derives `AsBindGroup`,
///     `Quad` derives `ShaderType`,
///     and `specialize` sets the blend state on the pipeline descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AsBindGroup, ShaderType, BlendState, RenderPipelineDescriptor } from 'bevy';
/// ```
use bevy::render::render_resource::*;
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
///     `AlphaMode2d` chooses how a 2D material blends with what is behind it,
///     `Material2d` is the trait for a 2D material,
///     and `Material2dKey` is the pipeline key passed to `specialize`.
/// Why:
///     `SpriteMaterial` implements `Material2d` and blends its quads with premultiplied alpha over the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AlphaMode2d, Material2d, Material2dKey } from 'bevy';
/// ```
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey};
/// What:
///     `marks` is the module that says what each picture of a machine is made of,
///     for the marks a fight leaves on it.
/// Why:
///     `Sprites::worn` checks `marks::stuff` on each picture before adding damage-mark bits to its quad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as marks from './marks.ts';
/// ```
use super::marks;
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
use super::SceneU;
/// What:
///     `use super::closeups;` makes the close-up module name visible to the shader-table part,
///     which asks it where each picture's larger copy sits.
/// Why:
///     The close-up module exists on every platform but Android,
///     so the binding carries the same platform condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as closeups from './closeups.ts';
/// ```
#[cfg(not(target_os = "android"))]
use super::closeups;
/// What:
///     `pictures` is the generated table of every baked picture's size and cell layout,
///     passed on so the sidecar test can compare the picture list with it.
/// Why:
///     `sprites_tests.rs` uses `use super::*` and names `pictures::PICTURES` and `pictures::LAYERS`,
///     which the test build gets through this binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pictures from './pictures.ts';
/// ```
#[cfg(test)]
use super::pictures;

/// What:
///     `names_of_the_pictures_in_the_baked_sheets` defines `Pic`,
///     `ALL` and `Fired`.
/// Why:
///     The quad list adds pictures and enemy shots by those names,
///     and other modules of the game import them from `sprites`.
pub use names_of_the_pictures_in_the_baked_sheets::{ALL, Fired, Pic};
/// What:
///     `packing_the_sheets_the_way_the_graphics_card_reads_them` holds the block packing of the sheets,
///     and `array_image` builds one picture with several layers from it.
/// Why:
///     The small pictures of the instruments,
///     the start of the renderer and `closeups.rs` build their pictures with it.
pub(crate) use packing_the_sheets_the_way_the_graphics_card_reads_them::array_image;
/// What:
///     `halve` makes the next smaller copy of a picture.
/// Why:
///     Only the close-up pictures need it outside that file,
///     and they are left out on Android,
///     where this line would bring in a name nobody uses.
#[cfg(not(target_os = "android"))]
pub(crate) use packing_the_sheets_the_way_the_graphics_card_reads_them::halve;
/// What:
///     `Packing` is the choice between computer blocks,
///     phone blocks and no packing.
/// Why:
///     `mod.rs`'s setup and `closeups.rs` ask for or compare the packing of the sheets.
pub use packing_the_sheets_the_way_the_graphics_card_reads_them::Packing;
/// What:
///     `with_mips` builds one picture's chain of smaller copies,
///     and `MIPS` is the number of copies in a sheet's mip chain,
///     passed on to the icon-cutting part.
/// Why:
///     `cut` calls `with_mips` to give an icon its four mip levels and `load_sheets` builds each sheet with `MIPS` levels.
use packing_the_sheets_the_way_the_graphics_card_reads_them::{MIPS, with_mips};
/// What:
///     `cutting_small_pictures_of_planes_out_of_the_sheets_for_the_instruments` cuts the small icons and decodes the sheets.
/// Why:
///     `mod.rs`'s setup calls `load_sheets` and `Icons` to fill the instruments and shop pictures,
///     and the interface looks its icons up through the `Icons` resource.
pub use cutting_small_pictures_of_planes_out_of_the_sheets_for_the_instruments::{Icons, load_sheets};
/// What:
///     `the_shader_tables_that_name_where_each_picture_sits_in_the_sheets` writes the picture tables as WGSL source.
/// Why:
///     `mod.rs`'s shader assembly calls `tables` to fill the `//TABLES` place in the shaders.
pub use the_shader_tables_that_name_where_each_picture_sits_in_the_sheets::tables;
/// What:
///     `one_numbered_mesh_holding_every_quad_and_the_order_they_are_drawn_in` builds the quad mesh,
///     spawns its entity and sorts each frame's quads by depth.
/// Why:
///     `mod.rs`'s setup and the plugin call `quad_mesh`,
///     `spawn` and `send`.
pub use one_numbered_mesh_holding_every_quad_and_the_order_they_are_drawn_in::{quad_mesh, send, spawn};

/// What:
///     `SPRITE_SHADER` is the fixed asset handle for the sprite shader text that `DrawPlugin` inserts.
/// Why:
///     `SpriteMaterial` and `DrawPlugin` refer to the shader by this handle,
///     and a fixed UUID lets them agree before any asset is loaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPRITE_SHADER = handle('shader', '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a03');
/// ```
pub const SPRITE_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a03");
/// Most quads on screen at once.
/// More than this are dropped,
/// farthest first.
pub const MAX_SPRITES: usize = 6000;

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

/// This frame's quads.
/// Refilled every frame.
#[derive(Resource, Default)]
pub struct Sprites {
    /// Every quad added so far this frame,
    /// in the order the systems added them.
    pub list: Vec<Quad>,
}

/// What:
///     `impl Sprites` gives one method per kind of thing the game draws,
///     each pushing a `Quad` with the right parameters for its effect.
/// Why:
///     Game systems add pictures,
///     glows and shots through these methods instead of writing the quad numbers themselves,
///     so each effect's encoding lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods that push quads for pictures, glows, smoke, streaks, rings and signs.
/// ```
impl Sprites {
    /// A pre-drawn picture.
    /// `flash` whitens it,
    /// `glow` scales its lamps.
    pub fn picture(&mut self, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, pic as u32 as f32, flash, glow) });
    }
    /// The same picture in the plain paint of a factory,
    /// with the number it stamped on it.
    /// 0 leaves it as it is.
    pub fn stamped(&mut self, number: u32, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, (pic as u32 + (number.min(999) << 6)) as f32, flash, glow) });
    }
    /// A picture of one of your planes in the enemy's paint:
    /// black and blood red.
    /// One that a factory built wears its plain paint and number instead.
    pub fn rival(&mut self, number: u32, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, (pic as u32 + (number.min(999) << 6) + (1 << 16)) as f32, flash, glow) });
    }
    /// The marks of the fight on every picture of a machine since the list was `from` long:
    /// the share of its hull that is gone,
    /// whether it is painted gold,
    /// and a number that gives it marks of its own.
    pub fn worn(&mut self, from: usize, harm: f32, gold: bool, own: u32) {
        let n = (harm.clamp(0.0, 1.0) * 31.0).ceil() as u32;
        for q in &mut self.list[from..] {
            if q.par.x == 0.0 && marks::stuff(ALL[q.par.y as usize & 63]) != marks::Stuff::None {
                q.par.y += ((n << 17) + ((gold as u32) << 22)) as f32;
                q.par.w += (own % 64 * 8) as f32;
            }
        }
    }
    /// A ball of light with a hot core.
    /// `core` is the share of the radius that is white.
    pub fn glow(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, core: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::ZERO, col: col.extend(a), par: Vec4::new(1.0, 0.0, core, 0.0) });
    }
    /// A soft ring of light around an explosion:
    /// the same glow kind with its core set to the full radius.
    pub fn halo(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::ZERO, col: col.extend(a), par: Vec4::new(1.0, 1.0, 0.0, 0.0) });
    }
    /// A puff of smoke that spins as it ages:
    /// `spin` turns it,
    /// `seed` gives its shape,
    /// `age` and `heat` fade and glow it.
    pub fn smoke(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, spin: f32, seed: f32, age: f32, heat: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::new(spin, 0.0, 0.0, 0.0), col: col.extend(a), par: Vec4::new(2.0, seed, age, heat) });
    }
    /// Smoke with fire in it that can burn hotter than wood does:
    /// `hue` goes from orange at 0 over white to blue at 1.
    pub fn flame(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, spin: f32, seed: f32, age: f32, heat: f32, hue: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::new(spin, hue, 1.0, 0.0), col: col.extend(a), par: Vec4::new(2.0, seed, age, heat) });
    }
    /// A tongue of fire that stands on a spot,
    /// `r` half as high as it is.
    pub fn tongue(&mut self, foot: Vec3, r: f32, seed: f32, a: f32) {
        self.list.push(Quad { pos: (foot + Vec3::Z * r * 0.72).extend(r), rot: Vec4::new(0.0, 0.0, 0.0, 1.0), col: Vec4::new(0.0, 0.0, 0.0, a), par: Vec4::new(2.0, seed, 0.0, 1.0) });
    }
    /// A line of light from `a` to `b`,
    /// brightest at `b`.
    pub fn streak(&mut self, a: Vec3, b: Vec3, w: f32, col: Vec3, alpha: f32, tail: f32) {
        self.list.push(Quad { pos: a.extend(w), rot: (b - a).extend(0.0), col: col.extend(alpha), par: Vec4::new(3.0, 0.0, tail, 0.0) });
    }
    /// A jagged bolt of lightning drawn straight from `a` to `b` in the shader:
    /// `w` sets its width and `alpha` its opacity.
    pub fn bolt(&mut self, a: Vec3, b: Vec3, w: f32, col: Vec3, alpha: f32) {
        self.list.push(Quad { pos: a.extend(w), rot: (b - a).extend(0.0), col: col.extend(alpha), par: Vec4::new(5.0, 0.0, 0.0, 0.0) });
    }
    /// A spreading ring that lies in the plane given by `rot`.
    pub fn ring(&mut self, pos: Vec3, r: f32, rot: Quat, col: Vec3, a: f32, thick: f32, seed: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: col.extend(a), par: Vec4::new(4.0, seed, thick, 0.0) });
    }
    /// The light that a swinging blade leaves behind, in the plane given by `rot`: straight ahead is its
    /// +y. The blade is at `angle` to the right of that, and the light goes back by `long` (radians).
    pub fn sweep(&mut self, pos: Vec3, r: f32, rot: Quat, angle: f32, long: f32, col: Vec3, a: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: col.extend(a), par: Vec4::new(8.0, angle, long, 0.37) });
    }
    /// A sign for the player.
    /// Flat ones lie on the land.
    pub fn mark(&mut self, shape: u32, pos: Vec3, r: f32, flat: bool, turn: f32, col: Vec3, a: f32, through: bool) {
        let rot = if flat { Vec4::from(Quat::from_rotation_z(turn)) } else { Vec4::new(turn, 0.0, 0.0, 0.0) };
        self.list.push(Quad { pos: pos.extend(r), rot, col: col.extend(a), par: Vec4::new(6.0, shape as f32, flat as u32 as f32, through as u32 as f32) });
    }
}

/// What:
///     `impl Sprites` for enemy fire adds shots and their ground shades.
/// Why:
///     Enemy shots are drawn with a different quad kind from explosions and lights,
///     so they have their own small set of methods on the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods that push quads for enemy shots and their shadows.
/// ```
impl Sprites {
    /// An enemy shot from tail to head:
    /// white heart,
    /// coloured ring,
    /// dark edge.
    /// `heart` is the share of the radius that is white.
    pub fn fired(&mut self, shape: Fired, tail: Vec3, head: Vec3, r: f32, col: Vec3, a: f32, heart: f32, spin: f32) {
        self.list.push(Quad { pos: tail.extend(r), rot: (head - tail).extend(0.0), col: col.extend(a), par: Vec4::new(SHOT, shape as u32 as f32, heart, spin) });
    }
    /// The shade of a shot on the land below it.
    pub fn shade(&mut self, pos: Vec3, r: f32, a: f32) {
        self.mark(4, pos, r, true, 0.0, Vec3::ZERO, a, false);
    }
}
/// The kind of quad that enemy shots use in the shader.
const SHOT: f32 = 7.0;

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
/// What:
///     `impl Material2d for SpriteMaterial` tells Bevy that both stages use `SPRITE_SHADER`,
///     that quads blend,
///     and that their pipeline multiplies colour by opacity.
/// Why:
///     Without the trait implementation and the premultiplied blend state,
///     the sprite shader's opacity would not combine as the quads expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SpriteMaterial implements Material2d with SPRITE_SHADER, alpha blending and a premultiplied blend state.
/// ```
impl Material2d for SpriteMaterial {
    /// What:
    ///     `vertex_shader` names the shader used to place each quad on screen.
    /// Why:
    ///     The sprite quads are flat shapes whose corners the vertex stage positions in the world.
    fn vertex_shader() -> ShaderRef {
        return SPRITE_SHADER.into()
    }
    /// What:
    ///     `fragment_shader` names the shader used to fill each quad's pixels.
    /// Why:
    ///     The same `SPRITE_SHADER` looks up the picture and effect for each pixel.
    fn fragment_shader() -> ShaderRef {
        return SPRITE_SHADER.into()
    }
    /// What:
    ///     `alpha_mode` returns `Blend`,
    ///     so a quad's opacity lets the land and other quads show through it.
    /// Why:
    ///     Smoke,
    ///     glows and broken machines are partly transparent,
    ///     so they cannot be drawn as opaque shapes.
    fn alpha_mode(&self) -> AlphaMode2d {
        return AlphaMode2d::Blend
    }
    /// What:
    ///     `specialize` adjusts Bevy's pipeline descriptor so every colour target blends with premultiplied alpha.
    /// Why:
    ///     The shader returns colour already multiplied by opacity so an opacity of zero simply adds light,
    ///     and that needs the premultiplied blend state on the pipeline.
    fn specialize(
        _: &bevy::sprite_render::Material2dPipeline,
        d: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(f) = &mut d.fragment {
            for t in f.targets.iter_mut().flatten() {
                // Colour already multiplied by opacity; opacity 0 simply adds light.
                t.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
            }
        }
        return Ok(())
    }
}

/// What:
///     `sheets!` is a macro that turns a list of sheet numbers into pairs of embedded WebP files,
///     one colour and one surface sheet per number.
/// Why:
///     The sheet count is fixed at compile time and the files are baked into the program,
///     so a macro writes the repeated `include_bytes!` calls instead of hand-listing every layer.
macro_rules! sheets {
    ($($n:literal)*) => { &[$((include_bytes!(concat!("../../assets/pictures/colour_", $n, ".webp")), include_bytes!(concat!("../../assets/pictures/surface_", $n, ".webp")))),*] };
}
/// What:
///     `Packed` is a borrowed slice of compressed picture bytes baked into the program.
/// Why:
///     Each sheet layer's colour and surface bytes live in the read-only binary,
///     and the loader only needs a view of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packed = Uint8Array; // read-only, lives in the binary
/// ```
type Packed = &'static [u8];
/// What:
///     `SHEETS` holds the colour and surface bytes of every baked sheet layer,
///     in sheet order.
/// Why:
///     `load_sheets` decodes one layer per thread from this fixed table.
const SHEETS: &[(Packed, Packed)] = sheets!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14);

/// What:
///     `unpack` decodes one baked WebP sheet into an image Bevy uploads to the card only.
/// Why:
///     The game bakes pictures as WebP to keep the repository small,
///     and the card needs raw pixels in a picture that does not keep a processor-side copy.
fn unpack(sheet: Packed) -> Vec<u8> {
    return Image::from_buffer(sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::RENDER_WORLD)
        .expect("a baked sheet")
        .data
        .expect("pixels")
}

/// What:
///     `names_of_the_pictures_in_the_baked_sheets` defines the picture list and the enemy-fire shapes.
/// Why:
///     Its names are the vocabulary that the quad list and the shader tables both speak.
mod names_of_the_pictures_in_the_baked_sheets;
/// What:
///     `packing_the_sheets_the_way_the_graphics_card_reads_them` holds the packing choice,
///     the mip chain and the mip cut that keeps the largest copy.
/// Why:
///     It turns decoded sheets into blocks the card reads and prepares the mip chain the icon cutter uses.
mod packing_the_sheets_the_way_the_graphics_card_reads_them;
/// What:
///     `cutting_small_pictures_of_planes_out_of_the_sheets_for_the_instruments` cuts each icon out of its sheet and loads the sheets in parallel.
/// Why:
///     The instruments and shop show small pictures of planes and coins,
///     and the loader needs the packing and mip helpers of the part before it.
mod cutting_small_pictures_of_planes_out_of_the_sheets_for_the_instruments;
/// What:
///     `the_shader_tables_that_name_where_each_picture_sits_in_the_sheets` writes the picture tables as WGSL text.
/// Why:
///     The shaders look pictures up by number and need the same table the processor uses.
mod the_shader_tables_that_name_where_each_picture_sits_in_the_sheets;
/// What:
///     `one_numbered_mesh_holding_every_quad_and_the_order_they_are_drawn_in` builds the quad mesh,
///     spawns the sprite entity and sorts each frame's quads by depth.
/// Why:
///     The sprite quads share one mesh with numbered corners,
///     and the shader draws them far to near in the order this part computes.
mod one_numbered_mesh_holding_every_quad_and_the_order_they_are_drawn_in;

/// What:
///     `tests` hosts the sidecar file `sprites_tests.rs`,
///     which checks the picture list against its generated table and times the sheet loader.
/// Why:
///     The picture table is generated from the baked sheets,
///     so a mismatch would index the wrong picture or name a plane wrongly.
#[cfg(test)]
#[path = "sprites_tests.rs"]
mod tests;

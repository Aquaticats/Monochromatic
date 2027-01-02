//! What the renderer builds once when the game starts and keeps for every frame after.
//!
//! What:
//!     `FinishU` (the numbers the finishing shader reads),
//!     `Stage` (the per-frame material,
//!     picture and buffer handles),
//!     `WorldCamera` and `ScreenCamera` markers,
//!     `FrameLook` (what other systems set for a frame's picture),
//!     `setup` (which creates the materials,
//!     pictures and cameras),
//!     `bloom` (the default glow shape) and `switch_glow` (which turns bloom off and on with the extra effect).
//! Why:
//!     Every per-frame system reads the handles and resources made here,
//!     so the one-time setup and the records it fills belong in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Startup resources, cameras and the one-time setup system for the renderer.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here the ECS types (`Commands`,
///     `ResMut`,
///     `Single`,
///     `Resource`),
///     the picture types (`Handle`,
///     `Image`,
///     `Assets`,
///     `Mesh`) and the 2D camera and mesh components.
/// Why:
///     `setup` touches most of the engine's everyday types at once,
///     and the prelude names them without a path each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Commands, ResMut, Single, Handle, Image, Assets } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ShaderBuffer` is Bevy's handle type for a buffer of plain structs that a shader reads.
/// Why:
///     `Stage` keeps the handle of the quad buffer and the building buffer that the per-frame systems overwrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShaderBuffer } from 'bevy';
/// ```
use bevy::render::storage::ShaderBuffer;
/// What:
///     `TextureFormat` names the pixel layout of a picture the renderer creates.
/// Why:
///     `setup` makes empty target pictures in the half-float,
///     float and 8-bit formats the shaders write to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextureFormat = 'rgba16float' | 'r32float' | 'rgba8unorm';
/// ```
use bevy::render::render_resource::TextureFormat;
/// What:
///     `CompressedImageFormatSupport` is the resource that says which compressed picture formats the graphics chip can read,
///     and `CompressedImageFormats` is the bit set it holds.
/// Why:
///     `setup` reads the resource and passes the bit set to `Packing::of`,
///     so the game picks BC,
///     ASTC or uncompressed sheets to match the card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompressedImageFormatSupport, CompressedImageFormats } from 'bevy';
/// ```
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats};
/// What:
///     `ImageSampler` chooses how a picture is read,
///     either Bevy's default or an explicit linear filter.
/// Why:
///     `setup` gives its resizable target pictures linear sampling so the land stays smooth at any window size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ImageSampler } from 'bevy';
/// ```
use bevy::image::ImageSampler;
/// What:
///     `Hdr` marks a camera whose target holds colour values brighter than white,
///     and `RenderTarget` says whether a camera draws to the window or to a picture of its own.
/// Why:
///     The world camera draws HDR into a picture of its own,
///     and `fit` resizes that target as the window changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hdr, RenderTarget } from 'bevy';
/// ```
use bevy::camera::{Hdr, RenderTarget};
/// What:
///     `NoFrustumCulling` lets a mesh be drawn even when its bounds fall outside the camera's view.
/// Why:
///     The land quad and the sprite mesh cover the picture by their shader rather than their bounds,
///     so Bevy must not cull them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NoFrustumCulling } from 'bevy';
/// ```
use bevy::camera::visibility::NoFrustumCulling;
/// What:
///     `Tonemapping` chooses how bright HDR colours are mapped to the screen.
/// Why:
///     The renderer maps colours itself,
///     so both cameras turn Bevy's automatic tonemapping off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tonemapping } from 'bevy';
/// ```
use bevy::core_pipeline::tonemapping::Tonemapping;
/// What:
///     `Bloom`,
///     `BloomCompositeMode` and `BloomPrefilter` are the components and choices of Bevy's glow effect.
/// Why:
///     `bloom` builds the glow settings the world camera starts with,
///     and `switch_glow` turns that component on and off as the glow extra changes strength.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bloom, BloomCompositeMode, BloomPrefilter } from 'bevy';
/// ```
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
/// What:
///     `ExtractComponent` is the derive that copies a marker component into the render world each frame.
/// Why:
///     `WorldCamera` and `ScreenCamera` mark the cameras whose data the finishing step reads in the render world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A decorator that copies a component to the render world every frame.
/// ```
use bevy::render::extract_component::ExtractComponent;
/// What:
///     `RenderApp` is the name of Bevy's separate render sub-app that the extract attribute targets.
/// Why:
///     `#[extract_app(RenderApp)]` on the two camera markers names that sub-app to copy them into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RenderApp = 'render-app';
/// ```
use bevy::render::RenderApp;
/// What:
///     `grain` is the module that makes the tiled grain picture.
/// Why:
///     `setup` adds `grain::grain_image()` to the picture assets and binds it to the ground material.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as grain from './grain.ts';
/// ```
use super::grain;
/// What:
///     `marks` is the module that makes the damage-mark picture array.
/// Why:
///     `setup` adds `marks::marks_image()` and binds it to the ground and sprite materials.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as marks from './marks.ts';
/// ```
use super::marks;
/// What:
///     `sprites` is the module of moving pictures,
///     which owns the sheet loader,
///     the packing choice,
///     the empty array picture and the sprite mesh and spawn helper.
/// Why:
///     `setup` calls those to load the sheets,
///     pick the card's packing and create the sprite mesh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sprites from './sprites.ts';
/// ```
use super::sprites;
/// What:
///     `Icons` is the resource holding the small plane and coin pictures cut from the sheets.
/// Why:
///     `setup` fills it with the icons that `sprites::load_sheets` cut so the instruments and shop can draw them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Icons } from './sprites.ts';
/// ```
use super::Icons;
/// What:
///     `Quad` and `SpriteMaterial` are the block a sprite quad fills and the material that draws the quad list.
/// Why:
///     `setup` creates the quad buffer with one `Quad::default()` and binds a fresh `SpriteMaterial` to the sprite mesh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Quad, SpriteMaterial } from './sprites.ts';
/// ```
use super::sprites::{Quad, SpriteMaterial};
/// What:
///     `make_textures` turns the terrain into the land's height,
///     normal,
///     colour,
///     shade and id pictures.
/// Why:
///     `setup` calls it once at startup to fill `GroundMaterial` with the pictures the ground shader samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeTextures } from './stream.ts';
/// ```
use super::stream::make_textures;
/// What:
///     `BuildingU` is the block one building fills in the land shader's building buffer.
/// Why:
///     `setup` creates the building buffer with one default `BuildingU` so the material has something to bind before the first frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BuildingU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::BuildingU;
/// What:
///     `SceneU` is the block of per-frame camera,
///     light and colour numbers the ground shader reads.
/// Why:
///     `setup` fills a fresh `GroundMaterial` and `SpriteMaterial` with `SceneU::default()` before `compose` writes the first real frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SceneU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::SceneU;
/// What:
///     `GroundMaterial` is the material of the large ground quad and holds the per-frame scene block.
/// Why:
///     `setup` creates one in the asset table and keeps it in `Stage` so `compose` can replace its scene each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GroundMaterial } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::GroundMaterial;
/// What:
///     `LandMaterial` is the material of the quad that shows the finished land.
/// Why:
///     `setup` registers it in the asset table and spawns the land quad with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LandMaterial } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::LandMaterial;
/// What:
///     `Extras` is the resource holding how strongly the optional effects are showing.
/// Why:
///     `switch_glow` scales the bloom intensity by `Extras::glow` and removes or inserts the bloom component as it crosses zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Extras } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use super::Extras;
/// What:
///     `SmallPictures` is the marker resource the player sets to ask for smaller picture sheets.
/// Why:
///     `setup` checks for it and asks `sprites::load_sheets` for the half-size sheets when it is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SmallPictures } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use super::SmallPictures;
/// What:
///     `WORLD_LAYER` and `SCREEN_LAYER` are the two camera visibility layers the renderer uses.
/// Why:
///     `setup` puts the world camera and the land quad on the world layer and the screen camera on the screen layer,
///     so each camera sees only its own things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORLD_LAYER = layer(1);
/// const SCREEN_LAYER = layer(0);
/// ```
use super::{WORLD_LAYER, SCREEN_LAYER};

/// What:
///     `Stage` is the resource holding the handles and sizes every per-frame renderer system needs:
///     the ground material,
///     the raw,
///     far and held land pictures,
///     the land material handle,
///     and the building,
///     sprite and quad buffer handles.
/// Why:
///     `setup` creates them once and Bevy passes the same `Stage` to `fit`,
///     `compose`,
///     `send_buildings`,
///     `sprites::send` and the close-up step,
///     so those systems share one place to find what they draw with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Stage { ground: GroundMaterial; raw: Handle<Image>; /* ... */ }
/// ```
#[derive(Resource)]
pub struct Stage {
    /// The ground material whose scene block `compose` replaces each frame.
    pub(super) ground: GroundMaterial,
    /// The land as this frame sees it,
    /// and how far each square of its pixels can see.
    pub(super) raw: Handle<Image>,
    /// The far map that tells how far each square of land can see.
    pub(super) far: Handle<Image>,
    /// The finished land:
    /// one holds the last frame,
    /// the other gets this one,
    /// by turns.
    pub(super) held: [Handle<Image>; 2],
    /// The handle of the land material that draws the finished land quad.
    pub(super) land: Handle<LandMaterial>,
    /// The shader buffer holding the building list.
    pub buildings: Handle<ShaderBuffer>,
    /// The material that draws the sprite quads.
    pub sprites: Handle<SpriteMaterial>,
    /// The shader buffer holding this frame's sorted sprite quads.
    pub quads: Handle<ShaderBuffer>,
    /// Size of the finished picture,
    /// and of the land in it.
    pub(super) full: UVec2,
    /// The size the land itself is drawn at,
    /// smaller than the window when the picture scale is below one.
    pub(super) small: UVec2,
}

/// What:
///     `WorldCamera` marks the camera that draws the land into a picture of its own.
/// Why:
///     `fit` resizes that camera's target picture,
///     `switch_glow` finds it by this marker to change its bloom,
///     and the finishing step reads its extracted data in the render world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An empty component used to tag the world camera.
/// ```
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct WorldCamera;
/// What:
///     `ScreenCamera` marks the camera that draws the sprites and the interface to the window.
/// Why:
///     `fit` changes that camera's viewport to keep the picture between the bars,
///     and the finishing step reads the window picture through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An empty component used to tag the screen-facing camera.
/// ```
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct ScreenCamera;

/// What:
///     `setup` runs once at startup and builds everything the renderer draws with:
///     loads the picture sheets into the icon list,
///     creates the land textures,
///     the grain and mark pictures,
///     the building,
///     sprite quad and close-up buffers,
///     the materials,
///     and the two cameras,
///     then inserts the texture resources and the `Stage` resource.
/// Why:
///     Bevy systems that run each frame expect those resources and cameras to exist before they first run,
///     and a startup system is the one place that creates them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setup(commands: Commands, icons: ResMut<Icons>, images: ResMut<Assets<Image>>, ...): void {
///   // load sheets, create materials and spawn cameras
/// }
/// ```
#[allow(clippy::too_many_arguments)]
pub fn setup(
    mut commands: Commands,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lands: ResMut<Assets<LandMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
    small: Option<Res<SmallPictures>>,
    packs: Option<Res<CompressedImageFormatSupport>>,
) {
    let packing = sprites::Packing::of(packs.map_or(CompressedImageFormats::NONE, |p| return p.0));
    // A phone whose chip reads no packed pictures gets them at half size.
    let half_size = small.is_some() || cfg!(target_os = "android") && packing == sprites::Packing::None;
    let (sheet, surface, cut) = sprites::load_sheets(half_size, packing);
    info!("Pictures: {}, {packing:?} packing", if half_size { "half size" } else { "full size" });
    icons.fill(cut, &mut images);
    let (sheet_handle, surface_handle) = (images.add(sheet), images.add(surface));
    let quads = buffers.add(ShaderBuffer::from(vec![Quad::default(); 1]));
    let tex = make_textures(&mut images);
    let grain = images.add(grain::grain_image());
    let marks = images.add(marks::marks_image());
    let buildings = buffers.add(ShaderBuffer::from(vec![BuildingU::default(); 1]));
    let mut sheet_of = |format: TextureFormat| {
        let mut i = Image::new_target_texture(64, 36, format, None);
        // Nothing to copy to the card: that would take a while at every change of the size.
        i.data = None;
        i.copy_on_resize = false;
        i.sampler = ImageSampler::linear();
        return images.add(i)
    };
    let half = TextureFormat::Rgba16Float;
    let (raw, held, far) = (sheet_of(half), [sheet_of(half), sheet_of(half)], sheet_of(TextureFormat::R32Float));
    let ground = GroundMaterial {
        scene: SceneU::default(),
        height: tex.height.clone(),
        normal: tex.normal.clone(),
        colour: tex.colour.clone(),
        shade_a: tex.shade[0].clone(),
        shade_b: tex.shade[1].clone(),
        id: tex.id.clone(),
        grain: grain.clone(),
        buildings: buildings.clone(),
        sheet: sheet_handle.clone(),
        marks: marks.clone(),
    };
    // Nothing there yet.
    let mut none = || return images.add(sprites::array_image(vec![0; 4], 1, 1, 1, TextureFormat::Rgba8Unorm));
    let (big, big_faces, big_glow, big_depth, closeups) = (none(), none(), none(), none(), buffers.add(ShaderBuffer::from(vec![UVec2::ZERO; 1])));
    let pic = pics.add(SpriteMaterial { scene: SceneU::default(), shade_a: tex.shade[0].clone(), shade_b: tex.shade[1].clone(), grain, marks, sheet: sheet_handle, surface: surface_handle, quads: quads.clone(), big, big_faces, big_glow, big_depth, closeups });
    sprites::spawn(&mut commands, meshes.add(sprites::quad_mesh()), pic.clone());
    let quad = meshes.add(Rectangle::default());
    let land = lands.add(LandMaterial { land: held[1].clone() });
    // It draws into pictures of its own, and the finishing step reads them from there. The land covers all
    // of it, so nothing has to be wiped first.
    let full = UVec2::new(64, 36);
    commands.spawn((Camera2d, Camera { order: -1, clear_color: ClearColorConfig::None, ..default() }, RenderTarget::None { size: full }, Hdr, Msaa::Off, Tonemapping::None, bloom(), WorldCamera, WORLD_LAYER));
    commands.spawn((Mesh2d(quad), MeshMaterial2d(land.clone()), NoFrustumCulling, WORLD_LAYER));
    commands.spawn((
        Camera2d,
        Camera { order: 0, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        Msaa::Off,
        Tonemapping::None,
        IsDefaultUiCamera,
        ScreenCamera,
        SCREEN_LAYER,
    ));
    commands.insert_resource(tex);
    commands.insert_resource(Stage { ground, raw, far, held, land, buildings, sprites: pic, quads, full, small: full });
}

/// What:
///     `bloom` returns the glow settings the world camera uses:
///     a soft threshold,
///     a low boost and additive compositing.
/// Why:
///     `setup` inserts these as the camera's starting bloom and `switch_glow` scales their intensity with the glow extra.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bloom(): Bloom {
///   return new Bloom({ intensity: 0.13, ... });
/// }
/// ```
fn bloom() -> Bloom {
    return Bloom {
        intensity: 0.13,
        low_frequency_boost: 0.25,
        low_frequency_boost_curvature: 0.6,
        high_pass_frequency: 0.65,
        prefilter: BloomPrefilter { threshold: 1.25, threshold_softness: 0.4 },
        composite_mode: BloomCompositeMode::Additive,
        ..Bloom::NATURAL
    }
}
/// What:
///     `switch_glow` turns the world camera's bloom down as `Extras::glow` falls,
///     removing the component at zero and adding it back when glow returns.
/// Why:
///     A card that cannot keep up with glow should skip the bloom pass entirely instead of drawing an invisible one,
///     and choosing to remove the component keeps the off cost at zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchGlow(commands: Commands, x: Res<Extras>, cam: Query<[Entity, Bloom?]>): void {
///   // add, update or remove the Bloom component to match x.glow
/// }
/// ```
pub(super) fn switch_glow(mut commands: Commands, x: Res<Extras>, mut cam: Query<(Entity, Option<&mut Bloom>), With<WorldCamera>>) {
    for (e, has) in &mut cam {
        let want = Bloom { intensity: bloom().intensity * x.glow, ..bloom() };
        match has {
            Some(mut b) if x.glow > 0.0 => b.intensity = want.intensity,
            Some(_) => {
                commands.entity(e).remove::<Bloom>();
            }
            None if x.glow > 0.0 => {
                commands.entity(e).insert(want);
            }
            None => {}
        }
    }
}

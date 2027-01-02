//! Larger pictures of what comes close.
//! A plane covers up to 700 pixels of a 4K screen,
//! and the pictures
//! that come with the game are 384 wide,
//! those of enemies 192.
//! Larger ones of every plane from every side would make the program four times as big,
//! so the computer draws them here from the same shapes:
//! only the sides that are seen right now,
//! one by one,
//! on threads that step back for everything else.
//! Until a large one is there,
//! the small one is shown,
//! and then one turns softly into the other.
//!
//! The parts under `src/render/closeups/`,
//! each built on the ones before it:
//! `picture_grid.rs` holds the picture sides,
//! layer limits,
//! grid and view numbering;
//! `picture_memory.rs` holds the byte size of a layer and the layer budget;
//! `drawn_picture.rs` holds the record of one drawn picture and the drawing itself;
//! `background_painting.rs` holds the drawing queue and worker loop;
//! `closeup_state.rs` holds the per-picture state,
//! layer slots,
//! place allocator and summary;
//! `sending_pictures.rs` holds the queue that carries finished pictures to the card;
//! `choosing_pictures.rs` holds the system that chooses,
//! queues and accepts pictures.

/// What:
///     `mod picture_grid;` declares the close-up part `picture_grid.rs` under `src/render/closeups/`.
/// Why:
///     The picture side lengths,
///     layer limits and view numbering shared by every other part.
mod picture_grid;
/// What:
///     `mod picture_memory;` declares the close-up part `picture_memory.rs` under `src/render/closeups/`.
/// Why:
///     The layer byte count and the number of layers the card can hold.
mod picture_memory;
/// What:
///     `mod drawn_picture;` declares the close-up part `drawn_picture.rs` under `src/render/closeups/`.
/// Why:
///     The record of one drawn picture and the function that draws and packs it.
mod drawn_picture;
/// What:
///     `mod background_painting;` declares the close-up part `background_painting.rs` under `src/render/closeups/`.
/// Why:
///     The shared queue and worker loop that draw pictures off the frame.
mod background_painting;
/// What:
///     `mod closeup_state;` declares the close-up part `closeup_state.rs` under `src/render/closeups/`.
/// Why:
///     The resources,
///     per-picture state,
///     layer slots,
///     place allocator and summary text.
mod closeup_state;
/// What:
///     `mod sending_pictures;` declares the close-up part `sending_pictures.rs` under `src/render/closeups/`.
/// Why:
///     The queue that carries finished pictures from the game world to the graphics card.
mod sending_pictures;
/// What:
///     `mod choosing_pictures;` declares the close-up part `choosing_pictures.rs` under `src/render/closeups/`.
/// Why:
///     The per-frame system that chooses which pictures are needed and starts their drawing.
mod choosing_pictures;

/// What:
///     `use super::pictures::PICTURES;` brings the picture table of every model into scope.
///     The table holds each model's size,
///     columns and rows,
///     and view layout number.
/// Why:
///     The grid helpers count the pictures in this table,
///     and the frame system looks up a model's picture shape by its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICTURES } from './pictures';
/// ```
use super::pictures::PICTURES;
/// What:
///     `use super::sprites::{...};` brings the sprite rendering helpers into scope:
///     `Packing` names the texture compression format,
///     `Pic` is the model enum,
///     `SpriteMaterial` and `Sprites` are the sprite material and component,
///     `array_image` makes a texture array,
///     and `halve` halves a pixel buffer for the next mip level.
/// Why:
///     The close-up generator packs its textures in the same formats as the sprites
///     and draws over the same sprite entities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Packing, Pic, SpriteMaterial, Sprites, arrayImage, halve } from './sprites';
/// ```
use super::sprites::{Packing, Pic, SpriteMaterial, Sprites, array_image, halve};
/// What:
///     `use super::view::View;` brings the current camera view resource.
/// Why:
///     The frame system projects each plane into screen space and measures how wide it looks through this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { View } from './view';
/// ```
use super::view::View;
/// What:
///     `use super::{Stage, squeeze};` brings the render stage resource and the squeeze module from `src/render/mod.rs`.
/// Why:
///     The frame system reads the window's pixel size from `Stage`
///     and squeezes surface channels into block-compressed bytes with `squeeze`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stage, squeeze } from './index';
/// ```
use super::{Stage, squeeze};
/// What:
///     `use bake::models::{Model, Views};` brings the shape baker's model record and view layout enum.
/// Why:
///     Drawing a large picture needs the model's planes and its view layout,
///     and the tests build a temporary model from the same types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Model, Views } from 'bake/models';
/// ```
use bake::models::{Model, Views};
/// What:
///     `use bevy::asset::AssetId;` brings Bevy's type-level handle identifier for assets.
/// Why:
///     The render-card queue stores the four image asset ids of each picture so it can look up their GPU textures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AssetId } from 'bevy/asset';
/// ```
use bevy::asset::AssetId;
/// What:
///     `use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats};` brings the resource that says which compressed texture formats the graphics card supports and the format flags.
/// Why:
///     Large surfaces use BC-compressed textures,
///     so the frame system checks for BC support before allocating any picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompressedImageFormatSupport, CompressedImageFormats } from 'bevy/image';
/// ```
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats};
/// What:
///     `use bevy::prelude::*;` brings Bevy's common app,
///     resource,
///     component,
///     math and entity types into scope.
/// Why:
///     The close-up systems are Bevy systems built from `Res`,
///     `ResMut`,
///     `Resource`,
///     `UVec2`,
///     `Vec3`,
///     `Quat` and the rest of the prelude.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bevy from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::render::render_asset::RenderAssets;` brings the render world's map from asset id to prepared GPU asset.
/// Why:
///     The send system looks up each queued picture's four image ids to get their GPU textures before writing pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderAssets } from 'bevy/render/render_asset';
/// ```
use bevy::render::render_asset::RenderAssets;
/// What:
///     `use bevy::render::render_resource::*;` brings the texture descriptor,
///     format and copy types into scope.
/// Why:
///     Choosing pictures creates texture arrays and the send system writes their mip levels with `TexelCopyTextureInfo`,
///     `Extent3d` and `TextureFormat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as renderResource from 'bevy/render/render_resource';
/// ```
use bevy::render::render_resource::*;
/// What:
///     `use bevy::render::renderer::RenderQueue;` brings the render thread's command queue for GPU copies.
/// Why:
///     The send system writes each picture's mip data into its texture through this queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderQueue } from 'bevy/render/renderer';
/// ```
use bevy::render::renderer::RenderQueue;
/// What:
///     `use bevy::render::storage::ShaderBuffer;` brings Bevy's GPU storage buffer asset.
/// Why:
///     The per-picture shader table is a `ShaderBuffer` that the frame system fills with encoded view codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShaderBuffer } from 'bevy/render/storage';
/// ```
use bevy::render::storage::ShaderBuffer;
/// What:
///     `use bevy::render::texture::GpuImage;` brings the prepared GPU image type.
/// Why:
///     The send system holds each picture's GPU texture through a `GpuImage` and writes its mip levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GpuImage } from 'bevy/render/texture';
/// ```
use bevy::render::texture::GpuImage;
/// What:
///     `use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};` brings the render app,
///     its schedules and the main-world wrapper into scope.
/// Why:
///     The plugin adds its extract and prepare systems to the render app,
///     and the take system reads the main world's queue through `MainWorld`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems } from 'bevy/render';
/// ```
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};
/// What:
///     `use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};` brings atomic counters and their relaxed memory ordering.
/// Why:
///     The drawing summary counts layers and made pictures atomically across worker and render threads without locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JavaScript has no shared-memory atomics without Web Workers; a plain object of counters suffices in single-threaded TS.
/// ```
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
/// What:
///     `use std::sync::{Arc, Condvar, Mutex};` brings shared ownership,
///     condition variables and mutexes.
/// Why:
///     The background drawing threads share their queue and finished list through an `Arc`,
///     lock the two lists with `Mutex`,
///     and wait for work on a `Condvar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's worker_threads with SharedArrayBuffer and Atomics approximate this; TS has no direct Arc/Condvar.
/// ```
use std::sync::{Arc, Condvar, Mutex};

/// What:
///     `use picture_grid::{first, grid};` re-exports the two public grid functions at `render::closeups`.
/// Why:
///     `render/sprites.rs` calls `closeups::grid` and `closeups::first` to build the shader's picture index table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { first, grid } from './closeups/picture_grid';
/// ```
pub use picture_grid::{first, grid};
/// What:
///     `use picture_grid::{FEWEST, MIPS, MOST, SIDE, SURFACE_MIPS, WORTH, seen, views, which};` brings the private picture limits and view helpers into the parent module.
/// Why:
///     The parts below and the sidecar tests read these limits and helpers through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FEWEST, MIPS, MOST, SIDE, SURFACE_MIPS, WORTH, seen, views, which } from './closeups/picture_grid';
/// ```
use picture_grid::{FEWEST, MIPS, MOST, SIDE, SURFACE_MIPS, WORTH, seen, views, which};
/// What:
///     `use picture_memory::{bytes, room_for};` brings the layer byte count and layer budget into the parent module.
/// Why:
///     The state summary and the frame system call them,
///     and the sidecar tests check the budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bytes, room_for } from './closeups/picture_memory';
/// ```
use picture_memory::{bytes, room_for};
/// What:
///     `use drawn_picture::{Made, make};` brings the drawn picture record and drawing function into the parent module.
/// Why:
///     The worker queue,
///     the sending queue,
///     the frame system and the sidecar tests use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { make, type Made } from './closeups/drawn_picture';
/// ```
use drawn_picture::{Made, make};
/// What:
///     `use background_painting::{Bench, work};` brings the drawing queue and worker loop into the parent module.
/// Why:
///     The close-up resource owns a `Bench`,
///     and the frame system spawns threads that run `work`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bench, work } from './closeups/background_painting';
/// ```
use background_painting::{Bench, work};
/// What:
///     `use closeup_state::{AtOnce, Closeups, NoCloseups, say};` re-exports the resources and summary at `render::closeups`.
/// Why:
///     `main.rs` inserts `AtOnce` and `NoCloseups`,
///     `frames.rs` calls `say`,
///     and the frame system uses `Closeups`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AtOnce, Closeups, NoCloseups, say } from './closeups/closeup_state';
/// ```
pub use closeup_state::{AtOnce, Closeups, NoCloseups, say};
/// What:
///     `use closeup_state::{COUNT, Sheet, Spot};` brings the drawing counter and layer records into the parent module.
/// Why:
///     The frame system updates `COUNT` and reads the record types,
///     and the sidecar tests use `Sheet` and `Spot`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COUNT, type Sheet, type Spot } from './closeups/closeup_state';
/// ```
use closeup_state::{COUNT, Sheet, Spot};
/// What:
///     `use sending_pictures::{Sending, send, take};` brings the render-card queue and its two systems into the parent module.
/// Why:
///     The plugin initializes `Sending` and registers `take` and `send` on the render app,
///     and the frame system pushes finished pictures into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sending, send, take } from './closeups/sending_pictures';
/// ```
use sending_pictures::{Sending, send, take};
/// What:
///     `use choosing_pictures::choose;` brings the frame system that chooses pictures into the parent module.
/// Why:
///     `plug` registers `choose` in the post-update schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { choose } from './closeups/choosing_pictures';
/// ```
use choosing_pictures::choose;

/// What:
///     `fn plug` adds the close-up resources to the app and registers `choose` after `fit` and before the sprite upload.
/// Why:
///     The close-up system must run once the window size and camera view are known for the frame,
///     and before the sprites send their data to the card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.initResource(Closeups).initResource(Sending).addSystem(PostUpdate, choose.after(fit).before(spritesSend));
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Closeups>().init_resource::<Sending>().add_systems(PostUpdate, choose.after(super::fit).before(super::sprites::send));
}
/// What:
///     `fn finish` adds the close-up render-world resource and the extract and prepare systems to a render app.
/// Why:
///     Finished pictures must be carried from the main world and written into their textures on the render thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function finish(app: App): void {
///   const render = app.getSubAppMut(RenderApp);
///   if (!render) return;
///   render.initResource(Sending).addSystem(ExtractSchedule, take).addSystem(Render, send.inSet(RenderSystems.PrepareResources));
/// }
/// ```
pub fn finish(app: &mut App) {
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.init_resource::<Sending>().add_systems(ExtractSchedule, take).add_systems(Render, send.in_set(RenderSystems::PrepareResources));
    }
}

/// What:
///     `mod tests;` includes the sidecar unit tests from `closeups_tests.rs`.
/// Why:
///     The tests exercise the place allocator,
///     picture numbering,
///     memory budget and drawing.
#[cfg(test)]
#[path = "closeups_tests.rs"]
mod tests;

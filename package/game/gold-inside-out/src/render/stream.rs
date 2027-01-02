//! Keeps the part of the map around the camera on the graphics card.
//!
//! The textures work as a ring:
//! new rows ahead overwrite rows that have scrolled away.
//!
//! The parts under `src/render/stream/`,
//! each built on the ones before it:
//! `map_textures.rs` holds the map texture handles and their creation;
//! `map_ring.rs` holds the strip slots and the ring bookkeeping;
//! `map_uploads.rs` holds the upload queue and its extract and write systems;
//! `packed_strips.rs` holds the strip and changed-block packing;
//! `shadow_maps.rs` holds the two shadow moments and their casting.

/// What:
///     `mod map_textures;` declares the stream part `map_textures.rs` under `src/render/stream/`.
/// Why:
///     The map texture handles and `make_textures` shared by packing,
///     shadows and tests.
mod map_textures;
/// What:
///     `mod map_ring;` declares the stream part `map_ring.rs` under `src/render/stream/`.
/// Why:
///     The strip slots and ring bookkeeping that track which strips are on the card.
mod map_ring;
/// What:
///     `mod map_uploads;` declares the stream part `map_uploads.rs` under `src/render/stream/`.
/// Why:
///     The upload queue that carries packed patches to the render world and writes them to textures.
mod map_uploads;
/// What:
///     `mod packed_strips;` declares the stream part `packed_strips.rs` under `src/render/stream/`.
/// Why:
///     The functions that decide which strips and changed blocks to pack each frame.
mod packed_strips;
/// What:
///     `mod shadow_maps;` declares the stream part `shadow_maps.rs` under `src/render/stream/`.
/// Why:
///     The two shadow moments,
///     their casting and the system that blends and advances them.
mod shadow_maps;

/// What:
///     `use super::view::View;` brings the current camera view resource into scope.
/// Why:
///     Strip packing reads the camera's map row from this view,
///     and the shadow system tracks and predicts the camera's row through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { View } from './view';
/// ```
use super::view::View;
/// What:
///     `use super::daylight;` keeps the daylight module reachable through `super::daylight` from the shadow part.
/// Why:
///     The shadow cast looks up the sun's direction for a moment through this module,
///     and the moved path in the part names it through its parent stream module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as daylight from './daylight';
/// ```
use super::daylight;
/// What:
///     `use super::FrameLook;` keeps the frame look resource reachable through `super::FrameLook` from the shadow part.
/// Why:
///     The shadow system reads the valley hour from `FrameLook`,
///     and the moved signature names it through its parent stream module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FrameLook } from './index';
/// ```
use super::FrameLook;
/// What:
///     `use crate::frames::{Part, span};` brings the profiling span helper and its part enum.
/// Why:
///     Strip packing and shadow casting each mark their work with a span under the land and shadows parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part, span } from '../frames';
/// ```
use crate::frames::{Part, span};
/// What:
///     `use crate::tuning as t;` brings the game tuning constants under the short name `t`.
/// Why:
///     The shadow moment length divides the tuning day length by this alias.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `use crate::world::terrain::*;` brings the terrain module's map sizes,
///     mip counts,
///     patch type and terrain resource into scope.
/// Why:
///     Every part of the stream uses the map's width,
///     ring height and cell counts,
///     or the terrain resource that packs strips and shadows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as terrain from '../world/terrain';
/// ```
use crate::world::terrain::*;
/// What:
///     `use bevy::asset::{AssetId, RenderAssetUsages};` brings asset identifiers and asset usage flags.
/// Why:
///     Map textures are only needed in the render world,
///     and upload queues address them by asset id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AssetId, RenderAssetUsages } from 'bevy/asset';
/// ```
use bevy::asset::{AssetId, RenderAssetUsages};
/// What:
///     `use bevy::image::ImageSampler;` brings Bevy's image sampler enum.
/// Why:
///     The empty map textures are created with the default sampler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ImageSampler } from 'bevy/image';
/// ```
use bevy::image::ImageSampler;
/// What:
///     `use bevy::prelude::*;` brings Bevy's app,
///     plugin,
///     resource and schedule types into scope.
/// Why:
///     The stream plugin and its systems are built from `App`,
///     `Plugin`,
///     `ResMut`,
///     `Resource` and the prelude derives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bevy from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::render::render_asset::RenderAssets;` brings the render world's prepared GPU asset map.
/// Why:
///     The upload write system looks up each queued patch's texture through its asset id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderAssets } from 'bevy/render/render_asset';
/// ```
use bevy::render::render_asset::RenderAssets;
/// What:
///     `use bevy::render::render_resource::*;` brings texture descriptors and copy layouts into scope.
/// Why:
///     Creating map textures and writing map patches both build `TextureDescriptor`,
///     `Extent3d` and `TexelCopyBufferLayout`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as renderResource from 'bevy/render/render_resource';
/// ```
use bevy::render::render_resource::*;
/// What:
///     `use bevy::render::renderer::RenderQueue;` brings the render thread's GPU command queue.
/// Why:
///     The upload write system copies each map patch into its texture through this queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderQueue } from 'bevy/render/renderer';
/// ```
use bevy::render::renderer::RenderQueue;
/// What:
///     `use bevy::render::texture::GpuImage;` brings the prepared GPU image type.
/// Why:
///     The upload write system reads each map texture's handle from a `GpuImage`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GpuImage } from 'bevy/render/texture';
/// ```
use bevy::render::texture::GpuImage;
/// What:
///     `use bevy::tasks::{AsyncComputeTaskPool, Task};` brings the async task pool and task handle.
/// Why:
///     The shadow system computes the next shadow moment on the compute task pool and stores the task for later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AsyncComputeTaskPool, Task } from 'bevy/tasks';
/// ```
use bevy::tasks::{AsyncComputeTaskPool, Task};
/// What:
///     `use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};` brings the render app,
///     schedules and main-world wrapper.
/// Why:
///     The stream plugin registers extract and prepare systems on the render app,
///     and the upload take system reads the main world's queue through `MainWorld`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems } from 'bevy/render';
/// ```
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};

/// What:
///     `use map_textures::{MapTextures, make_textures};` re-exports the map texture handles and creation at `render::stream`.
/// Why:
///     `render/mod.rs` calls `stream::make_textures` during setup,
///     and the terrain texture handles are part of the stream's public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MapTextures, make_textures } from './stream/map_textures';
/// ```
pub use map_textures::{MapTextures, make_textures};
/// What:
///     `use map_ring::{PIECES, SLOTS, STRIP};` brings the strip and piece counts into the parent module.
/// Why:
///     The strip packing part and the sidecar tests read these counts through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PIECES, SLOTS, STRIP } from './stream/map_ring';
/// ```
use map_ring::{PIECES, SLOTS, STRIP};
/// What:
///     `use map_ring::Ring;` re-exports the ring resource at `render::stream`.
/// Why:
///     The stream plugin and the sidecar tests name `Ring` through the public stream module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Ring } from './stream/map_ring';
/// ```
pub use map_ring::Ring;
/// What:
///     `use map_uploads::Uploads;` re-exports the upload queue resource at `render::stream`.
/// Why:
///     The stream plugin and the sidecar tests name `Uploads` through the public stream module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Uploads } from './stream/map_uploads';
/// ```
pub use map_uploads::Uploads;
/// What:
///     `use map_uploads::{take_uploads, write_uploads};` brings the two upload systems into the parent module.
/// Why:
///     `StreamPlugin::build` registers them on the extract and render schedules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { take_uploads, write_uploads } from './stream/map_uploads';
/// ```
use map_uploads::{take_uploads, write_uploads};
/// What:
///     `use packed_strips::feed;` brings the strip packing system into the parent module.
/// Why:
///     `StreamPlugin` and `plug_for_tests` register `feed` in a post-update system chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { feed } from './stream/packed_strips';
/// ```
use packed_strips::feed;
/// What:
///     `use packed_strips::together;` brings the changed-block merger into the parent module for the sidecar tests.
/// Why:
///     The tests call `together` through `use super::*` to check that overlapping blocks merge once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { together } from './stream/packed_strips';
/// ```
#[cfg(test)] use packed_strips::together;
/// What:
///     `use shadow_maps::{BEFORE, SHADE_ROWS, shade_at, shade_from};` brings the shadow lookahead and casting helpers into the parent module for the sidecar tests.
/// Why:
///     The tests call these helpers and read the lookahead and height constants through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BEFORE, SHADE_ROWS, shade_at, shade_from } from './stream/shadow_maps';
/// ```
#[cfg(test)] use shadow_maps::{BEFORE, SHADE_ROWS, shade_at, shade_from};
/// What:
///     `use shadow_maps::Shades;` re-exports the shadow moments resource at `render::stream`.
/// Why:
///     `render/mod.rs` reads `stream::Shades` in its compose system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Shades } from './stream/shadow_maps';
/// ```
pub use shadow_maps::Shades;
/// What:
///     `use shadow_maps::shades;` re-exports the shadow system to its parent render module.
/// Why:
///     `render/mod.rs` orders its compose system after `stream::shades`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { shades } from './stream/shadow_maps';
/// ```
pub(super) use shadow_maps::shades;

/// Only the work of keeping the map at hand,
/// over the plane that is flown.
/// For measuring without a window.
pub fn plug_for_tests(app: &mut App) {
    let mut images = Assets::<Image>::default();
    let tex = make_textures(&mut images);
    app.insert_resource(tex).init_resource::<View>().init_resource::<Ring>().init_resource::<Uploads>().add_systems(
        PostUpdate,
        ((|mut v: ResMut<View>, s: Res<crate::game::Scroll>| v.pos.y = s.y - 55.0), feed, |mut up: ResMut<Uploads>| up.0.clear()).chain(),
    );
}

/// What:
///     `StreamPlugin` is the Bevy plugin that registers the map stream resources and systems.
/// Why:
///     The game adds it once to keep the camera's part of the map on the card
///     and to carry packed patches to the render world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StreamPlugin implements Plugin {}
/// ```
pub struct StreamPlugin;
/// What:
///     `impl Plugin for StreamPlugin` attaches the upload queue,
///     ring and shadow resources,
///     adds the feed and shadow update chain,
///     and registers the extract and render upload systems.
/// Why:
///     Bevy needs one plugin entry point that wires the whole map stream into the main and render apps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StreamPlugin {
///   build(app: App): void { ... }
/// }
/// ```
impl Plugin for StreamPlugin {
    /// What:
    ///     `fn build` initializes `Uploads`,
    ///     `Ring` and `Shades` in the main app,
    ///     registers `feed` and `shades` in a post-update chain when terrain and textures exist,
    ///     and adds the render app's `Uploads` resource,
    ///     `take_uploads` extract system and `write_uploads` prepare system.
    /// Why:
    ///     The map stream must be active only once the terrain and map textures exist,
    ///     and its patches need both the main-world and render-world halves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function build(self: StreamPlugin, app: App): void {
    ///   app.initResource(Uploads).initResource(Ring).initResource(Shades)
    ///      .addSystem(PostUpdate, [feed, shades].chain().runIf(resourceExists(Terrain) && resourceExists(MapTextures)));
    ///   const render = app.getSubAppMut(RenderApp); if (!render) return;
    ///   render.initResource(Uploads).addSystem(ExtractSchedule, take_uploads)
    ///         .addSystem(Render, write_uploads.inSet(RenderSystems.PrepareResources));
    /// }
    /// ```
    fn build(&self, app: &mut App) {
        app.init_resource::<Uploads>()
            .init_resource::<Ring>()
            .init_resource::<Shades>()
            .add_systems(PostUpdate, (feed, shades).chain().run_if(resource_exists::<Terrain>.and_then(resource_exists::<MapTextures>)));
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render
            .init_resource::<Uploads>()
            .add_systems(ExtractSchedule, take_uploads)
            .add_systems(Render, write_uploads.in_set(RenderSystems::PrepareResources));
    }
}

/// What:
///     `mod tests;` includes the sidecar unit tests from `stream_tests.rs`.
/// Why:
///     The tests exercise the block merger,
///     the ring packing and the shadow casting.
#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;

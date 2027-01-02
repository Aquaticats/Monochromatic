//! The queue of map patches waiting for the graphics card and the systems that write them.
//!
//! What:
//!     `Uploads` holds the terrain map patches packed but not yet copied,
//!     `take_uploads` carries the queue from the main world to the render world,
//!     and `write_uploads` writes each patch into its map texture.
//! Why:
//!     Packing runs in the main game world while texture copies must happen on the render thread,
//!     so packed patches wait in a queue until the render world can write them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // takeUploads(main: MainWorld, up: Uploads): void
//! // writeUploads(up: Uploads, images: RenderAssets<GpuImage>, queue: RenderQueue): void
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/stream.rs` into scope:
///     the terrain `Patch` data from the terrain module
///     and the Bevy render asset and queue types.
/// Why:
///     A queued patch is written with its texture id and pixel copy layout,
///     and the systems are ordinary Bevy extract and render systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Patch } from '../world/terrain';
/// import type { RenderAssets } from 'bevy/render/render_asset';
/// ```
use super::*;

/// Map data waiting to be copied to the graphics card.
#[derive(Resource, Default)]
pub struct Uploads(/** A queued map patch with the asset id of the texture it goes into. */pub(super) Vec<(AssetId<Image>, Patch)>);

/// What:
///     `fn take_uploads` is the extract-schedule system that moves every queued patch from the main world's `Uploads` resource into the render world's copy.
/// Why:
///     The render world takes a fresh resource snapshot each frame and needs the new patches carried over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeUploads(main: MainWorld, up: Uploads): void {
///   const from = main.getResourceMut(Uploads);
///   if (from) up.items.push(...from.items.splice(0));
/// }
/// ```
pub(super) fn take_uploads(mut main: ResMut<MainWorld>, mut up: ResMut<Uploads>) {
    if let Some(mut from) = main.get_resource_mut::<Uploads>() {
        up.0.append(&mut from.0);
    }
}

/// What:
///     `fn write_uploads` is the render-world prepare system that writes every queued patch into its texture,
///     keeping patches whose GPU texture is not ready yet.
/// Why:
///     A map texture may be prepared a frame after its patch was queued,
///     and once written the patch leaves the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeUploads(up: Uploads, images: RenderAssets<GpuImage>, queue: RenderQueue): void {
///   up.items = up.items.filter(([id, patch]) => {
///     const img = images.get(id);
///     if (!img) return true;
///     queue.writeTexture(patch, img);
///     return false;
///   });
/// }
/// ```
pub(super) fn write_uploads(mut up: ResMut<Uploads>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    up.0.retain(|(id, p)| {
        let Some(img) = images.get(*id) else { return true };
        let bytes = p.data.len() as u32 / (p.w * p.h);
        queue.write_texture(
            TexelCopyTextureInfo { texture: &img.texture, mip_level: p.mip, origin: Origin3d { x: p.x, y: p.y, z: 0 }, aspect: TextureAspect::All },
            &p.data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(p.w * bytes), rows_per_image: Some(p.h) },
            Extent3d { width: p.w, height: p.h, depth_or_array_layers: 1 },
        );
        return false
    });
}

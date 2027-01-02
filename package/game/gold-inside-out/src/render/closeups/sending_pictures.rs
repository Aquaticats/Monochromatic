//! Moving finished large pictures from the game world to the graphics card.
//!
//! What:
//!     The `Sending` resource that carries finished pictures with the place and texture handles they go into,
//!     `take` that copies that queue into the render world,
//!     and `send` that writes each picture's mip levels into its texture layers.
//! Why:
//!     Bevy extracts resources once per frame and writes textures on the render thread,
//!     so a drawn picture must travel from the main world to the render world before its pixels reach the card.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // take(main: MainWorld, mine: Sending): void
//! // send(sending: Sending, images: RenderAssets<GpuImage>, queue: RenderQueue): void
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     `Spot` from `closeup_state`,
///     `Made` from `drawn_picture`,
///     `MIPS` and `SURFACE_MIPS` from `picture_grid`,
///     and the Bevy render extraction and queue types.
/// Why:
///     A queued picture is written to the layer named by its `Spot`,
///     using the `Made` data and the mip counts of its colour and surface textures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Spot } from './closeup_state';
/// import type { Made } from './drawn_picture';
/// import { MIPS, SURFACE_MIPS } from './picture_grid';
/// ```
use super::*;

/// Large pictures on their way to the card.
#[derive(Resource, Default)]
pub(super) struct Sending(/** A finished picture with its place on the layers and its four texture handles and its pixel data. */pub(super) Vec<(Spot, [AssetId<Image>; 4], Made)>);

/// What:
///     `fn take` is the extract-schedule system that appends every queued picture from the main world's `Sending` resource to the render world's copy.
/// Why:
///     The render world takes a fresh snapshot of resources each frame and needs the new pictures carried over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(main: MainWorld, mine: Sending): void {
///   const from = main.getResourceMut(Sending);
///   if (from) mine.items.push(...from.items.splice(0));
/// }
/// ```
pub(super) fn take(mut main: ResMut<MainWorld>, mut mine: ResMut<Sending>) {
    if let Some(mut from) = main.get_resource_mut::<Sending>() {
        mine.0.append(&mut from.0);
    }
}
/// What:
///     `fn send` is the render-world prepare system that keeps a queued picture until all four of its textures exist,
///     then writes every mip level of its colour and surface data into the right texture layer and corner.
/// Why:
///     The textures may be created a frame after the picture was queued,
///     and a picture stops being queued once its pixels have been written to the card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function send(sending: Sending, images: RenderAssets<GpuImage>, queue: RenderQueue): void {
///   sending.items = sending.items.filter(([spot, ids, made]) => {
///     const imagesFound = ids.map((id) => images.get(id));
///     if (imagesFound.some((i) => !i)) return true;
///     // write colour, faces, glow and depth mip levels into the layer and quarter
///     return false;
///   });
/// }
/// ```
pub(super) fn send(mut sending: ResMut<Sending>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    sending.0.retain(|(spot, ids, m)| {
        let [Some(colour), Some(faces), Some(glow), Some(depth)] = ids.map(|i| return images.get(i)) else { return true };
        // Four by four pixels in sixteen bytes or eight, and two bytes for each depth.
        for (img, data, side, mips, block, size) in [(colour, &m.colour, m.side, MIPS, 4, 16), (faces, &m.faces, m.side / 2, SURFACE_MIPS, 4, 16), (glow, &m.glow, m.side / 2, SURFACE_MIPS, 4, 8), (depth, &m.depth, m.side / 2, SURFACE_MIPS, 1, 2)] {
            let mut at = 0;
            for mip in 0..mips {
                let w = side >> mip;
                let (row, rows) = (w / block * size, w / block);
                let corner = spot.quarter.map_or([0, 0], |q| return [q % 2 * w, q / 2 * w]);
                queue.write_texture(
                    TexelCopyTextureInfo { texture: &img.texture, mip_level: mip as u32, origin: Origin3d { x: corner[0] as u32, y: corner[1] as u32, z: spot.layer as u32 }, aspect: TextureAspect::All },
                    &data[at..at + row * rows],
                    TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: Some(rows as u32) },
                    Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
                );
                at += row * rows;
            }
        }
        return false
    });
}

//! The texture handles and creation of the terrain map on the graphics card.
//!
//! What:
//!     `MapTextures` holds the handles of the height,
//!     normal,
//!     colour,
//!     shade and id map textures,
//!     and `make_textures` creates them empty with their mip chains.
//! Why:
//!     The ground shader samples all of these textures,
//!     and the upload ring writes new map strips into the handles returned here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function makeTextures(images: Assets<Image>): MapTextures
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/stream.rs` into scope:
///     the map sizes and mip counts `MAP_W`,
///     `RING`,
///     `HEIGHT_MIPS`,
///     `MAP_MIPS` and `CELLS` from the terrain module,
///     and the Bevy image types `Image`,
///     `ImageSampler` and `RenderAssetUsages`.
/// Why:
///     Creating the map textures needs the map's dimensions and mip counts,
///     and the texture descriptors need the Bevy image constructors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAP_W, RING, HEIGHT_MIPS, MAP_MIPS, CELLS } from '../world/terrain';
/// import { Image, ImageSampler, RenderAssetUsages } from 'bevy';
/// ```
use super::*;

/// What:
///     `MapTextures` is the Bevy resource holding the image handles of the terrain map:
///     height,
///     normal,
///     colour,
///     two shade maps and the building id map.
/// Why:
///     The frame systems pack strips into these textures and the ground shader samples them by handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MapTextures = { height: Handle<Image>; normal: Handle<Image>; colour: Handle<Image>; shade: [Handle<Image>, Handle<Image>]; id: Handle<Image> };
/// ```
#[derive(Resource, Clone)]
pub struct MapTextures {
    /// What:
    ///     `height` is the handle of the terrain height texture.
    /// Why:
    ///     The ground shader reads terrain height from it to place the ground and cast shadows.
    pub height: Handle<Image>,
    /// What:
    ///     `normal` is the handle of the terrain normal texture.
    /// Why:
    ///     The ground shader uses it to light the ground from the sun.
    pub normal: Handle<Image>,
    /// What:
    ///     `colour` is the handle of the half-size terrain colour texture.
    /// Why:
    ///     The ground shader samples the ground's painted colours from it.
    pub colour: Handle<Image>,
    /// What:
    ///     `shade` holds the handles of the two shadow moment textures,
    ///     which the shader blends between as the sun moves.
    /// Why:
    ///     Terrain shadows change slowly over the game day,
    ///     so two moments are kept on the card at once.
    pub shade: [Handle<Image>; 2],
    /// What:
    ///     `id` is the handle of the building id texture.
    /// Why:
    ///     The ground shader reads which building stands at each ground point from it.
    pub id: Handle<Image>,
}

/// What:
///     `impl MapTextures` maps a terrain texture kind to its image asset id.
/// Why:
///     Packing a terrain patch names the texture it belongs to,
///     and the upload queue needs that texture's asset id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MapTextures {
///   get(t: Tex): AssetId<Image> { ... }
/// }
/// ```
impl MapTextures {
    /// What:
    ///     `fn get` turns the terrain `Tex` enum value into the asset id of the matching image handle.
    /// Why:
    ///     Terrain packing returns patches tagged with a `Tex` kind,
    ///     while the render asset lookup and upload queue address textures by asset id.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function get(mapTextures: MapTextures, t: Tex): AssetId<Image> {
    ///   switch (t) {
    ///     case Tex.Height: return mapTextures.height.id;
    ///     case Tex.Normal: return mapTextures.normal.id;
    ///     case Tex.Colour: return mapTextures.colour.id;
    ///     case Tex.ShadeA: return mapTextures.shade[0].id;
    ///     case Tex.ShadeB: return mapTextures.shade[1].id;
    ///     case Tex.Id: return mapTextures.id.id;
    ///   }
    /// }
    /// ```
    pub(super) fn get(&self, t: Tex) -> AssetId<Image> {
        match t {
            Tex::Height => return self.height.id(),
            Tex::Normal => return self.normal.id(),
            Tex::Colour => return self.colour.id(),
            Tex::ShadeA => return self.shade[0].id(),
            Tex::ShadeB => return self.shade[1].id(),
            Tex::Id => return self.id.id(),
        }
    }
}

/// What:
///     `fn blank` creates one empty map `Image` with the given width,
///     height,
///     texture format,
///     mip count and bytes per pixel,
///     with zeroed data for every mip level and a render-world asset usage.
/// Why:
///     The map textures start empty and are filled strip by strip as the camera moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blank(w: number, h: number, format: TextureFormat, mips: number, bytes: number): Image {
///   const total = sum over mips of (w >> m) * (h >> m) * bytes;
///   return { data: new Uint8Array(total).fill(0), textureDescriptor: {...}, sampler: ImageSampler.Default, assetUsage: RenderAssetUsages.RENDER_WORLD };
/// }
/// ```
fn blank(w: usize, h: usize, format: TextureFormat, mips: usize, bytes: usize) -> Image {
    let total: usize = (0..mips).map(|m| return (w >> m) * (h >> m) * bytes).sum();
    return Image {
        data: Some(vec![0; total]),
        texture_descriptor: TextureDescriptor {
            label: Some("map"),
            size: Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
            mip_level_count: mips as u32,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        },
        sampler: ImageSampler::Default,
        asset_usage: RenderAssetUsages::RENDER_WORLD,
        ..default()
    }
}

/// What:
///     `fn make_textures` creates the height,
///     normal,
///     colour,
///     two shade and id map textures in the given image asset collection and returns their handles.
/// Why:
///     Both the render setup and the test plugin need the same set of map textures at the map's sizes and formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTextures(images: Assets<Image>): MapTextures {
///   return {
///     height: images.add(blank(MAP_W, RING, TextureFormat.Rg16Uint, HEIGHT_MIPS, 4)),
///     normal: images.add(blank(MAP_W, RING, TextureFormat.Rgba8Unorm, MAP_MIPS, 4)),
///     colour: images.add(blank(MAP_W / 2, RING / 2, TextureFormat.Rgba8UnormSrgb, MAP_MIPS, 4)),
///     shade: [0, 1].map(() => images.add(blank(MAP_W / 2, RING / 2, TextureFormat.R16Float, MAP_MIPS, 2))),
///     id: images.add(blank(MAP_W / CELLS, RING / CELLS, TextureFormat.R8Uint, 1, 1)),
///   };
/// }
/// ```
pub fn make_textures(images: &mut Assets<Image>) -> MapTextures {
    return MapTextures {
        height: images.add(blank(MAP_W, RING, TextureFormat::Rg16Uint, HEIGHT_MIPS, 4)),
        normal: images.add(blank(MAP_W, RING, TextureFormat::Rgba8Unorm, MAP_MIPS, 4)),
        colour: images.add(blank(MAP_W / 2, RING / 2, TextureFormat::Rgba8UnormSrgb, MAP_MIPS, 4)),
        shade: [(); 2].map(|_| return images.add(blank(MAP_W / 2, RING / 2, TextureFormat::R16Float, MAP_MIPS, 2))),
        id: images.add(blank(MAP_W / CELLS, RING / CELLS, TextureFormat::R8Uint, 1, 1)),
    }
}

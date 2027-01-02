//! Decoding the baked sheets and cutting the small plane and coin pictures for the instruments and shop.
//!
//! What:
//!     `Icons` (the resource holding each cut icon),
//!     `ICONS` (which pictures become icons,
//!     from which angle and from which cell of their sheet),
//!     `cut` (cuts one picture out of a colour and surface sheet and lights it once),
//!     and `load_sheets` (decodes every sheet layer in parallel,
//!     packs each into its card format and collects the icons).
//! Why:
//!     The instruments and shop need small pictures of your planes and the coin,
//!     and cutting them from the sheets the renderer already decodes during startup saves a second load.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Sheet loading and small icon cutting.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Resource`,
///     `Handle`,
///     `Image`,
///     `Assets`,
///     `Vec2` and `Vec3`.
/// Why:
///     `Icons` is a Bevy resource of image handles and `cut` does its lighting with vector maths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Resource, Handle, Image, Assets, Vec2, Vec3 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAssetUsages` says whether a picture is kept on the processor side,
///     on the card,
///     or both.
/// Why:
///     `cut` builds icons that only the graphics card draws,
///     so it keeps no processor-side copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderAssetUsages } from 'bevy';
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     `ImageFilterMode`,
///     `ImageSampler` and `ImageSamplerDescriptor` choose how a picture is sampled and filtered.
/// Why:
///     `cut` gives each icon linear filtering on its four mip levels so it stays clean when small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ImageFilterMode, ImageSampler, ImageSamplerDescriptor } from 'bevy';
/// ```
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
/// What:
///     `Extent3d`,
///     `TextureDimension` and `TextureFormat` describe the size,
///     dimension and pixel layout of a picture.
/// Why:
///     `cut` creates an uninitialized square 2D icon picture in the sRGB format and `load_sheets` builds its surface array in RGBA8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Extent3d, TextureDimension, TextureFormat } from 'bevy';
/// ```
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
/// What:
///     `pictures` is the generated table of every baked picture's size,
///     sheet size,
///     first sheet and cell layout.
/// Why:
///     `cut` and `load_sheets` look up where each picture sits in its sheet from that table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pictures from '../pictures.ts';
/// ```
use crate::render::pictures;
/// What:
///     `Packing` is the choice of block format for the sheets.
/// Why:
///     `load_sheets` takes it as a parameter and asks it for the surface array's format and each sheet's packing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Packing } from './packing_the_sheets_the_way_the_graphics_card_reads_them.ts';
/// ```
use super::Packing;
/// What:
///     `with_mips` builds one picture's chain of smaller copies,
///     `MIPS` is the number of copies in a sheet's mip chain,
///     and `array_image` builds a Bevy picture laid out as a texture array.
/// Why:
///     `cut` calls `with_mips` to give each icon its mip levels,
///     `load_sheets` builds each sheet with `MIPS` levels and returns `array_image` pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { arrayImage, MIPS, withMips } from './packing_the_sheets_the_way_the_graphics_card_reads_them.ts';
/// ```
use super::{array_image, MIPS, with_mips};
/// What:
///     `SHEETS` holds the compressed bytes of every baked sheet layer and `unpack` decodes one layer.
/// Why:
///     `load_sheets` unpacks each layer once and cuts every icon that belongs to it from the decoded colour and surface bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHEETS, unpack } from '../sprites.ts';
/// ```
use super::{SHEETS, unpack};
/// What:
///     `Pic` names each baked picture.
/// Why:
///     `Icons` looks icons up by picture and `cut` reads a picture's cell layout from the table by its `Pic` number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pic } from './names_of_the_pictures_in_the_baked_sheets.ts';
/// ```
use super::Pic;

/// Small pictures of planes and coins for the instruments and the shop.
#[derive(Resource, Default)]
pub struct Icons(/** One handle per cut icon,
with whether it is seen from above. */Vec<(Pic, bool, Handle<Image>)>);
/// What:
///     `impl Icons` looks up an icon by picture and angle and fills the resource from the cuts.
/// Why:
///     HUD cards,
///     the shop and the map all ask for a picture's icon by the same two names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Icons.get(pic), Icons.above(kind), Icons.find(pic, above) and Icons.fill(list, images).
/// ```
impl Icons {
    /// Seen from behind and a little to the side.
    pub fn get(&self, p: Pic) -> Handle<Image> {
        return self.find(p, false)
    }
    /// Seen from above,
    /// nose up.
    pub fn above(&self, k: crate::game::planes::Kind) -> Handle<Image> {
        return self.find(crate::show::plane_pic(k), true)
    }
    /// `find` searches for the icon of picture `p` taken from the asked angle,
    /// returning an empty handle when the picture was not cut.
    fn find(&self, p: Pic, above: bool) -> Handle<Image> {
        return self.0.iter().find(|i| return i.0 == p && i.1 == above).map(|i| return i.2.clone()).unwrap_or_default()
    }
    /// What:
    ///     `fill` replaces the icon list with the freshly cut pictures,
    ///     adding each picture to the image assets and keeping its handle.
    /// Why:
    ///     `setup` cuts the icons once at startup and stores their handles so the interface can draw them.
    pub fn fill(&mut self, list: Vec<(Pic, bool, Image)>, images: &mut Assets<Image>) {
        self.0 = list.into_iter().map(|(p, a, i)| return (p, a, images.add(i))).collect();
    }
}

/// Which pictures become icons:
/// what,
/// from above,
/// column,
/// row.
const ICONS: [(Pic, bool, u32, u32); 17] = [
    (Pic::Kestrel, false, 3, 3),
    (Pic::Tempest, false, 3, 3),
    (Pic::Cinder, false, 3, 3),
    (Pic::Anvil, false, 3, 3),
    (Pic::Longbow, false, 3, 3),
    (Pic::Scythe, false, 3, 3),
    (Pic::Broadside, false, 3, 3),
    (Pic::Falcon, false, 3, 3),
    (Pic::Kestrel, true, 0, 0),
    (Pic::Tempest, true, 0, 0),
    (Pic::Cinder, true, 0, 0),
    (Pic::Anvil, true, 0, 0),
    (Pic::Longbow, true, 0, 0),
    (Pic::Scythe, true, 0, 0),
    (Pic::Broadside, true, 0, 0),
    (Pic::Falcon, true, 0, 0),
    (Pic::Coin, false, 3, 2),
];

/// Cut one picture out of its sheets and light it once.
fn cut(colour: &[u8], surface: &[u8], p: Pic, i: u32, j: u32) -> Image {
    let (_, _, first, size, _, cols, _) = pictures::PICTURES[p as usize];
    let per = pictures::SHEET / size;
    let slot = (first + j * cols + i) % (per * per);
    let (x0, y0) = ((slot % per * size) as usize, (slot / per * size) as usize);
    let (side, div) = (size as usize, pictures::SURFACE_DIV as usize);
    let (cw, sw) = (pictures::SHEET as usize, pictures::SHEET as usize / div);
    let half = side / 2;
    let sun = Vec3::new(-0.45, 0.62, 0.64).normalize();
    let to_light = |v: u8| return (v as f32 / 255.0).powf(2.2);
    let mut pixels = Vec::with_capacity(half * half * 4);
    for y in 0..half {
        for x in 0..half {
            let (mut col, mut a) = (Vec3::ZERO, 0.0);
            for k in 0..4 {
                let o = ((y0 + y * 2 + k / 2) * cw + x0 + x * 2 + k % 2) * 4;
                let w = colour[o + 3] as f32 / 255.0;
                col += Vec3::new(to_light(colour[o]), to_light(colour[o + 1]), to_light(colour[o + 2])) * w;
                a += w;
            }
            let s = ((y0 + y * 2) / div * sw + (x0 + x * 2) / div) * 4;
            let face = Vec2::new(surface[s] as f32, surface[s + 1] as f32) / 127.5 - 1.0;
            let n = face.extend((1.0 - face.length_squared()).max(0.0).sqrt());
            let glow = surface[s + 3] as f32 / 255.0;
            let base = col / f32::max(a, 0.001);
            let c = base * (0.42 + 1.35 * n.dot(sun).max(0.0)) + base * glow * 1.6;
            for v in [c.x, c.y, c.z] {
                pixels.push(((v / (1.0 + v * 0.18)).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            }
            pixels.push((a * 0.25 * 255.0) as u8);
        }
    }
    let px = with_mips(pixels, half, true, 4, 0, Packing::None);
    let mut img = Image::new_uninit(Extent3d { width: half as u32, height: half as u32, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_descriptor.mip_level_count = 4;
    img.data = Some(px);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, ..default() });
    return img
}

/// Decode the sheets and cut the icons.
/// `small` skips the largest size,
/// for cards with little memory.
/// The colours are packed the way the graphics chip reads them.
pub fn load_sheets(small: bool, packing: Packing) -> (Image, Image, Vec<(Pic, bool, Image)>) {
    let skip = small as usize;
    let w = pictures::SHEET as usize;
    let one = |layer: usize| {
        let (c, n) = (unpack(SHEETS[layer].0), unpack(SHEETS[layer].1));
        let icons: Vec<_> = ICONS
            .iter()
            .filter(|(p, _, i, j)| {
                let (_, l0, first, size, _, cols, _) = pictures::PICTURES[*p as usize];
                let per = pictures::SHEET / size;
                return l0 + (first + j * cols + i) / (per * per) == layer as u32
            })
            .map(|&(p, above, i, j)| return (p, above, cut(&c, &n, p, i, j)))
            .collect();
        return (with_mips(c, w, true, MIPS, skip, packing), with_mips(n, w / pictures::SURFACE_DIV as usize, false, MIPS - 1, skip, Packing::None), icons)
    };
    // Each sheet goes straight to its place. A few at a time: an open sheet takes a lot of memory.
    let bytes = |width: usize, mips: usize, pixel: usize| return (skip..mips).map(|m| return (width >> m) * (width >> m) * 4 / pixel).sum::<usize>();
    let (cb, nb) = (bytes(w, MIPS, if packing == Packing::None { 1 } else { 4 }), bytes(w / pictures::SURFACE_DIV as usize, MIPS - 1, 1));
    let (mut c, mut n) = (vec![0u8; cb * SHEETS.len()], vec![0u8; nb * SHEETS.len()]);
    let jobs = std::sync::Mutex::new(c.chunks_exact_mut(cb).zip(n.chunks_exact_mut(nb)).enumerate());
    let cut_parts = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        let threads = std::thread::available_parallelism().map_or(4, |cores| return cores.get()).clamp(1, if cfg!(target_os = "android") { 4 } else { 8 });
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((layer, (to_c, to_n))) = jobs.lock().expect("the icon sheet job list lock is only held while taking a sheet").next() else { break };
                    let (a, b, icons) = one(layer);
                    to_c.copy_from_slice(&a);
                    to_n.copy_from_slice(&b);
                    cut_parts.lock().expect("the cut icons lock is only held while adding a sheet's icons").push((layer, icons));
                }
            });
        }
    });
    let mut cut = cut_parts.into_inner().expect("no worker panicked while holding the cut icons list");
    cut.sort_by_key(|part| return part.0);
    let count = SHEETS.len() as u32;
    return (
        array_image(c, count, pictures::SHEET >> skip, MIPS - skip, packing.format()),
        array_image(n, count, pictures::SHEET / pictures::SURFACE_DIV >> skip, MIPS - 1 - skip, TextureFormat::Rgba8Unorm),
        cut.into_iter().flat_map(|part| return part.1).collect(),
    )
}

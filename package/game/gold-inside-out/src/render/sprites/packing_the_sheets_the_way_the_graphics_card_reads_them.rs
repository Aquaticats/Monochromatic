//! How picture sheets become the compressed blocks a graphics card reads,
//! and how their smaller copies are cut.
//!
//! What:
//!     `MIPS` (the number of copies in a sheet's mip chain),
//!     `Packing` (computer blocks,
//!     phone blocks or none),
//!     `with_mips` (builds one picture's chain of smaller copies),
//!     `halve` (averages four pixels into one,
//!     by alpha when asked),
//!     and `array_image` (builds a Bevy picture laid out as a texture array).
//! Why:
//!     The sheet loader and the close-up loader both need the mip chain,
//!     the halving and the array picture layout,
//!     and the packing depends on which block formats the card reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Block packing and mip-chain helpers for picture sheets.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Image` and the `default()` used to fill unspecified picture fields.
/// Why:
///     `array_image` returns an `Image` and starts its descriptors from Bevy's defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Image } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAssetUsages` says whether a picture is kept on the processor side,
///     on the card,
///     or both.
/// Why:
///     Sheet array pictures are only ever read by the graphics card,
///     so no processor-side copy is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderAssetUsages } from 'bevy';
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     `CompressedImageFormats` is the bit set of block formats a card reads,
///     and `ImageFilterMode`,
///     `ImageSampler` and `ImageSamplerDescriptor` choose how a picture is sampled and filtered.
/// Why:
///     `Packing::of` reads the card's format set,
///     and `array_image` gives its texture array linear filtering on every mip level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompressedImageFormats, ImageFilterMode, ImageSampler, ImageSamplerDescriptor } from 'bevy';
/// ```
use bevy::image::{CompressedImageFormats, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
/// What:
///     `bevy::render::render_resource` holds the texture descriptor types:
///     `TextureFormat`,
///     `TextureDescriptor`,
///     `Extent3d`,
///     `TextureDimension`,
///     `TextureUsages`,
///     `TextureViewDescriptor`,
///     `TextureViewDimension`,
///     `TextureDataOrder`,
///     `AstcBlock` and `AstcChannel`.
/// Why:
///     `array_image` spells out every field of its texture descriptor and `Packing::format` names the block formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextureFormat, TextureDescriptor, Extent3d, TextureDimension, TextureUsages } from 'bevy';
/// ```
use bevy::render::render_resource::*;
/// What:
///     `astc` is the module that packs sheets into the block format phones read.
/// Why:
///     `Packing::pack` calls `astc::pack` when the card reads ASTC blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as astc from '../astc.ts';
/// ```
use crate::render::astc;
/// What:
///     `squeeze` is the module that packs sheets into the block format computers read.
/// Why:
///     `Packing::pack` calls `squeeze::squeeze` when the card reads BC blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as squeeze from '../squeeze.ts';
/// ```
use crate::render::squeeze;

/// What:
///     `MIPS` is the number of copies in a sheet's mip chain,
///     counting the full-size copy.
/// Why:
///     `load_sheets` builds each sheet with this many mip levels so distant pictures do not shimmer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIPS = 4;
/// ```
pub(super) const MIPS: usize = 4;

/// How the graphics chip reads packed pictures,
/// a quarter of the size:
/// the way of computers,
/// that of phones,
/// or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packing {
    /// BC blocks,
    /// the format desktop graphics chips read.
    Computer,
    /// ASTC blocks,
    /// the format phones read.
    Phone,
    /// Uncompressed pixels,
    /// for a card that reported neither block format.
    None,
}
/// What:
///     `impl Packing` chooses the packing from the card's formats and packs a picture and gives its texture format.
/// Why:
///     The sheet loader calls these to build each sheet layer in the format the graphics chip can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Static methods of Packing: of(formats), pack(pixels, width) and format().
/// ```
impl Packing {
    /// What:
    ///     `of` picks computer packing when the card reads BC blocks,
    ///     phone packing when it reads ASTC,
    ///     and no packing otherwise.
    /// Why:
    ///     `mod.rs`'s setup passes the card's format support here once at startup,
    ///     so all sheets use the fastest format the card reported.
    pub fn of(can: CompressedImageFormats) -> Self {
        if can.contains(CompressedImageFormats::BC) {
            return Packing::Computer
        } else if can.contains(CompressedImageFormats::ASTC_LDR) {
            return Packing::Phone
        } else {
            return Packing::None
        }
    }
    /// What:
    ///     `pack` compresses one picture's pixels with the chosen packer,
    ///     or copies them unchanged when no packing is chosen.
    /// Why:
    ///     `with_mips` calls it once per mip level so every level ends up in the card's format.
    fn pack(self, px: &[u8], w: usize) -> Vec<u8> {
        match self {
            Packing::Computer => return squeeze::squeeze(px, w),
            Packing::Phone => return astc::pack(px, w),
            Packing::None => return px.to_vec(),
        }
    }
    /// What:
    ///     `format` returns the texture format name for the chosen packing:
    ///     BC7 sRGB,
    ///     ASTC 4x4 sRGB,
    ///     or RGBA8 sRGB.
    /// Why:
    ///     The sheet array picture must declare the pixel format its packed bytes actually have.
    pub(crate) fn format(self) -> TextureFormat {
        match self {
            Packing::Computer => return TextureFormat::Bc7RgbaUnormSrgb,
            Packing::Phone => return TextureFormat::Astc { block: AstcBlock::B4x4, channel: AstcChannel::UnormSrgb },
            Packing::None => return TextureFormat::Rgba8UnormSrgb,
        }
    }
}

/// A square picture and smaller copies of it,
/// one behind the other.
/// Colours count by how opaque they are,
/// so edges stay clean.
/// `skip` leaves out that many of the largest.
pub(super) fn with_mips(px: Vec<u8>, mut w: usize, by_alpha: bool, mips: usize, skip: usize, packing: Packing) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cur = px;
    for level in 0..mips {
        if level > 0 {
            cur = halve(&cur, w, by_alpha);
            w /= 2;
        }
        if level < skip {
            continue;
        }
        out.extend_from_slice(&packing.pack(&cur, w));
    }
    return out
}

/// What:
///     `halve` averages each two-by-two block of pixels into one pixel of half the width,
///     weighting by alpha when `by_alpha` is set and straight averaging otherwise.
/// Why:
///     `with_mips` calls it to build the next smaller copy of a picture,
///     and `closeups.rs` calls it to build the smaller sizes of the close-up pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halve(pixels: Uint8Array, w: number, byAlpha: boolean): Uint8Array {
///   // average each 2x2 block into one pixel
/// }
/// ```
pub(crate) fn halve(cur: &[u8], w: usize, by_alpha: bool) -> Vec<u8> {
    let n = w / 2;
    let mut next = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * 2 * w + x * 2) * 4;
            let four = [i, i + 4, i + w * 4, i + w * 4 + 4];
            let o = (y * n + x) * 4;
            if by_alpha {
                let a: u32 = four.iter().map(|&k| return cur[k + 3] as u32).sum();
                for c in 0..3 {
                    next[o + c] = if a == 0 {
                        (four.iter().map(|&k| return cur[k + c] as u32).sum::<u32>() / 4) as u8
                    } else {
                        (four.iter().map(|&k| return cur[k + c] as u32 * cur[k + 3] as u32).sum::<u32>() / a) as u8
                    };
                }
                next[o + 3] = (a / 4) as u8;
            } else {
                for c in 0..4 {
                    next[o + c] = ((four.iter().map(|&k| return cur[k + c] as u32).sum::<u32>() + 2) / 4) as u8;
                }
            }
        }
    }
    return next
}

/// What:
///     `array_image` builds a Bevy picture from raw data laid out as a texture array of `count` square layers,
///     each `w` pixels wide with `mips` mip levels in the given format and linear filtering.
/// Why:
///     The baked sheets are read by the shader as a texture array so one quad can pick any picture by number,
///     and the close-up and empty pictures use the same layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function arrayImage(data: Uint8Array, count: number, w: number, mips: number, format: TextureFormat): Image {
///   // build an Image with a 2D-array texture descriptor
/// }
/// ```
pub(crate) fn array_image(data: Vec<u8>, count: u32, w: u32, mips: usize, format: TextureFormat) -> Image {
    return Image {
        texture_descriptor: TextureDescriptor {
            label: Some("pictures"),
            size: Extent3d { width: w, height: w, depth_or_array_layers: count },
            mip_level_count: mips as u32,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        },
        texture_view_descriptor: Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() }),
        data: Some(data),
        data_order: TextureDataOrder::LayerMajor,
        sampler: ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            ..default()
        }),
        asset_usage: RenderAssetUsages::RENDER_WORLD,
        ..default()
    }
}

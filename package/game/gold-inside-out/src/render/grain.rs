//! A small repeating noise picture:
//! used for stone,
//! grass,
//! ripples,
//! mist and cloud shadows.
/// What:
///     `RenderAssetUsages` is a set of bit flags that says which worlds keep an asset:
///     the main world,
///     the render world or both.
/// Why:
///     The grain picture is a GPU texture only,
///     so `mipped` asks for `RENDER_WORLD` and need not keep a copy on the processor side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // enum AssetUsage { RenderWorld, MainWorld }
/// ```
use bevy::asset::RenderAssetUsages;
/// What:
///     Four names from Bevy's image module describe how a texture is sampled:
///     `ImageSampler` is the choice of a runtime sampler or a descriptor,
///     `ImageSamplerDescriptor` holds the address and filter modes,
///     `ImageAddressMode::Repeat` wraps coordinates outside 0 to 1,
///     and `ImageFilterMode::Linear` blends neighbouring texels.
/// Why:
///     `repeat_sampler` builds that descriptor so the grain picture tiles seamlessly over the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const sampler = { addressMode: 'repeat', magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear' };
/// ```
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
/// What:
///     `bevy::prelude::*` brings the Bevy names this file uses:
///     `Image` is a texture asset,
///     `default()` builds values from their `Default` implementation,
///     and the rest are the usual prelude types.
/// Why:
///     `grain_image` and `mipped` build `Image` values,
///     and a glob import keeps those names unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Image } from '@bevy';
/// ```
use bevy::prelude::*;
/// What:
///     Five names from Bevy's render resource module describe a texture:
///     `Extent3d` is its width,
///     height and depth,
///     `TextureDescriptor` holds the full texture description,
///     `TextureDimension::D2` makes it a flat two-dimensional picture,
///     `TextureFormat::Rgba8Unorm` is four 8-bit channels in linear order,
///     and `TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST` lets the shader read it and the program copy data into it.
/// Why:
///     `mipped` fills one `TextureDescriptor` so Bevy creates the texture with all its mip levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type TextureDescriptor = { size: Extent3d; mipLevelCount: number; dimension: 'D2'; format: 'Rgba8Unorm'; usage: number };
/// ```
use bevy::render::render_resource::{Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages};

/// What:
///     `N` is the side of the grain picture in texels,
///     256 on each side.
///     The type `usize` is the unsigned integer wide enough to index memory on this platform,
///     the sibling of `u32` and `u64` and `i32`.
/// Why:
///     A power of two lets the texture repeat and halve evenly down to one texel,
///     and `usize` is the type array indexing and `Vec` lengths already use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const N = 256;
/// ```
const N: usize = 256;

/// Smooth noise that repeats after `cells` cells.
fn tile(x: f32, y: f32, cells: i32, seed: u32) -> f32 {
    /// What:
    ///     `rand2` from the land noise module returns a repeatable pseudo-random number from 0 to 1 for one grid cell.
    /// Why:
    ///     `tile` needs the same corner values every run,
    ///     so it reads them from this seeded noise instead of a random generator.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { rand2 } from '../world/noise';
    /// ```
    use crate::world::noise::rand2;
    let (fx, fy) = (x * cells as f32, y * cells as f32);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let (u, v) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let g = |a: i32, b: i32| return rand2(a.rem_euclid(cells), b.rem_euclid(cells), seed);
    let a = g(ix, iy) + (g(ix + 1, iy) - g(ix, iy)) * u;
    let b = g(ix, iy + 1) + (g(ix + 1, iy + 1) - g(ix, iy + 1)) * u;
    return a + (b - a) * v
}

/// What:
///     `cloud(x, y)` sums six layers of tiled smooth noise at `(x, y)`.
///     Each layer doubles the number of cells and keeps 0.55 of the previous layer's weight,
///     and the result is divided by the sum of the weights.
/// Why:
///     The grain picture's red channel is soft cloud-like noise,
///     built from several scales so it has both broad patches and small detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cloud(x: number, y: number): number {
///   let s = 0, a = 1, t = 0, c = 5;
///   for (let o = 0; o < 6; o++) { s += tile(x, y, c, 90 + o) * a; t += a; a *= 0.55; c *= 2; }
///   return s / t;
/// }
/// ```
fn cloud(x: f32, y: f32) -> f32 {
    let (mut s, mut a, mut t, mut c) = (0.0, 1.0, 0.0, 5);
    for o in 0..6 {
        s += tile(x, y, c, 90 + o) * a;
        t += a;
        a *= 0.55;
        c *= 2;
    }
    return s / t
}

/// Red:
/// soft noise.
/// Green:
/// fine noise.
/// Blue and alpha:
/// which way the noise leans.
pub fn grain_image() -> Image {
    let n = N as f32;
    let h: Vec<f32> = (0..N * N).map(|i| return cloud((i % N) as f32 / n, (i / N) as f32 / n)).collect();
    let (lo, hi) = h.iter().fold((9.0f32, -9.0f32), |a, &v| return (a.0.min(v), a.1.max(v)));
    let at = |x: usize, y: usize| return (h[(y % N) * N + x % N] - lo) / (hi - lo);
    let mut px: Vec<[f32; 4]> = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            let dx = at(x + 1, y) - at(x + N - 1, y);
            let dy = at(x, y + 1) - at(x, y + N - 1);
            let f = tile(x as f32 / n, y as f32 / n, 64, 7);
            px.push([at(x, y), f, 0.5 - dx * 3.2, 0.5 - dy * 3.2]);
        }
    }
    return mipped(px, N, N, TextureFormat::Rgba8Unorm)
}

/// Build an image with every smaller size worked out by averaging.
pub fn mipped(mut px: Vec<[f32; 4]>, mut w: usize, mut h: usize, format: TextureFormat) -> Image {
    let (w0, h0) = (w, h);
    let mut data = Vec::new();
    let mut mips = 0;
    loop {
        data.extend(px.iter().flatten().map(|v| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
        mips += 1;
        if w == 1 || h == 1 {
            break;
        }
        let (nw, nh) = (w / 2, h / 2);
        let mut next = Vec::with_capacity(nw * nh);
        for y in 0..nh {
            for x in 0..nw {
                let i = y * 2 * w + x * 2;
                next.push(std::array::from_fn(|c| return (px[i][c] + px[i + 1][c] + px[i + w][c] + px[i + w + 1][c]) * 0.25));
            }
        }
        (px, w, h) = (next, nw, nh);
    }
    return Image {
        data: Some(data),
        texture_descriptor: TextureDescriptor {
            label: None,
            size: Extent3d { width: w0 as u32, height: h0 as u32, depth_or_array_layers: 1 },
            mip_level_count: mips,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        },
        sampler: repeat_sampler(),
        asset_usage: RenderAssetUsages::RENDER_WORLD,
        ..default()
    }
}

/// What:
///     `repeat_sampler()` makes an `ImageSampler` that repeats the picture along both axes and filters it linearly.
///     It also filters between mip levels linearly.
/// Why:
///     Stone,
///     grass,
///     ripples,
///     mist and cloud shadows sample the grain picture over large areas of land,
///     so the texture must wrap at its edges without a seam and blend smoothly at every distance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repeatSampler(): ImageSampler {
///   return { addressModeU: 'repeat', addressModeV: 'repeat', magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear' };
/// }
/// ```
pub fn repeat_sampler() -> ImageSampler {
    return ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

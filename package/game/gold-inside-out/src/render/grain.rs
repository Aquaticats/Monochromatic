//! A small repeating noise picture:
//! used for stone,
//! grass,
//! ripples,
//! mist and cloud shadows.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages};

const N: usize = 256;

/// Smooth noise that repeats after `cells` cells.
fn tile(x: f32, y: f32, cells: i32, seed: u32) -> f32 {
    use crate::world::noise::rand2;
    let (fx, fy) = (x * cells as f32, y * cells as f32);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let (u, v) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let g = |a: i32, b: i32| rand2(a.rem_euclid(cells), b.rem_euclid(cells), seed);
    let a = g(ix, iy) + (g(ix + 1, iy) - g(ix, iy)) * u;
    let b = g(ix, iy + 1) + (g(ix + 1, iy + 1) - g(ix, iy + 1)) * u;
    a + (b - a) * v
}

fn cloud(x: f32, y: f32) -> f32 {
    let (mut s, mut a, mut t, mut c) = (0.0, 1.0, 0.0, 5);
    for o in 0..6 {
        s += tile(x, y, c, 90 + o) * a;
        t += a;
        a *= 0.55;
        c *= 2;
    }
    s / t
}

/// Red:
/// soft noise.
/// Green:
/// fine noise.
/// Blue and alpha:
/// which way the noise leans.
pub fn grain_image() -> Image {
    let n = N as f32;
    let h: Vec<f32> = (0..N * N).map(|i| cloud((i % N) as f32 / n, (i / N) as f32 / n)).collect();
    let (lo, hi) = h.iter().fold((9.0f32, -9.0f32), |a, &v| (a.0.min(v), a.1.max(v)));
    let at = |x: usize, y: usize| (h[(y % N) * N + x % N] - lo) / (hi - lo);
    let mut px: Vec<[f32; 4]> = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            let dx = at(x + 1, y) - at(x + N - 1, y);
            let dy = at(x, y + 1) - at(x, y + N - 1);
            let f = tile(x as f32 / n, y as f32 / n, 64, 7);
            px.push([at(x, y), f, 0.5 - dx * 3.2, 0.5 - dy * 3.2]);
        }
    }
    mipped(px, N, N, TextureFormat::Rgba8Unorm)
}

/// Build an image with every smaller size worked out by averaging.
pub fn mipped(mut px: Vec<[f32; 4]>, mut w: usize, mut h: usize, format: TextureFormat) -> Image {
    let (w0, h0) = (w, h);
    let mut data = Vec::new();
    let mut mips = 0;
    loop {
        data.extend(px.iter().flatten().map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
        mips += 1;
        if w == 1 || h == 1 {
            break;
        }
        let (nw, nh) = (w / 2, h / 2);
        let mut next = Vec::with_capacity(nw * nh);
        for y in 0..nh {
            for x in 0..nw {
                let i = y * 2 * w + x * 2;
                next.push(std::array::from_fn(|c| (px[i][c] + px[i + 1][c] + px[i + w][c] + px[i + w + 1][c]) * 0.25));
            }
        }
        (px, w, h) = (next, nw, nh);
    }
    Image {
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

pub fn repeat_sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

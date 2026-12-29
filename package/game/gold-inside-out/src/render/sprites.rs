//! Everything that moves,
//! glows or smokes:
//! flat quads drawn far to near over the land.
use super::{astc, marks, squeeze};
use super::view::View;
use super::{SceneU, Stage, WORLD_LAYER, pictures};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::{CompressedImageFormats, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::*;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey};

pub const SPRITE_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a03");
/// Most quads on screen at once.
/// More than this are dropped,
/// farthest first.
pub const MAX_SPRITES: usize = 6000;

/// The pictures in the baked sheets,
/// in sheet order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Pic {
    Kestrel,
    Tempest,
    Cinder,
    Anvil,
    Longbow,
    Scythe,
    Broadside,
    Falcon,
    Wraith,
    Scarab,
    Crawler,
    Cannon,
    Gunboat,
    Mine,
    Crystal,
    Rock,
    Coin,
    Prism,
    Golem,
    Manta,
    Seeker,
    // The enemy's copies of your planes, drawn from every side it can be seen from.
    RivalTempest,
    RivalCinder,
    RivalLongbow,
    RivalScythe,
    RivalBroadside,
    RivalFalcon,
    /// In the air:
    /// a missile,
    /// or in other colours a heavy bomb.
    /// And the blade of a Scythe.
    Missile,
    Blade,
}

/// All of them,
/// in the same order.
pub const ALL: [Pic; pictures::PICTURES.len()] = [
    Pic::Kestrel, Pic::Tempest, Pic::Cinder, Pic::Anvil, Pic::Longbow, Pic::Scythe, Pic::Broadside, Pic::Falcon, Pic::Wraith, Pic::Scarab, Pic::Crawler, Pic::Cannon, Pic::Gunboat, Pic::Mine, Pic::Crystal, Pic::Rock, Pic::Coin, Pic::Prism, Pic::Golem, Pic::Manta, Pic::Seeker,
    Pic::RivalTempest, Pic::RivalCinder, Pic::RivalLongbow, Pic::RivalScythe, Pic::RivalBroadside, Pic::RivalFalcon, Pic::Missile, Pic::Blade,
];

#[derive(ShaderType, bytemuck::Pod, bytemuck::Zeroable, Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct Quad {
    pub pos: Vec4,
    pub rot: Vec4,
    pub col: Vec4,
    pub par: Vec4,
}

/// This frame's quads.
/// Refilled every frame.
#[derive(Resource, Default)]
pub struct Sprites {
    pub list: Vec<Quad>,
}

impl Sprites {
    /// A pre-drawn picture.
    /// `flash` whitens it,
    /// `glow` scales its lamps.
    pub fn picture(&mut self, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, pic as u32 as f32, flash, glow) });
    }
    /// The same picture in the plain paint of a factory,
    /// with the number it stamped on it.
    /// 0 leaves it as it is.
    pub fn stamped(&mut self, number: u32, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, (pic as u32 + (number.min(999) << 6)) as f32, flash, glow) });
    }
    /// A picture of one of your planes in the enemy's paint:
    /// black and blood red.
    /// One that a factory
    /// built wears its plain paint and number instead.
    pub fn rival(&mut self, number: u32, pic: Pic, pos: Vec3, r: f32, rot: Quat, tint: Vec4, flash: f32, glow: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: tint, par: Vec4::new(0.0, (pic as u32 + (number.min(999) << 6) + (1 << 16)) as f32, flash, glow) });
    }
    /// The marks of the fight on every picture of a machine since the list was `from` long:
    /// the share of
    /// its hull that is gone,
    /// whether it is painted gold,
    /// and a number that gives it marks of its own.
    pub fn worn(&mut self, from: usize, harm: f32, gold: bool, own: u32) {
        let n = (harm.clamp(0.0, 1.0) * 31.0).ceil() as u32;
        for q in &mut self.list[from..] {
            if q.par.x == 0.0 && marks::stuff(ALL[q.par.y as usize & 63]) != marks::Stuff::None {
                q.par.y += ((n << 17) + ((gold as u32) << 22)) as f32;
                q.par.w += (own % 64 * 8) as f32;
            }
        }
    }
    /// A ball of light with a hot core.
    /// `core` is the share of the radius that is white.
    pub fn glow(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, core: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::ZERO, col: col.extend(a), par: Vec4::new(1.0, 0.0, core, 0.0) });
    }
    pub fn halo(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::ZERO, col: col.extend(a), par: Vec4::new(1.0, 1.0, 0.0, 0.0) });
    }
    pub fn smoke(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, spin: f32, seed: f32, age: f32, heat: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::new(spin, 0.0, 0.0, 0.0), col: col.extend(a), par: Vec4::new(2.0, seed, age, heat) });
    }
    /// Smoke with fire in it that can burn hotter than wood does:
    /// `hue` goes from orange at 0 over
    /// white to blue at 1.
    pub fn flame(&mut self, pos: Vec3, r: f32, col: Vec3, a: f32, spin: f32, seed: f32, age: f32, heat: f32, hue: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::new(spin, hue, 1.0, 0.0), col: col.extend(a), par: Vec4::new(2.0, seed, age, heat) });
    }
    /// A tongue of fire that stands on a spot,
    /// `r` half as high as it is.
    pub fn tongue(&mut self, foot: Vec3, r: f32, seed: f32, a: f32) {
        self.list.push(Quad { pos: (foot + Vec3::Z * r * 0.72).extend(r), rot: Vec4::new(0.0, 0.0, 0.0, 1.0), col: Vec4::new(0.0, 0.0, 0.0, a), par: Vec4::new(2.0, seed, 0.0, 1.0) });
    }
    /// A line of light from `a` to `b`,
    /// brightest at `b`.
    pub fn streak(&mut self, a: Vec3, b: Vec3, w: f32, col: Vec3, alpha: f32, tail: f32) {
        self.list.push(Quad { pos: a.extend(w), rot: (b - a).extend(0.0), col: col.extend(alpha), par: Vec4::new(3.0, 0.0, tail, 0.0) });
    }
    pub fn bolt(&mut self, a: Vec3, b: Vec3, w: f32, col: Vec3, alpha: f32) {
        self.list.push(Quad { pos: a.extend(w), rot: (b - a).extend(0.0), col: col.extend(alpha), par: Vec4::new(5.0, 0.0, 0.0, 0.0) });
    }
    /// A spreading ring that lies in the plane given by `rot`.
    pub fn ring(&mut self, pos: Vec3, r: f32, rot: Quat, col: Vec3, a: f32, thick: f32, seed: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: col.extend(a), par: Vec4::new(4.0, seed, thick, 0.0) });
    }
    /// The light that a swinging blade leaves behind, in the plane given by `rot`: straight ahead is its
    /// +y. The blade is at `angle` to the right of that, and the light goes back by `long` (radians).
    pub fn sweep(&mut self, pos: Vec3, r: f32, rot: Quat, angle: f32, long: f32, col: Vec3, a: f32) {
        self.list.push(Quad { pos: pos.extend(r), rot: Vec4::from(rot), col: col.extend(a), par: Vec4::new(8.0, angle, long, 0.37) });
    }
    /// A sign for the player.
    /// Flat ones lie on the land.
    pub fn mark(&mut self, shape: u32, pos: Vec3, r: f32, flat: bool, turn: f32, col: Vec3, a: f32, through: bool) {
        let rot = if flat { Vec4::from(Quat::from_rotation_z(turn)) } else { Vec4::new(turn, 0.0, 0.0, 0.0) };
        self.list.push(Quad { pos: pos.extend(r), rot, col: col.extend(a), par: Vec4::new(6.0, shape as f32, flat as u32 as f32, through as u32 as f32) });
    }
}

/// The shapes of enemy fire,
/// in the order the shader knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Fired {
    Splinter,
    Slug,
    Hoop,
    Dart,
    Bead,
    Burr,
    Beam,
}
impl Sprites {
    /// An enemy shot from tail to head:
    /// white heart,
    /// coloured ring,
    /// dark edge.
    /// `heart` is the share
    /// of the radius that is white.
    pub fn fired(&mut self, shape: Fired, tail: Vec3, head: Vec3, r: f32, col: Vec3, a: f32, heart: f32, spin: f32) {
        self.list.push(Quad { pos: tail.extend(r), rot: (head - tail).extend(0.0), col: col.extend(a), par: Vec4::new(SHOT, shape as u32 as f32, heart, spin) });
    }
    /// The shade of a shot on the land below it.
    pub fn shade(&mut self, pos: Vec3, r: f32, a: f32) {
        self.mark(4, pos, r, true, 0.0, Vec3::ZERO, a, false);
    }
}
/// The kind of quad that enemy shots use in the shader.
const SHOT: f32 = 7.0;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct SpriteMaterial {
    #[uniform(0)]
    pub scene: SceneU,
    #[texture(1)]
    pub shade_a: Handle<Image>,
    #[texture(8)]
    pub shade_b: Handle<Image>,
    #[texture(2)]
    #[sampler(3)]
    pub grain: Handle<Image>,
    #[texture(4, dimension = "2d_array")]
    pub sheet: Handle<Image>,
    #[texture(5, dimension = "2d_array")]
    #[sampler(6)]
    pub surface: Handle<Image>,
    #[storage(7, read_only)]
    pub quads: Handle<ShaderBuffer>,
    /// Larger pictures of what is close,
    /// and which of them are there:
    /// see closeups.rs.
    #[texture(9, dimension = "2d_array")]
    pub big: Handle<Image>,
    #[texture(10, dimension = "2d_array")]
    pub big_faces: Handle<Image>,
    #[texture(14, dimension = "2d_array")]
    pub big_glow: Handle<Image>,
    #[texture(13, dimension = "2d_array")]
    pub big_depth: Handle<Image>,
    #[storage(11, read_only)]
    pub closeups: Handle<ShaderBuffer>,
    #[texture(12, dimension = "2d_array")]
    pub marks: Handle<Image>,
}
impl Material2d for SpriteMaterial {
    fn vertex_shader() -> ShaderRef {
        SPRITE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SPRITE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
    fn specialize(
        _: &bevy::sprite_render::Material2dPipeline,
        d: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(f) = &mut d.fragment {
            for t in f.targets.iter_mut().flatten() {
                // Colour already multiplied by opacity; opacity 0 simply adds light.
                t.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
            }
        }
        Ok(())
    }
}

macro_rules! sheets {
    ($($n:literal)*) => { &[$((include_bytes!(concat!("../../assets/pictures/colour_", $n, ".webp")), include_bytes!(concat!("../../assets/pictures/surface_", $n, ".webp")))),*] };
}
type Packed = &'static [u8];
const SHEETS: &[(Packed, Packed)] = sheets!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14);

fn unpack(sheet: Packed) -> Vec<u8> {
    Image::from_buffer(sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::RENDER_WORLD)
        .expect("a baked sheet")
        .data
        .expect("pixels")
}

const MIPS: usize = 4;

/// How the graphics chip reads packed pictures,
/// a quarter of the size:
/// the way of computers,
/// that of
/// phones,
/// or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packing {
    Computer,
    Phone,
    None,
}
impl Packing {
    pub fn of(can: CompressedImageFormats) -> Self {
        if can.contains(CompressedImageFormats::BC) {
            Packing::Computer
        } else if can.contains(CompressedImageFormats::ASTC_LDR) {
            Packing::Phone
        } else {
            Packing::None
        }
    }
    fn pack(self, px: &[u8], w: usize) -> Vec<u8> {
        match self {
            Packing::Computer => squeeze::squeeze(px, w),
            Packing::Phone => astc::pack(px, w),
            Packing::None => px.to_vec(),
        }
    }
    pub(super) fn format(self) -> TextureFormat {
        match self {
            Packing::Computer => TextureFormat::Bc7RgbaUnormSrgb,
            Packing::Phone => TextureFormat::Astc { block: AstcBlock::B4x4, channel: AstcChannel::UnormSrgb },
            Packing::None => TextureFormat::Rgba8UnormSrgb,
        }
    }
}

/// A square picture and smaller copies of it,
/// one behind the other.
/// Colours count by how opaque
/// they are,
/// so edges stay clean.
/// `skip` leaves out that many of the largest.
fn with_mips(px: Vec<u8>, mut w: usize, by_alpha: bool, mips: usize, skip: usize, packing: Packing) -> Vec<u8> {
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
    out
}

pub(super) fn halve(cur: &[u8], w: usize, by_alpha: bool) -> Vec<u8> {
    let n = w / 2;
    let mut next = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * 2 * w + x * 2) * 4;
            let four = [i, i + 4, i + w * 4, i + w * 4 + 4];
            let o = (y * n + x) * 4;
            if by_alpha {
                let a: u32 = four.iter().map(|&k| cur[k + 3] as u32).sum();
                for c in 0..3 {
                    next[o + c] = if a == 0 {
                        (four.iter().map(|&k| cur[k + c] as u32).sum::<u32>() / 4) as u8
                    } else {
                        (four.iter().map(|&k| cur[k + c] as u32 * cur[k + 3] as u32).sum::<u32>() / a) as u8
                    };
                }
                next[o + 3] = (a / 4) as u8;
            } else {
                for c in 0..4 {
                    next[o + c] = ((four.iter().map(|&k| cur[k + c] as u32).sum::<u32>() + 2) / 4) as u8;
                }
            }
        }
    }
    next
}

pub(super) fn array_image(data: Vec<u8>, count: u32, w: u32, mips: usize, format: TextureFormat) -> Image {
    Image {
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

/// Small pictures of planes and coins for the instruments and the shop.
#[derive(Resource, Default)]
pub struct Icons(Vec<(Pic, bool, Handle<Image>)>);
impl Icons {
    /// Seen from behind and a little to the side.
    pub fn get(&self, p: Pic) -> Handle<Image> {
        self.find(p, false)
    }
    /// Seen from above,
    /// nose up.
    pub fn above(&self, k: crate::game::planes::Kind) -> Handle<Image> {
        self.find(crate::show::plane_pic(k), true)
    }
    fn find(&self, p: Pic, above: bool) -> Handle<Image> {
        self.0.iter().find(|i| i.0 == p && i.1 == above).map(|i| i.2.clone()).unwrap_or_default()
    }
    pub fn fill(&mut self, list: Vec<(Pic, bool, Image)>, images: &mut Assets<Image>) {
        self.0 = list.into_iter().map(|(p, a, i)| (p, a, images.add(i))).collect();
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
    let (size, div) = (size as usize, pictures::SURFACE_DIV as usize);
    let (cw, sw) = (pictures::SHEET as usize, pictures::SHEET as usize / div);
    let half = size / 2;
    let sun = Vec3::new(-0.45, 0.62, 0.64).normalize();
    let to_light = |v: u8| (v as f32 / 255.0).powf(2.2);
    let mut px = Vec::with_capacity(half * half * 4);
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
            let n = Vec2::new(surface[s] as f32, surface[s + 1] as f32) / 127.5 - 1.0;
            let n = n.extend((1.0 - n.length_squared()).max(0.0).sqrt());
            let glow = surface[s + 3] as f32 / 255.0;
            let c = col / f32::max(a, 0.001);
            let c = c * (0.42 + 1.35 * n.dot(sun).max(0.0)) + c * glow * 1.6;
            for v in [c.x, c.y, c.z] {
                px.push(((v / (1.0 + v * 0.18)).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            }
            px.push((a * 0.25 * 255.0) as u8);
        }
    }
    let px = with_mips(px, half, true, 4, 0, Packing::None);
    let mut img = Image::new_uninit(Extent3d { width: half as u32, height: half as u32, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_descriptor.mip_level_count = 4;
    img.data = Some(px);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, ..default() });
    img
}

/// Decode the sheets and cut the icons.
/// `small` skips the largest size,
/// for cards with little
/// memory.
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
                l0 + (first + j * cols + i) / (per * per) == layer as u32
            })
            .map(|&(p, above, i, j)| (p, above, cut(&c, &n, p, i, j)))
            .collect();
        (with_mips(c, w, true, MIPS, skip, packing), with_mips(n, w / pictures::SURFACE_DIV as usize, false, MIPS - 1, skip, Packing::None), icons)
    };
    // Each sheet goes straight to its place. A few at a time: an open sheet takes a lot of memory.
    let bytes = |w: usize, mips: usize, pixel: usize| (skip..mips).map(|m| (w >> m) * (w >> m) * 4 / pixel).sum::<usize>();
    let (cb, nb) = (bytes(w, MIPS, if packing == Packing::None { 1 } else { 4 }), bytes(w / pictures::SURFACE_DIV as usize, MIPS - 1, 1));
    let (mut c, mut n) = (vec![0u8; cb * SHEETS.len()], vec![0u8; nb * SHEETS.len()]);
    let jobs = std::sync::Mutex::new(c.chunks_exact_mut(cb).zip(n.chunks_exact_mut(nb)).enumerate());
    let cut = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, if cfg!(target_os = "android") { 4 } else { 8 });
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((layer, (to_c, to_n))) = jobs.lock().unwrap().next() else { break };
                    let (a, b, icons) = one(layer);
                    to_c.copy_from_slice(&a);
                    to_n.copy_from_slice(&b);
                    cut.lock().unwrap().push((layer, icons));
                }
            });
        }
    });
    let mut cut = cut.into_inner().unwrap();
    cut.sort_by_key(|c| c.0);
    let count = SHEETS.len() as u32;
    (
        array_image(c, count, pictures::SHEET >> skip, MIPS - skip, packing.format()),
        array_image(n, count, pictures::SHEET / pictures::SURFACE_DIV >> skip, MIPS - 1 - skip, TextureFormat::Rgba8Unorm),
        cut.into_iter().flat_map(|c| c.1).collect(),
    )
}

/// The picture tables as shader source.
pub fn tables() -> String {
    let n = pictures::PICTURES.len();
    let rows: Vec<String> = pictures::PICTURES.iter().map(|p| format!("vec4<u32>({}u, {}u, {}u, {}u)", p.1, p.2, p.3, p.4)).collect();
    let grid: Vec<String> = pictures::PICTURES.iter().map(|p| format!("vec2<u32>({}u, {}u)", p.5, p.6)).collect();
    // The large pictures: columns, rows, and how many come before them.
    #[cfg(not(target_os = "android"))]
    let close: Vec<String> = (0..n).map(|m| (super::closeups::grid(m), super::closeups::first(m))).map(|(g, f)| format!("vec3<u32>({}u, {}u, {f}u)", g.x, g.y)).collect();
    #[cfg(target_os = "android")]
    let close = vec!["vec3<u32>(2u, 2u, 0u)"; n];
    // What each is made of, for the marks of a fight.
    let stuff: Vec<String> = ALL.iter().map(|&p| format!("{}u", marks::stuff(p) as u32)).collect();
    // Each picture's number by its name, for the shader's own lists.
    let names: String = pictures::PICTURES.iter().enumerate().map(|(i, p)| format!("const PIC_{} = {i}u;\n", p.0.to_uppercase())).collect();
    format!(
        "{names}const SHEET = {}u;\nvar<private> MODELS: array<vec4<u32>, {n}> = array<vec4<u32>, {n}>({});\nvar<private> GRID: array<vec2<u32>, {n}> = array<vec2<u32>, {n}>({});\nvar<private> CLOSE: array<vec3<u32>, {n}> = array<vec3<u32>, {n}>({});\nvar<private> STUFF: array<u32, {n}> = array<u32, {n}>({});\n",
        pictures::SHEET,
        rows.join(", "),
        grid.join(", "),
        close.join(", "),
        stuff.join(", ")
    )
}

/// One mesh of numbered corners;
/// the shader looks the rest up by number.
pub fn quad_mesh() -> Mesh {
    let mut pos = Vec::with_capacity(MAX_SPRITES * 4);
    let mut idx = Vec::with_capacity(MAX_SPRITES * 6);
    for i in 0..MAX_SPRITES as u32 {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            pos.push([x, y, i as f32]);
        }
        let b = i * 4;
        idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_indices(Indices::U32(idx))
}

pub fn spawn(commands: &mut Commands, mesh: Handle<Mesh>, mat: Handle<SpriteMaterial>) {
    commands.spawn((Mesh2d(mesh), MeshMaterial2d(mat), NoFrustumCulling, WORLD_LAYER));
}

/// Sort far to near and hand the quads to the shader.
pub fn send(mut sprites: ResMut<Sprites>, view: Res<View>, stage: Res<Stage>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut order: Local<Vec<(f32, u32)>>) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    order.clear();
    let depth = |p: Vec3| (p - view.pos).dot(view.fwd);
    // Machines and planes: solid things that a shot may pass behind.
    let solid: Vec<(Vec3, f32, f32)> = sprites.list.iter().filter(|q| q.par.x == 0.0 && q.pos.w > 4.0).map(|q| (q.pos.truncate(), q.pos.w, depth(q.pos.truncate()))).collect();
    for (i, q) in sprites.list.iter().enumerate() {
        let long = matches!(q.par.x as u32, 3 | 5 | 7);
        let mid = q.pos.truncate() + if long { q.rot.truncate() * 0.5 } else { Vec3::ZERO };
        let z = depth(mid);
        // Behind the camera or lost in the haze.
        if z < 4.0 || z > 560.0 {
            continue;
        }
        if q.par.x == SHOT {
            // Enemy fire is drawn over smoke and explosions, but behind any plane or machine that is
            // in front of it.
            let to = (mid - view.pos) / z;
            let front = solid.iter().filter(|(p, r, d)| *d < z - r * 0.4 && ((p - view.pos) / *d - to).length() < (r + q.pos.w) / *d).map(|s| s.2).fold(0.0, f32::max);
            order.push((if front > 0.0 { front + 0.01 } else { z * 0.001 - 100.0 }, i as u32));
            continue;
        }
        // Light goes on top of solid things at the same distance.
        let nudge = match q.par.x as u32 {
            0 => 0.0,
            6 => -6.0,
            _ => -q.pos.w * 0.5,
        };
        order.push((z + nudge, i as u32));
    }
    order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let skip = order.len().saturating_sub(MAX_SPRITES);
    let mut out: Vec<Quad> = order[skip..].iter().map(|&(_, i)| sprites.list[i as usize]).collect();
    if out.is_empty() {
        out.push(Quad::default());
    }
    if let Some(mut b) = buffers.get_mut(&stage.quads) {
        *b = ShaderBuffer::from(out);
    }
    sprites.list.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The list of pictures by name and the baked sheets must be in the same order.
    #[test]
    fn pictures_have_their_own_names() {
        let last = Pic::Blade as usize;
        assert_eq!(last + 1, pictures::PICTURES.len());
        for (i, p) in pictures::PICTURES.iter().enumerate() {
            let pic = ALL[i];
            assert_eq!(pic as usize, i);
            assert_eq!(format!("{pic:?}").to_lowercase(), p.0.replace('_', ""));
        }
        assert_eq!(SHEETS.len(), pictures::LAYERS as usize);
    }

    /// Loads everything once,
    /// the way HOW says.
    /// Prints how long it took and the most memory it held.
    #[test]
    #[ignore = "to measure"]
    fn loading() {
        let how = match std::env::var("HOW").as_deref() {
            Ok("phone") => (false, Packing::Phone),
            Ok("small") => (true, Packing::None),
            _ => (false, Packing::Computer),
        };
        let t = std::time::Instant::now();
        let (a, b, icons) = load_sheets(how.0, how.1);
        let peak = std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmHWM")).unwrap().to_owned();
        println!("{how:?}: {:.1} s, {peak}, pictures {} MB, {} icons", t.elapsed().as_secs_f32(), (a.data.unwrap().len() + b.data.unwrap().len()) >> 20, icons.len());
    }
}

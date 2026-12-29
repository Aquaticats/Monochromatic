//! Drawing,
//! in four steps:
//! the land,
//! as small as the card needs it;
//! the land put together at the size of
//! the window from this frame and the ones before,
//! so it is sharp and holds still;
//! the planes,
//! shots and
//! smoke on top of it,
//! always at the size of the window;
//! and a finishing step that puts the picture in
//! the window.
//! The interface sits on top.
pub mod daylight;
pub mod finish;
pub mod grain;
pub mod land;
pub mod marks;
pub mod pictures;
pub mod sprites;
pub mod astc;
#[cfg(not(target_os = "android"))]
pub mod closeups;
pub mod squeeze;
pub mod stream;
pub mod view;

use crate::tuning as t;
use crate::world::terrain::Terrain;
use bevy::camera::{Hdr, RenderTarget, visibility::NoFrustumCulling, visibility::RenderLayers};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats, ImageSampler};
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::{AsBindGroup, ShaderType, TextureFormat};
use bevy::render::RenderApp;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use stream::{StreamPlugin, make_textures};
use sprites::{Quad, SpriteMaterial};
pub use sprites::{Fired, Icons, Pic, Sprites};
pub use view::View;

const WORLD_LAYER: RenderLayers = RenderLayers::layer(1);
const SCREEN_LAYER: RenderLayers = RenderLayers::layer(0);

pub const MAX_LIGHTS: usize = 128;
pub const MAX_BEAMS: usize = 2;
/// The land in view in squares of `GRID_CELL` units,
/// across and along.
/// The same numbers stand in common.wgsl.
const GRID: (usize, usize) = (16, 22);
const GRID_CELL: f32 = 20.0;
pub const MAX_CASTERS: usize = 16;

#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct LightU {
    pub pos: Vec4,
    pub col: Vec4,
    /// Of a beam:
    /// where it points,
    /// and the cosine of half its width.
    pub way: Vec4,
}
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct CasterU {
    pub pos: Vec4,
    pub rot: Vec4,
    pub model: Vec4,
}
/// Everything the shaders need to know about this frame.
#[derive(ShaderType, Clone, Copy, Debug)]
pub struct SceneU {
    pub cam: Vec4,
    pub fwd: Vec4,
    pub up: Vec4,
    pub view: Vec4,
    pub sun: Vec4,
    pub sun_col: Vec4,
    pub sky_col: Vec4,
    pub gnd_col: Vec4,
    pub fog_col: Vec4,
    pub low_col: Vec4,
    pub high_col: Vec4,
    pub misc: Vec4,
    pub counts: UVec4,
    pub grid: Vec4,
    pub lights: [LightU; MAX_LIGHTS],
    pub beams: [LightU; MAX_BEAMS],
    pub casters: [CasterU; MAX_CASTERS],
    pub near: [UVec4; GRID.0 * GRID.1],
}
impl Default for SceneU {
    fn default() -> Self {
        let (v, l, c) = (Vec4::ZERO, LightU::default(), CasterU::default());
        SceneU { cam: v, fwd: v, up: v, view: v, sun: v, sun_col: v, sky_col: v, gnd_col: v, fog_col: v, low_col: v, high_col: v, misc: v, counts: UVec4::ZERO, grid: v, lights: [l; MAX_LIGHTS], beams: [l; MAX_BEAMS], casters: [c; MAX_CASTERS], near: [UVec4::ZERO; GRID.0 * GRID.1] }
    }
}

#[derive(ShaderType, bytemuck::Pod, bytemuck::Zeroable, Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct BuildingU {
    pub a: Vec4,
    pub b: Vec4,
    pub c: Vec4,
    pub d: Vec4,
}

const GROUND_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a01");
const FINISH_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a02");
const STEADY_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a04");
const LAND_SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a05");

#[derive(AsBindGroup, Clone)]
pub struct GroundMaterial {
    #[uniform(0)]
    pub scene: SceneU,
    #[texture(1, sample_type = "u_int")]
    height: Handle<Image>,
    #[texture(2)]
    normal: Handle<Image>,
    #[texture(3)]
    colour: Handle<Image>,
    #[texture(4)]
    shade_a: Handle<Image>,
    #[texture(11)]
    shade_b: Handle<Image>,
    #[texture(5, sample_type = "u_int")]
    id: Handle<Image>,
    #[texture(6)]
    #[sampler(7)]
    grain: Handle<Image>,
    #[storage(8, read_only)]
    buildings: Handle<ShaderBuffer>,
    #[texture(9, dimension = "2d_array")]
    #[sampler(10)]
    sheet: Handle<Image>,
    #[texture(12, dimension = "2d_array")]
    marks: Handle<Image>,
}
/// This frame's camera and the last one's.
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct SteadyU {
    cam: Vec4,
    fwd: Vec4,
    up: Vec4,
    was_cam: Vec4,
    was_fwd: Vec4,
    was_up: Vec4,
    b: Vec4,
}
#[derive(AsBindGroup, Clone)]
pub struct SteadyMaterial {
    #[texture(0)]
    now: Handle<Image>,
    #[texture(1)]
    #[sampler(2)]
    past: Handle<Image>,
    #[uniform(3)]
    s: SteadyU,
}
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct LandMaterial {
    #[texture(0)]
    land: Handle<Image>,
}
impl Material2d for LandMaterial {
    fn vertex_shader() -> ShaderRef {
        LAND_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        LAND_SHADER.into()
    }
}

/// Numbers for the finishing step.
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct FinishU {
    pub a: Vec4,
    pub b: Vec4,
}
/// Whether something that only makes the picture nicer is there.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Want {
    /// While the card keeps up.
    #[default]
    Auto,
    On,
    Off,
}
impl Want {
    pub fn name(self) -> &'static str {
        match self {
            Want::Auto => "auto",
            Want::On => "on",
            Want::Off => "off",
        }
    }
    pub fn turned(self, dir: i32) -> Self {
        const ALL: [Want; 3] = [Want::Auto, Want::On, Want::Off];
        ALL[(self as i32 + dir).rem_euclid(3) as usize]
    }
}

/// Picture settings,
/// changeable while the game runs.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Quality {
    /// Size at which the land is drawn,
    /// compared with the window,
    /// 0.2 to 2.
    /// Planes,
    /// shots and smoke are never
    /// drawn smaller than the window.
    /// Above 1 everything is drawn bigger.
    pub scale: f32,
    /// The game picks the size:
    /// small at first,
    /// and bigger while the card keeps up.
    pub auto: bool,
    /// What water mirrors,
    /// besides the sky.
    pub reflections: Want,
    pub smooth_edges: bool,
    /// Blend every frame of the ground with the ones before it.
    pub steady: bool,
    pub glow: Want,
}
/// Ray steps for reflections when they are on.
const REFLECTIONS: f32 = 40.0;
impl Default for Quality {
    fn default() -> Self {
        // A phone would only get warm from mirrors in the water.
        let phone = cfg!(target_os = "android");
        Quality { scale: if phone { 0.6 } else { 1.0 }, auto: true, reflections: if phone { Want::Off } else { Want::Auto }, smooth_edges: true, steady: true, glow: Want::Auto }
    }
}

/// How much there is of each extra right now,
/// from 0 to 1.
/// They come and go softly.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Extras {
    pub glow: f32,
    pub water: f32,
    /// How many of those that are left to the game it wants.
    /// In the order of `Extras::ORDER`.
    pub granted: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    Glow,
    Water,
}
impl Extras {
    /// What comes first shows more for what it costs.
    pub const ORDER: [Extra; 2] = [Extra::Glow, Extra::Water];
    /// Those that are left to the game.
    pub fn open(q: &Quality) -> Vec<Extra> {
        Self::ORDER.into_iter().filter(|e| (if *e == Extra::Glow { q.glow } else { q.reflections }) == Want::Auto).collect()
    }
}
impl Default for Extras {
    fn default() -> Self {
        Extras { glow: 1.0, water: 1.0, granted: Self::ORDER.len() }
    }
}
/// Slowly on,
/// a little quicker off.
fn ease_extras(q: Res<Quality>, time: Res<Time<bevy::time::Real>>, mut x: ResMut<Extras>) {
    let granted = Extras::open(&q);
    let granted = &granted[..x.granted.min(granted.len())];
    let dt = time.delta_secs().min(0.1);
    let to = |want: Want, e: Extra, now: f32| {
        let on = want == Want::On || want == Want::Auto && granted.contains(&e);
        if on { (now + dt / 1.6).min(1.0) } else { (now - dt / 0.7).max(0.0) }
    };
    let new = Extras { glow: to(q.glow, Extra::Glow, x.glow), water: to(q.reflections, Extra::Water, x.water), ..*x };
    x.set_if_neq(new);
}

/// Present when the player asked for smaller pictures,
/// to save graphics memory.
#[derive(Resource)]
pub struct SmallPictures;

/// Handles the per-frame systems need.
#[derive(Resource)]
pub struct Stage {
    ground: GroundMaterial,
    /// The land as this frame sees it,
    /// and how far each square of its pixels can see.
    raw: Handle<Image>,
    far: Handle<Image>,
    /// The finished land:
    /// one holds the last frame,
    /// the other gets this one,
    /// by turns.
    held: [Handle<Image>; 2],
    land: Handle<LandMaterial>,
    pub buildings: Handle<ShaderBuffer>,
    pub sprites: Handle<SpriteMaterial>,
    pub quads: Handle<ShaderBuffer>,
    /// Size of the finished picture,
    /// and of the land in it.
    full: UVec2,
    small: UVec2,
}

#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct WorldCamera;
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct ScreenCamera;

/// Values other systems set for this frame's picture.
#[derive(Resource, Default)]
pub struct FrameLook {
    pub lights: Vec<LightU>,
    pub beams: Vec<LightU>,
    pub casters: Vec<CasterU>,
    pub finish: FinishU,
    pub time: f32,
    /// The hour in the valley.
    /// It goes on past 24.
    pub hours: f64,
    /// For making pictures:
    /// hours added to the clock.
    pub shift: f64,
}

#[allow(clippy::too_many_arguments)]
pub fn setup(
    mut commands: Commands,
    mut icons: ResMut<Icons>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lands: ResMut<Assets<LandMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
    small: Option<Res<SmallPictures>>,
    packs: Option<Res<CompressedImageFormatSupport>>,
) {
    let packing = sprites::Packing::of(packs.map_or(CompressedImageFormats::NONE, |p| p.0));
    // A phone whose chip reads no packed pictures gets them at half size.
    let small = small.is_some() || cfg!(target_os = "android") && packing == sprites::Packing::None;
    let (sheet, surface, cut) = sprites::load_sheets(small, packing);
    info!("Pictures: {}, {packing:?} packing", if small { "half size" } else { "full size" });
    icons.fill(cut, &mut images);
    let (sheet, surface) = (images.add(sheet), images.add(surface));
    let quads = buffers.add(ShaderBuffer::from(vec![Quad::default(); 1]));
    let tex = make_textures(&mut images);
    let grain = images.add(grain::grain_image());
    let marks = images.add(marks::marks_image());
    let buildings = buffers.add(ShaderBuffer::from(vec![BuildingU::default(); 1]));
    let mut sheet_of = |format: TextureFormat| {
        let mut i = Image::new_target_texture(64, 36, format, None);
        // Nothing to copy to the card: that would take a while at every change of the size.
        i.data = None;
        i.copy_on_resize = false;
        i.sampler = ImageSampler::linear();
        images.add(i)
    };
    let half = TextureFormat::Rgba16Float;
    let (raw, held, far) = (sheet_of(half), [sheet_of(half), sheet_of(half)], sheet_of(TextureFormat::R32Float));
    let ground = GroundMaterial {
        scene: SceneU::default(),
        height: tex.height.clone(),
        normal: tex.normal.clone(),
        colour: tex.colour.clone(),
        shade_a: tex.shade[0].clone(),
        shade_b: tex.shade[1].clone(),
        id: tex.id.clone(),
        grain: grain.clone(),
        buildings: buildings.clone(),
        sheet: sheet.clone(),
        marks: marks.clone(),
    };
    // Nothing there yet.
    let mut none = || images.add(sprites::array_image(vec![0; 4], 1, 1, 1, TextureFormat::Rgba8Unorm));
    let (big, big_faces, big_glow, big_depth, closeups) = (none(), none(), none(), none(), buffers.add(ShaderBuffer::from(vec![UVec2::ZERO; 1])));
    let pic = pics.add(SpriteMaterial { scene: SceneU::default(), shade_a: tex.shade[0].clone(), shade_b: tex.shade[1].clone(), grain, marks, sheet, surface, quads: quads.clone(), big, big_faces, big_glow, big_depth, closeups });
    sprites::spawn(&mut commands, meshes.add(sprites::quad_mesh()), pic.clone());
    let quad = meshes.add(Rectangle::default());
    let land = lands.add(LandMaterial { land: held[1].clone() });
    // It draws into pictures of its own, and the finishing step reads them from there. The land covers all
    // of it, so nothing has to be wiped first.
    let full = UVec2::new(64, 36);
    commands.spawn((Camera2d, Camera { order: -1, clear_color: ClearColorConfig::None, ..default() }, RenderTarget::None { size: full }, Hdr, Msaa::Off, Tonemapping::None, bloom(), WorldCamera, WORLD_LAYER));
    commands.spawn((Mesh2d(quad), MeshMaterial2d(land.clone()), NoFrustumCulling, WORLD_LAYER));
    commands.spawn((
        Camera2d,
        Camera { order: 0, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        Msaa::Off,
        Tonemapping::None,
        IsDefaultUiCamera,
        ScreenCamera,
        SCREEN_LAYER,
    ));
    commands.insert_resource(tex);
    commands.insert_resource(Stage { ground, raw, far, held, land, buildings, sprites: pic, quads, full, small: full });
}

fn bloom() -> Bloom {
    Bloom {
        intensity: 0.13,
        low_frequency_boost: 0.25,
        low_frequency_boost_curvature: 0.6,
        high_pass_frequency: 0.65,
        prefilter: BloomPrefilter { threshold: 1.25, threshold_softness: 0.4 },
        composite_mode: BloomCompositeMode::Additive,
        ..Bloom::NATURAL
    }
}
fn switch_glow(mut commands: Commands, x: Res<Extras>, mut cam: Query<(Entity, Option<&mut Bloom>), With<WorldCamera>>) {
    for (e, has) in &mut cam {
        let want = Bloom { intensity: bloom().intensity * x.glow, ..bloom() };
        match has {
            Some(mut b) if x.glow > 0.0 => b.intensity = want.intensity,
            Some(_) => {
                commands.entity(e).remove::<Bloom>();
            }
            None if x.glow > 0.0 => {
                commands.entity(e).insert(want);
            }
            None => {}
        }
    }
}

/// The part of the window that the picture fills:
/// its corner and its size.
/// The shape stays between 16:10 and
/// 2.2:1,
/// with bars outside that.
pub fn between_bars(window: UVec2) -> (UVec2, UVec2) {
    let w = window.max(UVec2::splat(16));
    let shape = w.x as f32 / w.y as f32;
    let size = if shape > t::WIDEST {
        UVec2::new((w.y as f32 * t::WIDEST) as u32, w.y)
    } else if shape < t::TALLEST {
        UVec2::new(w.x, (w.x as f32 / t::TALLEST) as u32)
    } else {
        w
    };
    ((w - size) / 2, size)
}

/// Match the pictures and the cameras to the window.
fn fit(
    window: Single<&Window>,
    quality: Res<Quality>,
    mut stage: ResMut<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut view: ResMut<View>,
    mut cam: Single<&mut Camera, With<ScreenCamera>>,
    mut world: Single<&mut RenderTarget, With<WorldCamera>>,
) {
    let (corner, size) = between_bars(window.physical_size());
    let (vw, vh) = (size.x, size.y);
    view.aspect = vh as f32 / vw as f32;
    let rect = bevy::camera::Viewport { physical_position: corner, physical_size: size, ..default() };
    let same = cam.viewport.as_ref().is_some_and(|v| v.physical_position == rect.physical_position && v.physical_size == rect.physical_size);
    if !same {
        cam.viewport = Some(rect);
    }
    let sized = |k: f32| UVec2::new(((vw as f32 * k) as u32).max(64), ((vh as f32 * k) as u32).max(36));
    (stage.full, stage.small) = (sized(quality.scale.max(1.0)), sized(quality.scale));
    let full = stage.full;
    if !matches!(**world, RenderTarget::None { size } if size == full) {
        **world = RenderTarget::None { size: full };
    }
    // The finished land changes its size when it is drawn: see `compose`.
    size_to(&mut images, &stage.raw, stage.small);
    size_to(&mut images, &stage.far, stage.small.map(|n| n.div_ceil(land::SQUARE)));
}
fn size_to(images: &mut Assets<Image>, h: &Handle<Image>, want: UVec2) {
    if images.get(h).is_some_and(|i| i.size() != want)
        && let Some(mut img) = images.get_mut(h)
    {
        img.resize(bevy::render::render_resource::Extent3d { width: want.x, height: want.y, depth_or_array_layers: 1 });
    }
}

/// Where inside its pixels each frame looks:
/// spots that fill a pixel evenly.
/// The more pixels of the
/// finished land there are in one of them,
/// the more spots.
fn shift(n: u32, grow: f32) -> Vec2 {
    let round = (16.0 * grow * grow).ceil() as u32;
    let part = |base: u32| {
        let (mut n, mut f, mut r) = (n % round + 1, 1.0, 0.0);
        while n > 0 {
            f /= base as f32;
            r += f * (n % base) as f32;
            n /= base;
        }
        r - 0.5
    };
    Vec2::new(part(2), part(3))
}

/// The last frame's camera.
#[derive(Default)]
pub struct Before {
    seen: Option<View>,
    turn: u32,
}

/// Fill in the numbers the shaders use this frame.
#[allow(clippy::too_many_arguments)]
pub fn compose(
    time: Res<Time>,
    mut before: Local<Before>,
    mut commands: Commands,
    mut lands: ResMut<Assets<LandMaterial>>,
    view: Res<View>,
    (look, shades, extras): (Res<FrameLook>, Res<stream::Shades>, Res<Extras>),
    quality: Res<Quality>,
    stage: Res<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
) {
    let (size, full) = (stage.small.as_vec2(), stage.full.as_vec2());
    // How many pixels of the finished land go into one of this frame's, along one side.
    let grow = full.x / size.x;
    before.turn = before.turn.wrapping_add(1);
    let off = if quality.steady { shift(before.turn, grow) } else { Vec2::ZERO };
    let day = daylight::light(look.hours.rem_euclid(24.0) as f32);
    let mut s = SceneU {
        cam: view.pos.extend(view.k),
        fwd: view.fwd.extend(off.x),
        up: view.up.extend(off.y),
        view: Vec4::new(size.x, size.y, view.aspect, look.time),
        sun: day.to.extend(day.night),
        sun_col: day.key.extend(if quality.steady { 1.0 / grow } else { 1.0 }),
        sky_col: day.sky.extend(0.0),
        gnd_col: day.ground.extend(extras.water),
        fog_col: day.air.extend(205.0),
        low_col: day.low.extend(day.lamps),
        high_col: day.high.extend(shades.blend),
        // Blended frames smooth by themselves, so the maps can be read a little sharper.
        misc: Vec4::new(108.0, 330.0, if extras.water > 0.0 { REFLECTIONS } else { 0.0 }, if quality.steady { 0.75 } else { 0.0 }),
        counts: UVec4::new(look.beams.len().min(MAX_BEAMS) as u32, look.casters.len().min(MAX_CASTERS) as u32, 0, 224),
        ..default()
    };
    // Which lamps reach which square of the land.
    let corner = Vec2::new(-(GRID.0 as f32) * 0.5, (view.pos.y / GRID_CELL).floor() - 1.0) * GRID_CELL;
    s.grid = corner.extend(0.0).extend(0.0);
    for (i, (o, l)) in s.lights.iter_mut().zip(&look.lights).enumerate() {
        *o = *l;
        let (at, r) = ((l.pos.truncate().truncate() - corner) / GRID_CELL, l.pos.w / GRID_CELL);
        let cells = |c: f32, n: usize| (c - r).floor().max(0.0) as usize..((c + r).floor() + 1.0).clamp(0.0, n as f32) as usize;
        for y in cells(at.y, GRID.1) {
            for x in cells(at.x, GRID.0) {
                let q = at.clamp(Vec2::new(x as f32, y as f32), Vec2::new(x as f32 + 1.0, y as f32 + 1.0));
                if q.distance_squared(at) < r * r {
                    s.near[y * GRID.0 + x][i / 32] |= 1 << (i % 32);
                }
            }
        }
    }
    for (o, l) in s.beams.iter_mut().zip(&look.beams) {
        *o = *l;
    }
    for (o, c) in s.casters.iter_mut().zip(&look.casters) {
        *o = *c;
    }
    // The frame before counts only when it shows nearly the same place.
    let past = before.seen.filter(|v| quality.steady && v.pos.distance_squared(view.pos) < 900.0);
    // A small land knows less about each pixel of the window, so it needs a few more frames to agree on one.
        let share = if past.is_some() { (1.0 - (-time.delta_secs() * 6.3 / grow.max(1.0).sqrt()).exp()).clamp(0.03, 0.25) } else { 1.0 };
    let was = past.unwrap_or(*view);
    before.seen = Some(*view);
    let new = &stage.held[(before.turn % 2) as usize];
    // The one with the last frame keeps its size, so nothing is lost when the size changes.
    size_to(&mut images, new, stage.full);
    commands.insert_resource(land::Orders {
        ground: GroundMaterial { scene: s, ..stage.ground.clone() },
        far: land::FarMaterial { far: stage.far.clone() },
        steady: SteadyMaterial {
            now: stage.raw.clone(),
            past: stage.held[(before.turn % 2) as usize ^ 1].clone(),
            s: SteadyU { cam: s.cam, fwd: s.fwd, up: s.up, was_cam: was.pos.extend(was.k), was_fwd: was.fwd.extend(0.0), was_up: was.up.extend(0.0), b: Vec4::new(share, view.aspect, full.x, full.y) },
        },
        raw: stage.raw.clone(),
        done: new.clone(),
    });
    if let Some(mut m) = lands.get_mut(&stage.land) {
        m.land = new.clone();
    }
    // Everything on top of the land is drawn at the full size.
    s.view = Vec4::new(full.x, full.y, view.aspect, look.time);
    if let Some(mut m) = pics.get_mut(&stage.sprites) {
        m.scene = s;
    }
    let mut f = look.finish;
    f.a.z = look.time.fract();
    f.b.x = quality.smooth_edges as u32 as f32;
    f.b.y = if quality.steady { 0.4 } else { 0.0 };
    commands.insert_resource(finish::Finish(f));
}

/// Tell the shader about the buildings.
fn send_buildings(terrain: Res<Terrain>, stage: Res<Stage>, mut buffers: ResMut<Assets<ShaderBuffer>>, state: Option<Res<BuildingLook>>) {
    let list: Vec<BuildingU> = terrain
        .sites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let l = state.as_ref().and_then(|b| b.0.get(i)).copied().unwrap_or(BuildingState { power: 1.0, ..default() });
            BuildingU {
                a: Vec4::new(s.pos.x, s.pos.y, s.base, s.tall),
                b: Vec4::new(s.r, s.rot, s.kind as u32 as f32, l.power),
                c: Vec4::new(l.flash, l.ruin, l.heat, i as f32 * 3.7),
                d: Vec4::new(l.neon, neon_hue(s.kind as u32, i), l.harm, 0.0),
            }
        })
        .collect();
    if let Some(mut b) = buffers.get_mut(&stage.buildings) {
        *b = ShaderBuffer::from(list);
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct BuildingState {
    /// Lights on.
    /// For a pad:
    /// 1 when it is yours.
    pub power: f32,
    pub flash: f32,
    pub ruin: f32,
    pub heat: f32,
    /// The lights that burn only at night.
    pub neon: f32,
    /// The share of its hull that is gone,
    /// while it stands.
    pub harm: f32,
}
/// Where in the round of night colours a building starts.
pub fn neon_hue(kind: u32, i: usize) -> f32 {
    (kind as f32 * 0.19 + i as f32 * 0.037).fract()
}
/// Colours of the night,
/// the same as in common.wgsl:
/// green,
/// cyan,
/// blue,
/// violet,
/// pink and back.
pub fn led(x: f32) -> Vec3 {
    const C: [Vec3; 6] = [Vec3::new(0.06, 1.00, 0.42), Vec3::new(0.03, 0.80, 1.00), Vec3::new(0.10, 0.28, 1.25), Vec3::new(0.50, 0.10, 1.20), Vec3::new(1.10, 0.06, 0.78), Vec3::new(1.10, 0.06, 0.78)];
    let t = (x.rem_euclid(1.0) * 2.0 - 1.0).abs() * 4.0;
    C[t as usize].lerp(C[t as usize + 1], t.fract())
}
/// How each building looks right now,
/// in the order of the level's list.
#[derive(Resource, Default)]
pub struct BuildingLook(pub Vec<BuildingState>);

/// The shaders.
/// They are plain text put together here:
/// shared parts first.
fn shader_texts() -> [(&'static str, String); 5] {
    let tables = include_str!("pictures.wgsl").replace("//TABLES", &sprites::tables());
    let join = |body: &str| format!("{}\n{tables}\n{}", include_str!("common.wgsl"), body.replace("//LIGHT", include_str!("light.wgsl")).replace("//MARKS", include_str!("marks.wgsl")));
    let ground = join(include_str!("ground.wgsl"));
    let ground = if std::env::var_os("PLANE_STEPS").is_some() { ground.replace("//DEBUG ", "") } else { ground };
    [
        ("ground.wgsl", ground),
        ("sprites.wgsl", join(include_str!("sprites.wgsl"))),
        ("steady.wgsl", include_str!("steady.wgsl").into()),
        ("land.wgsl", include_str!("land.wgsl").into()),
        ("finish.wgsl", include_str!("finish.wgsl").into()),
    ]
}

#[cfg(test)]
mod tests {
    /// A mistake in a shader shows only when the game draws:
    /// find it before.
    #[test]
    fn shaders_are_in_order() {
        for (name, text) in super::shader_texts() {
            let module = naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&text)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&text)));
        }
    }
}

pub struct DrawPlugin;
impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            for ((name, text), handle) in shader_texts().into_iter().zip([GROUND_SHADER, sprites::SPRITE_SHADER, STEADY_SHADER, LAND_SHADER, FINISH_SHADER]) {
                let _ = shaders.insert(handle.id(), Shader::from_wgsl(text, name));
            }
        }
        app.add_plugins((StreamPlugin, Material2dPlugin::<LandMaterial>::default(), Material2dPlugin::<SpriteMaterial>::default(), ExtractComponentPlugin::<WorldCamera>::default(), ExtractComponentPlugin::<ScreenCamera>::default()))
            .init_resource::<Sprites>()
            .init_resource::<Icons>()
            .init_resource::<View>()
            .init_resource::<FrameLook>()
            .init_resource::<Quality>()
            .init_resource::<Extras>()
            // The bars beside the picture.
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, setup)
            .add_systems(PostUpdate, ((ease_extras, switch_glow.run_if(resource_changed::<Extras>)).chain(), fit, compose.after(stream::shades), send_buildings.run_if(resource_exists::<Terrain>), sprites::send).chain());
        land::plug(app);
        finish::plug(app);
        #[cfg(not(target_os = "android"))]
        closeups::plug(app);
    }
    fn finish(&self, app: &mut App) {
        land::finish(app);
        finish::finish(app);
        #[cfg(not(target_os = "android"))]
        closeups::finish(app);
    }
}

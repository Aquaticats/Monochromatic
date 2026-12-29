//! Keeps the part of the map around the camera on the graphics card.
//!
//! The textures work as a ring:
//! new rows ahead overwrite rows that have scrolled away.
use super::view::View;
use crate::frames::{Part, span};
use crate::tuning as t;
use crate::world::terrain::*;
use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::texture::GpuImage;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};

/// Rows per strip.
const STRIP: usize = 64;
const SLOTS: usize = RING / STRIP;

#[derive(Resource, Clone)]
pub struct MapTextures {
    pub height: Handle<Image>,
    pub normal: Handle<Image>,
    pub colour: Handle<Image>,
    pub shade: [Handle<Image>; 2],
    pub id: Handle<Image>,
}

impl MapTextures {
    fn get(&self, t: Tex) -> AssetId<Image> {
        match t {
            Tex::Height => self.height.id(),
            Tex::Normal => self.normal.id(),
            Tex::Colour => self.colour.id(),
            Tex::ShadeA => self.shade[0].id(),
            Tex::ShadeB => self.shade[1].id(),
            Tex::Id => self.id.id(),
        }
    }
}

/// Which strip of the map each slot of the ring holds.
#[derive(Resource)]
pub struct Ring {
    slots: [Option<usize>; SLOTS],
    /// The strip that comes into view next,
    /// and how many of its pieces are on the card already.
    next: Option<(usize, usize)>,
    /// Frames until the open sky is worked out again.
    rest: u32,
    /// Where the camera was,
    /// and which way it went last.
    y: f32,
    ahead: bool,
}
impl Default for Ring {
    fn default() -> Self {
        Self { slots: [None; SLOTS], next: None, rest: 0, y: 0.0, ahead: true }
    }
}
/// A strip is made ready in this many pieces,
/// one a frame,
/// so that no frame has to wait for a whole one.
const PIECES: usize = 8;
impl Ring {
    /// Is this strip on the card,
    /// all of it or a part?
    fn holds(&self, s: usize) -> bool {
        self.slots[s % SLOTS] == Some(s) || self.next.is_some_and(|n| n.0 == s)
    }
}

/// Map data waiting to be copied to the graphics card.
#[derive(Resource, Default)]
pub struct Uploads(Vec<(AssetId<Image>, Patch)>);

fn blank(w: usize, h: usize, format: TextureFormat, mips: usize, bytes: usize) -> Image {
    let total: usize = (0..mips).map(|m| (w >> m) * (h >> m) * bytes).sum();
    Image {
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

pub fn make_textures(images: &mut Assets<Image>) -> MapTextures {
    MapTextures {
        height: images.add(blank(MAP_W, RING, TextureFormat::Rg16Uint, HEIGHT_MIPS, 4)),
        normal: images.add(blank(MAP_W, RING, TextureFormat::Rgba8Unorm, MAP_MIPS, 4)),
        colour: images.add(blank(MAP_W / 2, RING / 2, TextureFormat::Rgba8UnormSrgb, MAP_MIPS, 4)),
        shade: [(); 2].map(|_| images.add(blank(MAP_W / 2, RING / 2, TextureFormat::R16Float, MAP_MIPS, 2))),
        id: images.add(blank(MAP_W / CELLS, RING / CELLS, TextureFormat::R8Uint, 1, 1)),
    }
}

/// Blocks that changed more than once,
/// or that lie in another one,
/// count once.
fn together(mut list: Vec<[usize; 4]>) -> Vec<[usize; 4]> {
    let mut out: Vec<[usize; 4]> = Vec::new();
    let size = |a: &[usize; 4]| (a[1] - a[0]) * (a[3] - a[2]);
    list.sort_by_key(|a| std::cmp::Reverse(size(a)));
    for a in list {
        // Nearly the same place: one block around both is less work than two.
        match out.iter_mut().find(|b| {
            let both = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])];
            size(&both) <= size(b) + size(&a)
        }) {
            Some(b) => *b = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])],
            None => out.push(a),
        }
    }
    out
}

/// Pack the strips the camera is about to see.
fn feed(mut terrain: ResMut<Terrain>, view: Res<View>, mut ring: ResMut<Ring>, mut up: ResMut<Uploads>, tex: Res<MapTextures>) {
    let _span = span(Part::Land);
    let c = CELLS as f32;
    let lo = (((view.pos.y + 14.0) * c) as i64 / STRIP as i64).max(0) as usize;
    let hi = ((view.pos.y + 474.0) * c) as usize / STRIP;
    let last = terrain.rows / STRIP - 1;
    // Finish the strip that has come into view, if it is not whole yet.
    if let Some((s, done)) = ring.next
        && (lo..=hi).contains(&s)
    {
        let mut out = Vec::new();
        terrain.pack(done * MAP_W / PIECES, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
        up.0.extend(out.into_iter().map(|p| (tex.get(p.tex), p)));
        ring.slots[s % SLOTS] = Some(s);
        ring.next = None;
    }
    let need: Vec<usize> = (lo..=hi.min(last)).filter(|s| ring.slots[s % SLOTS] != Some(*s)).collect();
    let mut packed: Vec<Vec<Patch>> = Vec::new();
    if !need.is_empty() {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
        if need.len() <= 2 {
            for s in &need {
                let mut out = Vec::new();
                terrain.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                packed.push(out);
            }
        } else {
            // A whole new place: share the work.
            let terrain = &*terrain;
            packed = std::thread::scope(|sc| {
                let jobs: Vec<_> = need
                    .chunks(need.len().div_ceil(n))
                    .map(|part| {
                        sc.spawn(move || {
                            let mut out = Vec::new();
                            for s in part {
                                terrain.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                            }
                            out
                        })
                    })
                    .collect();
                jobs.into_iter().map(|j| j.join().unwrap()).collect()
            });
        }
        for s in need {
            ring.slots[s % SLOTS] = Some(s);
        }
    } else {
        // One piece of the strip that comes next, on the side the camera moves to.
        if (view.pos.y - ring.y).abs() > 0.02 {
            ring.ahead = view.pos.y > ring.y;
        }
        let s = if ring.ahead { Some(hi + 1).filter(|s| *s <= last) } else { lo.checked_sub(1) };
        if let Some(s) = s.filter(|s| ring.slots[s % SLOTS] != Some(*s)) {
            let done = ring.next.filter(|n| n.0 == s).map_or(0, |n| n.1);
            let mut out = Vec::new();
            terrain.pack(done * MAP_W / PIECES, (done + 1) * MAP_W / PIECES, s * STRIP, (s + 1) * STRIP, &mut out);
            packed.push(out);
            // What the slot held before lies out of view.
            ring.slots[s % SLOTS] = None;
            ring.next = Some((s, done + 1));
            if done + 1 == PIECES {
                ring.slots[s % SLOTS] = Some(s);
                ring.next = None;
            }
        }
    }
    ring.y = view.pos.y;
    let changed = if terrain.changed.is_empty() { Vec::new() } else { together(std::mem::take(&mut terrain.changed)) };
    for [x0, x1, y0, y1] in changed {
        // Only strips that are on the card; others are packed fresh when they come into view.
        let mut out = Vec::new();
        for s in y0 / STRIP..y1.div_ceil(STRIP) {
            if ring.holds(s) {
                terrain.pack(x0, x1, s * STRIP, (s + 1) * STRIP, &mut out);
            }
        }
        packed.push(out);
    }
    // How open the sky is around what changed. A falling tower asks for it in every step, and nobody sees a
    // tenth of a second of delay.
    ring.rest = ring.rest.saturating_sub(1);
    if ring.rest == 0
        && let Some([x0, x1, y0, y1]) = terrain.open_skies()
    {
        ring.rest = 4;
        let mut out = Vec::new();
        for s in y0 / STRIP..y1.div_ceil(STRIP) {
            if ring.holds(s) {
                terrain.pack_normals(x0, x1, y0.max(s * STRIP), y1.min((s + 1) * STRIP), &mut out);
            }
        }
        packed.push(out);
    }
    // Burnt ground: colours only.
    for [x0, x1, y0, y1] in if terrain.repaint.is_empty() { Vec::new() } else { std::mem::take(&mut terrain.repaint) } {
        let mut out = Vec::new();
        for s in y0 * 2 / STRIP..(y1 * 2).div_ceil(STRIP) {
            if ring.holds(s) {
                terrain.pack_colour(x0, x1, y0.max(s * STRIP / 2), y1.min((s + 1) * STRIP / 2), &mut out);
            }
        }
        packed.push(out);
    }
    up.0.extend(packed.into_iter().flatten().map(|p| (tex.get(p.tex), p)));
}

/// The light moves,
/// so its shadows are worked out again and again:
/// every `MOMENT` hours of the valley.
/// Two of them are on the card at a time,
/// this moment's and the next one's,
/// and the shaders blend
/// from one to the other.
const MOMENT: f64 = 24.0 / t::DAY_LONG as f64 * 0.25;
/// Rows of the shadow pictures,
/// and rows that are worked out before them:
/// what stands there may
/// throw its shadow this far,
/// because the light never comes from ahead.
const SHADE_ROWS: usize = RING / 2;
const BEFORE: usize = 96;

#[derive(Resource, Default)]
pub struct Shades {
    /// The earlier one of the two moments.
    /// The other one is the next.
    first: i64,
    ready: bool,
    job: Option<Task<Vec<Patch>>>,
    /// Where the camera was,
    /// and how fast it moves.
    y: f32,
    speed: f32,
    /// How much of the second picture counts.
    pub blend: f32,
}

/// First row for a camera at this place.
fn shade_from(y: f32) -> i64 {
    ((y + 8.0) * 2.0 / 32.0).floor() as i64 * 32
}
fn shade_at(moment: i64, heights: &[u16], from: i64) -> Vec<Patch> {
    let to = super::daylight::light((moment as f64 * MOMENT).rem_euclid(24.0) as f32).to;
    let mut all = crate::world::shadows::cast(heights, MAP_W / 2, from - BEFORE as i64, to);
    all.drain(..BEFORE * MAP_W / 2);
    let mut out = Vec::new();
    Terrain::pack_shade(if moment % 2 == 0 { Tex::ShadeA } else { Tex::ShadeB }, all, from, &mut out);
    out
}

pub(super) fn shades(terrain: Res<Terrain>, view: Res<View>, look: Res<super::FrameLook>, time: Res<Time>, mut s: ResMut<Shades>, mut up: ResMut<Uploads>, tex: Res<MapTextures>) {
    let _span = span(Part::Shadows);
    let now = look.hours / MOMENT;
    let moved = view.pos.y - s.y;
    s.y = view.pos.y;
    let heights = |y: f32| {
        let from = shade_from(y);
        (terrain.half_heights(from - BEFORE as i64, SHADE_ROWS + BEFORE), from)
    };
    let mut send = |p: Vec<Patch>| up.0.extend(p.into_iter().map(|p| (tex.get(p.tex), p)));
    if !s.ready || moved.abs() > 30.0 || now < s.first as f64 || now > s.first as f64 + 6.0 {
        // Another place or another time: both at once.
        let (h, from) = heights(view.pos.y);
        let k = now.floor() as i64;
        let (a, b) = std::thread::scope(|sc| {
            let a = sc.spawn(|| shade_at(k, &h, from));
            (shade_at(k + 1, &h, from), a.join().unwrap())
        });
        send(a);
        send(b);
        *s = Shades { first: k, ready: true, y: s.y, ..default() };
    } else if time.delta_secs() > 0.0 {
        s.speed += (moved / time.delta_secs() - s.speed) * (time.delta_secs() * 6.0).min(1.0);
    }
    // On to the next pair as soon as the first picture is no longer needed. If the new one is not
    // done yet, the shadows wait for it.
    let mut part = (now - s.first as f64) as f32;
    while part >= 1.0 {
        if !s.job.as_ref().is_some_and(|j| j.is_finished()) {
            part = 1.0;
            break;
        }
        send(bevy::tasks::block_on(s.job.take().unwrap()));
        s.first += 1;
        part = (now - s.first as f64) as f32;
    }
    if part > 0.3 && s.job.is_none() {
        // It will be seen for the two moments after this one: work it out for where the camera is then.
        let (h, from) = heights(view.pos.y + s.speed * 0.45);
        let k = s.first + 2;
        s.job = Some(AsyncComputeTaskPool::get().spawn(async move { shade_at(k, &h, from) }));
    }
    s.blend = if s.first % 2 == 0 { part } else { 1.0 - part };
}

fn take_uploads(mut main: ResMut<MainWorld>, mut up: ResMut<Uploads>) {
    if let Some(mut from) = main.get_resource_mut::<Uploads>() {
        up.0.append(&mut from.0);
    }
}

fn write_uploads(mut up: ResMut<Uploads>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    up.0.retain(|(id, p)| {
        let Some(img) = images.get(*id) else { return true };
        let bytes = p.data.len() as u32 / (p.w * p.h);
        queue.write_texture(
            TexelCopyTextureInfo { texture: &img.texture, mip_level: p.mip, origin: Origin3d { x: p.x, y: p.y, z: 0 }, aspect: TextureAspect::All },
            &p.data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(p.w * bytes), rows_per_image: Some(p.h) },
            Extent3d { width: p.w, height: p.h, depth_or_array_layers: 1 },
        );
        false
    });
}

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

pub struct StreamPlugin;
impl Plugin for StreamPlugin {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_that_overlap_are_packed_once() {
        let a = [100, 200, 0, 64];
        assert_eq!(together(vec![a, a, [120, 140, 10, 20]]), [a]);
        assert_eq!(together(vec![a, [900, 1000, 0, 64]]).len(), 2);
        assert_eq!(together(vec![[100, 200, 0, 64], [110, 210, 0, 64]]), [[100, 210, 0, 64]]);
    }

    /// Fly along the valley and back with fights on the way.
    /// What is on the card must be the same as if
    /// it had been packed at once.
    #[test]
    fn the_ring_holds_what_is_in_view() {
        let level = crate::world::level::Level::stage_one();
        let mut app = App::new();
        let mut images = Assets::<Image>::default();
        let tex = make_textures(&mut images);
        app.insert_resource(Terrain::grow(&level)).insert_resource(tex.clone()).init_resource::<View>().init_resource::<Ring>().init_resource::<Uploads>().add_systems(Update, feed);
        // The normal map holds something of everything: heights, slopes and open sky.
        let mut card = vec![0u8; MAP_W * RING * 4];
        let mut worst = std::time::Duration::ZERO;
        for i in 0..900 {
            let y = if i < 500 { i as f32 * 1.3 } else { (1000 - i) as f32 * 1.3 };
            app.world_mut().resource_mut::<View>().pos.y = y;
            if i % 20 == 7 {
                // In view, at the edge of it, and in the strip that comes next.
                app.world_mut().resource_mut::<Terrain>().blast(Vec2::new((i % 90) as f32 - 45.0, y + [60.0, 473.0, 482.0][i % 3]), 5.0, 2.0, 9.0);
            }
            // The open sky follows a little later: wait for it before looking.
            for k in 0..if i % 60 == 59 { 60 } else { 1 } {
                let t = std::time::Instant::now();
                app.update();
                if i > 0 && k == 0 {
                    worst = worst.max(t.elapsed());
                }
                for (id, p) in std::mem::take(&mut app.world_mut().resource_mut::<Uploads>().0) {
                    if id == tex.normal.id() && p.mip == 0 {
                        for r in 0..p.h as usize {
                            let w = p.w as usize * 4;
                            card[((p.y as usize + r) * MAP_W + p.x as usize) * 4..][..w].copy_from_slice(&p.data[r * w..][..w]);
                        }
                    }
                }
            }
            if i % 60 == 59 {
                let land = app.world().resource::<Terrain>();
                let (lo, hi) = (((y + 14.0) * 4.0) as usize / STRIP, ((y + 474.0) * 4.0) as usize / STRIP);
                for s in lo..=hi {
                    let mut out = Vec::new();
                    land.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                    let p = out.iter().find(|p| p.tex == Tex::Normal && p.mip == 0).unwrap();
                    assert!(card[p.y as usize * MAP_W * 4..][..p.data.len()] == p.data[..], "frame {i}, strip {s} of {lo} to {hi}");
                }
            }
        }
        println!("longest {worst:?}");
    }

    #[test]
    fn shadows_fill_the_ring_and_are_quick_enough() {
        let level = crate::world::level::Level::stage_one();
        let land = Terrain::grow(&level);
        for y in [120.0, 1333.0, 2500.0] {
            let from = shade_from(y);
            let t0 = std::time::Instant::now();
            let h = land.half_heights(from - BEFORE as i64, SHADE_ROWS + BEFORE);
            let t1 = std::time::Instant::now();
            let list = shade_at(480, &h, from);
            println!("heights {:?}, shadows {:?}", t1 - t0, t1.elapsed());
            // Every size covers the whole ring once.
            for mip in 0..MAP_MIPS {
                let area: usize = list.iter().filter(|p| p.mip as usize == mip).map(|p| (p.w * p.h) as usize).sum();
                assert_eq!(area, (MAP_W / 2 >> mip) * (RING / 2 >> mip));
                assert!(list.iter().filter(|p| p.mip as usize == mip).all(|p| (p.y + p.h) as usize <= RING / 2 >> mip && p.data.len() == (p.w * p.h * 2) as usize));
            }
        }
    }
}

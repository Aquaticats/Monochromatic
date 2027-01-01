//! Larger pictures of what comes close.
//! A plane covers up to 700 pixels of a 4K screen,
//! and the pictures
//! that come with the game are 384 wide,
//! those of enemies 192.
//! Larger ones of every plane from every side
//! would make the program four times as big,
//! so the computer draws them here from the same shapes:
//! only
//! the sides that are seen right now,
//! one by one,
//! on threads that step back for everything else.
//! Until a
//! large one is there,
//! the small one is shown,
//! and then one turns softly into the other.
use super::pictures::PICTURES;
use super::sprites::{Packing, Pic, SpriteMaterial, Sprites, array_image, halve};
use super::view::View;
use super::{Stage, squeeze};
use bake::models::{Model, Views};
use bevy::asset::AssetId;
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::*;
use bevy::render::renderer::RenderQueue;
use bevy::render::storage::ShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};

/// Side of the large pictures.
/// Four of half that size go on one layer as well.
const SIDE: usize = 768;
/// The most layers on the card,
/// and the fewest that are worth it.
const MOST: usize = 160;
const FEWEST: usize = 32;
/// Sizes of each picture:
/// the full one,
/// half of it,
/// and so on.
const MIPS: usize = 4;
/// The surface has half as many pixels along a side.
const SURFACE_MIPS: usize = MIPS - 1;
/// From how many times the size of the picture that is there on,
/// a larger one is made.
const WORTH: f32 = 1.12;

/// These have few pictures,
/// 33 degrees apart,
/// and fall to pieces between them:
/// spikes and rings leave no
/// way to guess.
/// Up close they get four times as many.
const FINER: [Pic; 2] = [Pic::Mine, Pic::Crystal];

/// Columns and rows of the large pictures of a thing.
pub fn grid(model: usize) -> UVec2 {
    let n = UVec2::new(PICTURES[model].5, PICTURES[model].6);
    if FINER.iter().any(|p| *p as usize == model) { n * 2 - 1 } else { n }
}
/// The number of each picture among all of them,
/// from this one of its kind on.
pub fn first(model: usize) -> usize {
    (0..model).map(|m| grid(m).element_product() as usize).sum()
}
fn views(model: usize) -> Views {
    let n = grid(model);
    match PICTURES[model].4 {
        0 => Views::Chase { cols: n.x, rows: n.y },
        1 => Views::Above { n: n.x },
        _ => Views::Half { cols: n.x, rows: n.y },
    }
}

/// The three pictures of a thing that show when it is seen from `eye`,
/// in its own axes,
/// and how much each
/// of them counts.
/// The shader does the same (see pictures.wgsl).
fn seen(model: usize, mut eye: Vec3) -> [(UVec2, f32); 3] {
    let views = views(model);
    if model == Pic::Mine as usize && eye.z < 0.0 {
        eye = -eye;
    } else if !matches!(views, Views::Above { .. }) {
        eye.x = eye.x.abs();
    }
    let n = grid(model).as_vec2() - 1.0;
    let g = bake::place(views, eye) * n;
    let b = g.floor().min(n - 1.0);
    let t = g - b;
    let b = b.as_uvec2();
    let near = if t.x + t.y < 1.0 { (b, 1.0 - t.x - t.y, t.x, t.y) } else { (b + 1, t.x + t.y - 1.0, 1.0 - t.y, 1.0 - t.x) };
    let list = [(near.0, near.1), (b + UVec2::X, near.2), (b + UVec2::Y, near.3)];
    let sum: f32 = list.iter().map(|l| l.1 * l.1).sum();
    list.map(|(at, w)| (at, w * w / sum))
}

/// Bytes on the card for one layer:
/// colours,
/// which way it all faces,
/// glow and depth.
fn bytes() -> usize {
    let sum = |mips: usize, pixels: usize| (0..mips).map(|m| pixels >> (2 * m)).sum::<usize>();
    sum(MIPS, SIDE * SIDE) + sum(SURFACE_MIPS, SIDE * SIDE / 4) * 7 / 2
}
/// How many layers to take for a picture of the game with this many pixels,
/// when this many megabytes were
/// free before the game took any.
fn room_for(full: UVec2, free: Option<u64>) -> usize {
    let most = match full.x {
        2400.. => MOST,
        // A smaller screen needs only the smaller ones.
        1500.. => MOST / 3,
        _ => return 0,
    };
    // The game itself, and some to spare for everything else on the screen.
    let taken = crate::cards::OWN + 95 * full.element_product() as u64 / 1_000_000 + 250;
    let fit = free.map_or(most / 2, |f| (f.saturating_sub(taken) as usize) * 1_000_000 / bytes());
    if fit < FEWEST { 0 } else { fit.min(most) }
}

/// One picture,
/// drawn and packed.
struct Made {
    view: usize,
    side: usize,
    colour: Vec<u8>,
    faces: Vec<u8>,
    glow: Vec<u8>,
    depth: Vec<u8>,
    /// The depths of its back and its front.
    slab: Vec2,
}
/// Draw one picture.
fn make(all: &[Model], view: usize, side: usize) -> Made {
    let (model, i, j) = which(view);
    let px = bake::draw_fast(&Model { views: views(model), ..all[model] }, i, j, side);
    let q8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let mut full: Vec<u8> = px.iter().flat_map(|p| [q8(p.col.x), q8(p.col.y), q8(p.col.z), q8(p.a)]).collect();
    let (mut colour, mut w) = (Vec::with_capacity(side * side * 4 / 3), side);
    for m in 0..MIPS {
        if m > 0 {
            full = halve(&full, w, true);
            w /= 2;
        }
        colour.extend(squeeze::squeeze(&full, w));
    }
    drop(full);
    let mut skin = bake::surface(&px, side);
    // Finer than a 255th: a step of that size would shift a line by a pixel.
    let mut deep = bake::depth(&px, side);
    let (mut faces, mut glow, mut depth, mut w) = (Vec::new(), Vec::new(), Vec::new(), side / 2);
    for m in 0..SURFACE_MIPS {
        if m > 0 {
            skin = halve(&skin, w, false);
            deep = (0..w * w / 4).map(|k| k / (w / 2) * 2 * w + k % (w / 2) * 2).map(|k| (deep[k] + deep[k + 1] + deep[k + w] + deep[k + w + 1]) * 0.25).collect();
            w /= 2;
        }
        faces.extend(squeeze::parts(&skin, w, &[0, 1]));
        glow.extend(squeeze::parts(&skin, w, &[3]));
        depth.extend(deep.iter().flat_map(|d| signed(*d).to_le_bytes()));
    }
    let slab = px.iter().filter(|p| p.a > 0.0).fold(Vec2::new(1.0, -1.0), |s, p| Vec2::new(s.x.min(p.depth), s.y.max(p.depth)));
    Made { view, side, colour, faces, glow, depth, slab }
}
/// A 16-bit float with its sign.
fn signed(v: f32) -> u16 {
    crate::world::terrain::half_float(v.abs()) | (v.is_sign_negative() as u16) << 15
}
fn which(view: usize) -> (usize, u32, u32) {
    let model = (0..PICTURES.len()).rev().find(|&m| first(m) <= view).unwrap();
    let (at, cols) = ((view - first(model)) as u32, grid(model).x);
    (model, at % cols, at / cols)
}

/// What the threads work on,
/// and what they have done.
#[derive(Default)]
struct Bench {
    jobs: Mutex<(Vec<(usize, usize)>, bool)>,
    more: Condvar,
    done: Mutex<Vec<Made>>,
}
impl Drop for Closeups {
    fn drop(&mut self) {
        self.bench.jobs.lock().unwrap().1 = true;
        self.bench.more.notify_all();
    }
}
fn work(bench: &Bench) {
    // Last in line for the processor.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
    }
    let all = bake::models::all();
    loop {
        let mut jobs = bench.jobs.lock().unwrap();
        let (view, side) = loop {
            if jobs.1 {
                return;
            }
            match jobs.0.pop() {
                Some(j) => break j,
                None => jobs = bench.more.wait(jobs).unwrap(),
            }
        };
        drop(jobs);
        let made = make(&all, view, side);
        bench.done.lock().unwrap().push(made);
    }
}

/// Draw every picture that is seen before the frame goes on,
/// for films and for tests.
#[derive(Resource)]
pub struct AtOnce;
/// The small pictures are enough.
#[derive(Resource)]
pub struct NoCloseups;

#[derive(Clone, Copy, Default)]
struct One {
    /// How much a large picture of this side would show.
    /// Fades while the side is out of sight.
    want: f32,
    seen: bool,
    /// Side of the picture that is needed,
    /// and of the one that is there.
    need: usize,
    side: usize,
    making: bool,
    at: Option<Spot>,
    /// How much of it shows already,
    /// 0 to 1.
    shows: f32,
    slab: Vec2,
}
/// A layer,
/// or a quarter of one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Spot {
    layer: usize,
    quarter: Option<usize>,
}
/// What is on a layer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sheet {
    Whole(Option<usize>),
    Four([Option<usize>; 4]),
}
#[derive(Resource)]
pub struct Closeups {
    colour: Handle<Image>,
    faces: Handle<Image>,
    glow: Handle<Image>,
    depth: Handle<Image>,
    table: Handle<ShaderBuffer>,
    views: Vec<One>,
    /// None as long as there are no large pictures.
    layers: Vec<Sheet>,
    /// How wide the game was when room for them was last looked for.
    asked: u32,
    threads: usize,
    bench: Arc<Bench>,
}
impl Default for Closeups {
    fn default() -> Self {
        let views = vec![One::default(); first(PICTURES.len())];
        Closeups { colour: default(), faces: default(), glow: default(), depth: default(), table: default(), views, layers: Vec::new(), asked: 0, threads: 0, bench: default() }
    }
}
impl Closeups {
    /// The place for a picture of this size that shows this much:
    /// an empty one,
    /// or one whose picture shows
    /// much less.
    fn spot(&self, side: usize, want: f32) -> Option<Spot> {
        let free = |v: Option<usize>| match v {
            None => Some(-1.0),
            Some(v) => (!self.views[v].seen && self.views[v].want < want * 0.5).then_some(self.views[v].want),
        };
        let whole = |layer: usize| Spot { layer, quarter: None };
        let mut best: Option<(f32, Spot)> = None;
        let mut offer = |least: Option<f32>, at: Spot| {
            if let Some(w) = least
                && best.is_none_or(|b| w < b.0)
            {
                best = Some((w, at));
            }
        };
        for (l, sheet) in self.layers.iter().enumerate() {
            match *sheet {
                Sheet::Whole(v) => offer(free(v), whole(l)),
                // All four have to go for a large one.
                Sheet::Four(four) if side == SIDE => offer(four.into_iter().map(free).try_fold(-1.0f32, |a, b| Some(a.max(b?))), whole(l)),
                Sheet::Four(four) => {
                    for (q, v) in four.into_iter().enumerate() {
                        // Rather a gap here than an empty layer.
                        offer(free(v).map(|w| if v.is_none() { -2.0 } else { w }), Spot { layer: l, quarter: Some(q) });
                    }
                }
            }
        }
        best.map(|(_, at)| if side == SIDE || at.quarter.is_some() { at } else { Spot { quarter: Some(0), ..at } })
    }
    fn clear(&mut self, v: usize) {
        let Some(at) = self.views[v].at.take() else { return };
        (self.views[v].shows, self.views[v].side) = (0.0, 0);
        match (&mut self.layers[at.layer], at.quarter) {
            (Sheet::Four(four), Some(q)) => four[q] = None,
            (sheet, _) => *sheet = Sheet::Whole(None),
        }
        if self.layers[at.layer] == Sheet::Four([None; 4]) {
            self.layers[at.layer] = Sheet::Whole(None);
        }
    }
    /// Put a new picture there;
    /// what was there goes.
    fn put(&mut self, view: usize, side: usize, at: Spot) {
        let shows = if self.views[view].at.is_some() { self.views[view].shows } else { 0.0 };
        self.clear(view);
        let old: Vec<usize> = match (self.layers[at.layer], at.quarter) {
            (Sheet::Whole(v), _) => v.into_iter().collect(),
            (Sheet::Four(four), Some(q)) => four[q].into_iter().collect(),
            (Sheet::Four(four), None) => four.into_iter().flatten().collect(),
        };
        for v in old {
            self.clear(v);
        }
        let sheet = &mut self.layers[at.layer];
        match at.quarter {
            None => *sheet = Sheet::Whole(Some(view)),
            Some(q) => {
                let mut four = if let Sheet::Four(f) = *sheet { f } else { [None; 4] };
                four[q] = Some(view);
                *sheet = Sheet::Four(four);
            }
        }
        let v = &mut self.views[view];
        (v.at, v.side, v.shows) = (Some(at), side, shows);
        COUNT[1].fetch_add(1, Relaxed);
    }
    /// For the shader:
    /// one more than the layer,
    /// one more than the quarter from bit 9 on,
    /// and how much shows
    /// from bit 16 on.
    /// Then its back and front.
    fn code(v: &One) -> UVec2 {
        let deep = |z: f32| ((z.clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u32;
        v.at.map_or(UVec2::ZERO, |s| UVec2::new((s.layer as u32 + 1) | s.quarter.map_or(0, |q| q as u32 + 1) << 9 | ((v.shows * 255.0) as u32) << 16, deep(v.slab.x) | deep(v.slab.y) << 16))
    }
    fn missing(v: &One) -> bool {
        v.need > v.side && !v.making
    }
}

/// For the lines at the end:
/// how many layers there are,
/// and how many pictures were drawn.
static COUNT: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
pub fn say() -> String {
    let [room, made] = [0, 1].map(|i| COUNT[i].load(Relaxed));
    if room == 0 { "no larger pictures up close".into() } else { format!("{made} larger pictures drawn for up close ({} MB)", room * bytes() / 1_000_000) }
}

/// Large pictures on their way to the card.
#[derive(Resource, Default)]
struct Sending(Vec<(Spot, [AssetId<Image>; 4], Made)>);

#[allow(clippy::too_many_arguments)]
fn choose(
    mut c: ResMut<Closeups>,
    mut sending: ResMut<Sending>,
    (sprites, view, stage, time): (Res<Sprites>, Res<View>, Res<Stage>, Res<Time<bevy::time::Real>>),
    (at_once, never, packs): (Option<Res<AtOnce>>, Option<Res<NoCloseups>>, Option<Res<CompressedImageFormatSupport>>),
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
) {
    let c = &mut *c;
    if never.is_some() || packs.is_none_or(|p| !p.0.contains(CompressedImageFormats::BC)) {
        return;
    }
    if c.layers.is_empty() {
        // Again only when the window has grown.
        if stage.full.x <= c.asked {
            return;
        }
        c.asked = stage.full.x;
        let room = room_for(stage.full, crate::cards::LEFT.get().copied().flatten());
        if room == 0 {
            return;
        }
        info!("Larger pictures of what is close: room for {room}, {} MB", room * bytes() / 1_000_000);
        COUNT[0].store(room, Relaxed);
        c.layers = vec![Sheet::Whole(None); room];
        // Empty: a layer shows only once a picture was put there.
        let mut blank = |w: usize, mips: usize, format: TextureFormat| {
            let mut i = array_image(Vec::new(), room as u32, w as u32, mips, format);
            i.data = None;
            images.add(i)
        };
        c.colour = blank(SIDE, MIPS, Packing::Computer.format());
        c.faces = blank(SIDE / 2, SURFACE_MIPS, TextureFormat::Bc5RgUnorm);
        c.glow = blank(SIDE / 2, SURFACE_MIPS, TextureFormat::Bc4RUnorm);
        c.depth = blank(SIDE / 2, SURFACE_MIPS, TextureFormat::R16Float);
        c.table = buffers.add(ShaderBuffer::from(vec![UVec2::ZERO; c.views.len()]));
        if let Some(mut m) = pics.get_mut(&stage.sprites) {
            (m.big, m.big_faces, m.big_glow, m.big_depth, m.closeups) = (c.colour.clone(), c.faces.clone(), c.glow.clone(), c.depth.clone(), c.table.clone());
        }
        if at_once.is_none() {
            c.threads = (std::thread::available_parallelism().map_or(4, |n| n.get()) / 8).clamp(1, 3);
            for i in 0..c.threads {
                let bench = c.bench.clone();
                let _ = std::thread::Builder::new().name(format!("close-ups {i}")).spawn(move || work(&bench));
            }
        }
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let fade = (-dt / 8.0).exp();
    for v in &mut c.views {
        v.want *= fade;
        v.seen = false;
        if v.want < 0.002 {
            v.need = 0;
        }
    }
    for q in sprites.list.iter().filter(|q| q.par.x == 0.0) {
        let at = q.pos.truncate();
        let (s, z) = view.project(at);
        if !(4.0..560.0).contains(&z) || s.x.abs() > 1.1 || s.y.abs() > 1.2 {
            continue;
        }
        let model = (q.par.y as u32 & 63) as usize;
        let own = PICTURES[model].4 == 0;
        // How wide it is on the screen, in pixels, and how much of that the small picture lacks.
        let wide = bake::PAD * q.pos.w * stage.full.x as f32 / (z * view.k);
        let more = wide / PICTURES[model].3 as f32;
        if more < WORTH {
            continue;
        }
        let gain = wide / 1000.0 * more.log2().min(2.0) * if own { 1.5 } else { 1.0 };
        let need = if own || wide > SIDE as f32 * 0.65 { SIDE } else { SIDE / 2 };
        let (from, n) = (first(model), grid(model).as_ivec2());
        let eye = Quat::from_vec4(q.rot).inverse() * (view.pos - at).normalize();
        for (ij, w) in seen(model, eye) {
            // As in the shader: what counts this little is left out.
            if w < 0.02 {
                continue;
            }
            // The sides around it may be next.
            for (d, part) in [(IVec2::ZERO, 1.0), (IVec2::X, 0.15), (IVec2::NEG_X, 0.15), (IVec2::Y, 0.15), (IVec2::NEG_Y, 0.15)] {
                let p = ij.as_ivec2() + d;
                if p.cmplt(IVec2::ZERO).any() || p.cmpge(n).any() {
                    continue;
                }
                let v = &mut c.views[from + (p.y * n.x + p.x) as usize];
                v.want = v.want.max(gain * w * part);
                v.need = v.need.max(need);
                v.seen |= part == 1.0;
            }
        }
        if own {
            // One of your planes: all of its sides, when there is nothing else to do.
            for v in &mut c.views[from..from + (n.x * n.y) as usize] {
                v.want = v.want.max(0.004);
                v.need = SIDE;
            }
        }
    }
    let ids = [c.colour.id(), c.faces.id(), c.glow.id(), c.depth.id()];
    let mut changed = false;
    let mut arrive = |c: &mut Closeups, m: Made| {
        c.views[m.view].making = false;
        if let Some(at) = c.spot(m.side, c.views[m.view].want) {
            c.put(m.view, m.side, at);
            c.views[m.view].slab = m.slab;
            sending.0.push((at, ids, m));
            changed = true;
        }
    };
    if at_once.is_some() {
        let need: Vec<(usize, usize)> = c.views.iter().enumerate().filter(|(_, v)| v.seen && Closeups::missing(v)).map(|(i, v)| (i, v.need)).collect();
        let (jobs, done) = (Mutex::new(need), Mutex::new(Vec::new()));
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
                s.spawn(|| {
                    let all = bake::models::all();
                    loop {
                        let Some((v, side)) = jobs.lock().unwrap().pop() else { break };
                        let m = make(&all, v, side);
                        done.lock().unwrap().push(m);
                    }
                });
            }
        });
        for m in done.into_inner().unwrap() {
            let v = m.view;
            arrive(c, m);
            c.views[v].shows = 1.0;
        }
    } else {
        // One a frame at most: each is a megabyte to copy.
        let done = c.bench.done.lock().unwrap().pop();
        if let Some(m) = done {
            arrive(c, m);
        }
        let busy = c.views.iter().filter(|v| v.making).count();
        if busy < c.threads
            && let Some(next) = (0..c.views.len()).filter(|&v| c.views[v].want > 0.003 && Closeups::missing(&c.views[v])).max_by(|&a, &b| c.views[a].want.total_cmp(&c.views[b].want))
            && c.spot(c.views[next].need, c.views[next].want).is_some()
        {
            c.views[next].making = true;
            c.bench.jobs.lock().unwrap().0.push((next, c.views[next].need));
            c.bench.more.notify_one();
        }
    }
    for v in c.views.iter_mut().filter(|v| v.at.is_some() && v.shows < 1.0) {
        v.shows = (v.shows + dt * 2.5).min(1.0);
        changed = true;
    }
    if changed && let Some(mut b) = buffers.get_mut(&c.table) {
        *b = ShaderBuffer::from(c.views.iter().map(Closeups::code).collect::<Vec<UVec2>>());
    }
}

fn take(mut main: ResMut<MainWorld>, mut mine: ResMut<Sending>) {
    if let Some(mut from) = main.get_resource_mut::<Sending>() {
        mine.0.append(&mut from.0);
    }
}
fn send(mut sending: ResMut<Sending>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    sending.0.retain(|(spot, ids, m)| {
        let [Some(colour), Some(faces), Some(glow), Some(depth)] = ids.map(|i| images.get(i)) else { return true };
        // Four by four pixels in sixteen bytes or eight, and two bytes for each depth.
        for (img, data, side, mips, block, size) in [(colour, &m.colour, m.side, MIPS, 4, 16), (faces, &m.faces, m.side / 2, SURFACE_MIPS, 4, 16), (glow, &m.glow, m.side / 2, SURFACE_MIPS, 4, 8), (depth, &m.depth, m.side / 2, SURFACE_MIPS, 1, 2)] {
            let mut at = 0;
            for mip in 0..mips {
                let w = side >> mip;
                let (row, rows) = (w / block * size, w / block);
                let corner = spot.quarter.map_or([0, 0], |q| [q % 2 * w, q / 2 * w]);
                queue.write_texture(
                    TexelCopyTextureInfo { texture: &img.texture, mip_level: mip as u32, origin: Origin3d { x: corner[0] as u32, y: corner[1] as u32, z: spot.layer as u32 }, aspect: TextureAspect::All },
                    &data[at..at + row * rows],
                    TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: Some(rows as u32) },
                    Extent3d { width: w as u32, height: w as u32, depth_or_array_layers: 1 },
                );
                at += row * rows;
            }
        }
        false
    });
}

pub fn plug(app: &mut App) {
    app.init_resource::<Closeups>().init_resource::<Sending>().add_systems(PostUpdate, choose.after(super::fit).before(super::sprites::send));
}
pub fn finish(app: &mut App) {
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.init_resource::<Sending>().add_systems(ExtractSchedule, take).add_systems(Render, send.in_set(RenderSystems::PrepareResources));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever comes and goes:
    /// every place holds one picture at most,
    /// and both lists say the same.
    #[test]
    fn places_and_pictures_agree() {
        let mut c = Closeups::default();
        c.layers = vec![Sheet::Whole(None); 12];
        let mut n = 7u32;
        let mut dice = |k: usize| {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (n >> 16) as usize % k
        };
        for _ in 0..4000 {
            let v = dice(90);
            let side = if dice(3) == 0 { SIDE } else { SIDE / 2 };
            for one in &mut c.views {
                (one.want, one.seen) = (one.want * 0.98, false);
            }
            for _ in 0..4 {
                c.views[dice(90)].seen = true;
            }
            c.views[v].want = 0.2 + dice(100) as f32 * 0.01;
            let Some(at) = c.spot(side, c.views[v].want) else {
                // Nothing there shows less than half as much, unless it is seen.
                let want = c.views[v].want * 0.5;
                let less = |v: &Option<usize>| v.is_none_or(|v| !c.views[v].seen && c.views[v].want < want);
                assert!(c.layers.iter().all(|l| match l {
                    Sheet::Whole(v) => !less(v),
                    Sheet::Four(four) => if side == SIDE { !four.iter().all(less) } else { !four.iter().any(less) },
                }));
                continue;
            };
            assert_eq!(at.quarter.is_some(), side < SIDE);
            let seen: Vec<usize> = (0..c.views.len()).filter(|&o| o != v && c.views[o].seen && c.views[o].at.is_some()).collect();
            c.put(v, side, at);
            assert!(seen.iter().all(|&o| c.views[o].at.is_some()), "a picture that is seen was thrown out");
            let mut there = 0;
            for (l, sheet) in c.layers.iter().enumerate() {
                let list: Vec<(Option<usize>, Option<usize>)> = match *sheet {
                    Sheet::Whole(v) => vec![(v, None)],
                    Sheet::Four(four) => (0..4).map(|q| (four[q], Some(q))).collect(),
                };
                for (v, quarter) in list {
                    if let Some(v) = v {
                        assert_eq!(c.views[v].at, Some(Spot { layer: l, quarter }));
                        assert_eq!(c.views[v].side, if quarter.is_some() { SIDE / 2 } else { SIDE });
                        there += 1;
                    }
                }
            }
            assert_eq!(there, c.views.iter().filter(|v| v.at.is_some()).count());
        }
        assert!(c.views.iter().filter(|v| v.at.is_some()).count() > 12);
    }

    /// The number of a picture and back,
    /// and a picture in the sizes that the card expects.
    #[test]
    fn pictures_have_the_right_size() {
        let n = first(PICTURES.len());
        for v in 0..n {
            let (m, i, j) = which(v);
            assert_eq!(first(m) + (j * grid(m).x + i) as usize, v);
            assert!(i < grid(m).x && j < grid(m).y);
        }
        let all = bake::models::all();
        let view = first(Pic::Mine as usize) + 6 * 13 + 6;
        let t = std::time::Instant::now();
        let m = make(&all, view, SIDE);
        println!("{:.2} s", t.elapsed().as_secs_f32());
        assert_eq!(m.colour.len() + m.faces.len() + m.glow.len() + m.depth.len(), bytes());
        assert!(m.slab.x < -0.3 && m.slab.y > 0.3, "{:?}", m.slab);
    }

    #[test]
    fn room_goes_by_the_window_and_the_memory() {
        let k4 = UVec2::new(3840, 2160);
        assert_eq!(room_for(k4, Some(8000)), MOST);
        // The card this was made for, with 1.7 GB free.
        assert!((120..=MOST).contains(&room_for(k4, Some(1700))), "{}", room_for(k4, Some(1700)));
        assert_eq!(room_for(k4, Some(1400)), 0);
        assert_eq!(room_for(UVec2::new(1280, 720), Some(8000)), 0);
        assert!(room_for(UVec2::new(1920, 1080), Some(8000)) < MOST / 2);
    }

    /// How long pictures take.
    /// Prints them by kind.
    #[test]
    #[ignore = "to measure"]
    fn making() {
        let all = bake::models::all();
        for (p, side) in [(Pic::Kestrel, SIDE), (Pic::Tempest, SIDE), (Pic::Wraith, SIDE), (Pic::Wraith, SIDE / 2), (Pic::Mine, SIDE / 2)] {
            let g = grid(p as usize);
            let v = first(p as usize) + (g.y / 2 * g.x + g.x / 3) as usize;
            let t = std::time::Instant::now();
            let (m, i, j) = which(v);
            bake::draw_fast(&Model { views: views(m), ..all[m] }, i, j, side);
            let a = t.elapsed().as_secs_f32();
            let t = std::time::Instant::now();
            make(&all, v, side);
            println!("{p:?} at {side}: {:.2} s, of that {a:.2} to draw", t.elapsed().as_secs_f32());
        }
    }
}

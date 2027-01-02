//! Choosing which large pictures the next frames need and starting their drawing.
//!
//! What:
//!     The `choose` system that looks at the planes on screen,
//!     works out how much each large view would show,
//!     allocates layers and textures when there is room,
//!     queues background drawings and accepts finished ones,
//!     and updates the shader table.
//! Why:
//!     The game draws only the sides of a plane that are close and visible,
//!     so the priority and memory budget of every picture are decided once per frame here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function choose(...): void { ... }
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     `Closeups`,
///     `One`,
///     `Spot`,
///     `Sheet`,
///     `AtOnce` and `NoCloseups` from `closeup_state`,
///     `Sending` from `sending_pictures`,
///     `room_for` and `bytes` from `picture_memory`,
///     `make` and `Made` from `drawn_picture`,
///     `first`,
///     `grid`,
///     `seen`,
///     `SIDE`,
///     `WORTH`,
///     `MIPS` and `SURFACE_MIPS` from `picture_grid`,
///     `work` from `background_painting`,
///     and the Bevy frame resources and asset types.
/// Why:
///     One frame pass updates the per-view wants and needs,
///     creates the texture arrays on the first large window,
///     and either draws and uploads a picture at once or queues it for a worker thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Closeups, Sheet, Spot } from './closeup_state';
/// import { Sending } from './sending_pictures';
/// import { room_for, bytes } from './picture_memory';
/// import { make, type Made } from './drawn_picture';
/// import { first, grid, seen, SIDE, WORTH, MIPS, SURFACE_MIPS } from './picture_grid';
/// import { work } from './background_painting';
/// ```
use super::*;

/// What:
///     `fn choose` runs after the window fit and before sprite upload every frame.
///     It returns early until the window is large enough and BC textures are supported,
///     allocates the layers and texture arrays when the window first grows,
///     then scores the visible planes' nearby views,
///     draws or queues needed pictures,
///     and writes the updated view codes into the shader buffer.
/// Why:
///     This is the one place that decides which close-up pictures exist and how much of each shows,
///     so the frames stay cheap and the memory stays within the card's free budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choose(closeups: Closeups, sending: Sending, sprites: Sprites, view: View, stage: Stage, time: Time,
///                 atOnce: AtOnce | undefined, never: NoCloseups | undefined,
///                 packs: CompressedImageFormatSupport | undefined,
///                 images: Assets<Image>, buffers: Assets<ShaderBuffer>, pics: Assets<SpriteMaterial>): void
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn choose(
    mut closeups: ResMut<Closeups>,
    mut sending: ResMut<Sending>,
    (sprites, view, stage, time): (Res<Sprites>, Res<View>, Res<Stage>, Res<Time<bevy::time::Real>>),
    (at_once, never, packs): (Option<Res<AtOnce>>, Option<Res<NoCloseups>>, Option<Res<CompressedImageFormatSupport>>),
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut pics: ResMut<Assets<SpriteMaterial>>,
) {
    let c = &mut *closeups;
    if never.is_some() || packs.is_none_or(|p| return !p.0.contains(CompressedImageFormats::BC)) {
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
            return images.add(i)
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
            c.threads = (std::thread::available_parallelism().map_or(4, |n| return n.get()) / 8).clamp(1, 3);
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
    for q in sprites.list.iter().filter(|q| return q.par.x == 0.0) {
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
    let mut arrive = |state: &mut Closeups, m: Made| {
        state.views[m.view].making = false;
        if let Some(at) = state.spot(m.side, state.views[m.view].want) {
            state.put(m.view, m.side, at);
            state.views[m.view].slab = m.slab;
            sending.0.push((at, ids, m));
            changed = true;
        }
    };
    if at_once.is_some() {
        let need: Vec<(usize, usize)> = c.views.iter().enumerate().filter(|(_, v)| return v.seen && Closeups::missing(v)).map(|(i, v)| return (i, v.need)).collect();
        let (jobs, done) = (Mutex::new(need), Mutex::new(Vec::new()));
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| return n.get()) {
                s.spawn(|| {
                    let all = bake::models::all();
                    loop {
                        let Some((v, side)) = jobs.lock().expect("the close-up job list lock is only held while taking a job").pop() else { break };
                        let m = make(&all, v, side);
                        done.lock().expect("the finished close-up list lock is only held while adding a picture").push(m);
                    }
                });
            }
        });
        for m in done.into_inner().expect("no worker panicked while holding the finished close-up list") {
            let v = m.view;
            arrive(c, m);
            c.views[v].shows = 1.0;
        }
    } else {
        // One a frame at most: each is a megabyte to copy.
        let done = c.bench.done.lock().expect("the finished close-up queue lock is only held while taking a picture").pop();
        if let Some(m) = done {
            arrive(c, m);
        }
        let busy = c.views.iter().filter(|v| return v.making).count();
        if busy < c.threads
            && let Some(next) = (0..c.views.len()).filter(|&v| return c.views[v].want > 0.003 && Closeups::missing(&c.views[v])).max_by(|&a, &b| return c.views[a].want.total_cmp(&c.views[b].want))
            && c.spot(c.views[next].need, c.views[next].want).is_some()
        {
            c.views[next].making = true;
            c.bench.jobs.lock().expect("the close-up job queue lock is only held while adding a job").0.push((next, c.views[next].need));
            c.bench.more.notify_one();
        }
    }
    for v in c.views.iter_mut().filter(|v| return v.at.is_some() && v.shows < 1.0) {
        v.shows = (v.shows + dt * 2.5).min(1.0);
        changed = true;
    }
    if changed && let Some(mut b) = buffers.get_mut(&c.table) {
        *b = ShaderBuffer::from(c.views.iter().map(Closeups::code).collect::<Vec<UVec2>>());
    }
}

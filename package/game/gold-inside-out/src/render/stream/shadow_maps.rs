//! Working out the shadow map for the valley's moving sun and its two moments on the card.
//!
//! What:
//!     The moment length `MOMENT`,
//!     the shadow map height `SHADE_ROWS` and lookahead `BEFORE`,
//!     the `Shades` resource,
//!     `shade_from` and `shade_at` that cast shadows for a place and a moment,
//!     and the `shades` system that keeps the two current moments and schedules the next one.
//! Why:
//!     The light moves over the game day,
//!     so shadows are recomputed in the background ahead of the camera and blended between two moments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadeAt(moment, heights, from): Patch[]
//! // shades(terrain, view, look, time, s, up, tex): void
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/stream.rs` into scope:
///     `MapTextures` from `map_textures`,
///     `Uploads` from `map_uploads`,
///     the terrain map sizes and `Patch` type from the terrain module,
///     and the Bevy task and time types.
/// Why:
///     Casting shadows reads height rows,
///     packs shadow patches into the upload queue,
///     and runs the next cast as an async compute task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MapTextures } from './map_textures';
/// import { Uploads } from './map_uploads';
/// ```
use super::*;

/// The light moves,
/// so its shadows are worked out again and again:
/// every `MOMENT` hours of the valley.
/// Two of them are on the card at a time,
/// this moment's and the next one's,
/// and the shaders blend from one to the other.
const MOMENT: f64 = 24.0 / t::DAY_LONG as f64 * 0.25;
/// Rows of the shadow pictures,
/// and rows that are worked out before them:
/// what stands there may throw its shadow this far,
/// because the light never comes from ahead.
pub(super) const SHADE_ROWS: usize = RING / 2;
/// What:
///     `BEFORE` is the number of extra shadow rows cast ahead of the visible ones
///     to catch shadows thrown forward from what stands there.
/// Why:
///     A building whose shadow falls into the view may stand before the first visible row,
///     so the cast must start this many rows earlier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE = 96;
/// ```
pub(super) const BEFORE: usize = 96;

/// What:
///     `Shades` is the Bevy resource tracking the two shadow moments on the card:
///     which moment is the earlier one,
///     whether both are ready,
///     the pending next cast,
///     the camera row and speed,
///     and the blend amount the shader uses between the two moments.
/// Why:
///     The shadow system needs the previous row and speed to predict where to cast next,
///     and the sprite shader needs the blend amount every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shades = { first: number; ready: boolean; job: Task<Patch[]> | undefined; y: number; speed: number; blend: number };
/// ```
#[derive(Resource, Default)]
pub struct Shades {
    /// The earlier one of the two moments.
    /// The other one is the next.
    first: i64,
    /// What:
    ///     `ready` is true once both shadow moments of the current place and time have been packed.
    /// Why:
    ///     Before the first cast there is nothing to blend between,
    ///     so the system casts both at once.
    ready: bool,
    /// What:
    ///     `job` is the background compute task casting the next shadow moment,
    ///     or `None` when none is running.
    /// Why:
    ///     Casting shadows takes long enough that it must run off the frame and be checked for completion later.
    job: Option<Task<Vec<Patch>>>,
    /// Where the camera was,
    /// and how fast it moves.
    y: f32,
    /// What:
    ///     `speed` is the smoothed vertical camera speed in map rows per second.
    /// Why:
    ///     The next shadow cast is predicted for where the camera will be while it is needed.
    speed: f32,
    /// How much of the second picture counts.
    pub blend: f32,
}

/// First row for a camera at this place.
pub(super) fn shade_from(y: f32) -> i64 {
    return ((y + 8.0) * 2.0 / 32.0).floor() as i64 * 32
}
/// What:
///     `fn shade_at` casts the terrain shadows for one moment and packs them into shade patches for the texture of that moment's parity.
/// Why:
///     The shadow system and the tests both need the packed shadow map for a moment from a slice of height rows,
///     starting at the row the cast begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shadeAt(moment: number, heights: Uint16Array, from: number): Patch[] {
///   const to = daylight.light((moment * MOMENT) % 24).to;
///   const all = shadows.cast(heights, MAP_W / 2, from - BEFORE, to);
///   all.splice(0, BEFORE * MAP_W / 2);
///   const out: Patch[] = [];
///   Terrain.packShade(moment % 2 === 0 ? Tex.ShadeA : Tex.ShadeB, all, from, out);
///   return out;
/// }
/// ```
pub(super) fn shade_at(moment: i64, heights: &[u16], from: i64) -> Vec<Patch> {
    let to = super::daylight::light((moment as f64 * MOMENT).rem_euclid(24.0) as f32).to;
    let mut all = crate::world::shadows::cast(heights, MAP_W / 2, from - BEFORE as i64, to);
    all.drain(..BEFORE * MAP_W / 2);
    let mut out = Vec::new();
    Terrain::pack_shade(if moment % 2 == 0 { Tex::ShadeA } else { Tex::ShadeB }, all, from, &mut out);
    return out
}

/// What:
///     `fn shades` updates the two shadow moments on the card each frame:
///     it recasts both when the place or time jumped,
///     advances to the next pair when the older picture is no longer needed,
///     schedules the lookahead cast while the later moment starts to show,
///     and updates the blend amount.
/// Why:
///     The valley's shadows must follow the sun and the camera without stalling a frame,
///     so the next pair is computed in advance and blended in smoothly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shades(terrain: Terrain, view: View, look: FrameLook, time: Time, s: Shades, up: Uploads, tex: MapTextures): void
/// ```
pub(crate) fn shades(terrain: Res<Terrain>, view: Res<View>, look: Res<super::FrameLook>, time: Res<Time>, mut s: ResMut<Shades>, mut up: ResMut<Uploads>, tex: Res<MapTextures>) {
    let _span = span(Part::Shadows);
    let now = look.hours / MOMENT;
    let moved = view.pos.y - s.y;
    s.y = view.pos.y;
    let heights = |y: f32| {
        let from = shade_from(y);
        return (terrain.half_heights(from - BEFORE as i64, SHADE_ROWS + BEFORE), from)
    };
    let mut send = |p: Vec<Patch>| up.0.extend(p.into_iter().map(|patch| return (tex.get(patch.tex), patch)));
    if !s.ready || moved.abs() > 30.0 || now < s.first as f64 || now > s.first as f64 + 6.0 {
        // Another place or another time: both at once.
        let (h, from) = heights(view.pos.y);
        let k = now.floor() as i64;
        let (a, b) = std::thread::scope(|sc| {
            let a = sc.spawn(|| return shade_at(k, &h, from));
            return (shade_at(k + 1, &h, from), a.join().expect("no shadow map worker panicked"))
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
        if !s.job.as_ref().is_some_and(|j| return j.is_finished()) {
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
        s.job = Some(AsyncComputeTaskPool::get().spawn(async move { return shade_at(k, &h, from) }));
    }
    s.blend = if s.first % 2 == 0 { part } else { 1.0 - part };
}

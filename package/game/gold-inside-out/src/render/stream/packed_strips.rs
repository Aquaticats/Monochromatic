//! Packing the terrain map strips that the camera sees and that changed.
//!
//! What:
//!     `together` merges overlapping changed block ranges,
//!     and `feed` packs the strips in view,
//!     the next strip toward which the camera moves,
//!     changed terrain,
//!     open-sky normals and burnt ground into the upload queue.
//! Why:
//!     The ring must show the same map as packing the whole terrain at once,
//!     while doing each frame's pack only for the strips that are on the card.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // together(list: [number, number, number, number][]): [number, number, number, number][]
//! // feed(terrain: Terrain, view: View, ring: Ring, up: Uploads, tex: MapTextures): void
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/stream.rs` into scope:
///     `MapTextures` from `map_textures`,
///     `Ring`,
///     `STRIP`,
///     `SLOTS` and `PIECES` from `map_ring`,
///     `Uploads` from `map_uploads`,
///     and the terrain packing constants and `span` from the terrain and frames modules.
/// Why:
///     Feed packs map rows through the terrain,
///     records the occupied ring slots and pushes patches into the upload queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MapTextures } from './map_textures';
/// import { Ring, STRIP, SLOTS, PIECES } from './map_ring';
/// import { Uploads } from './map_uploads';
/// ```
use super::*;

/// Blocks that changed more than once,
/// or that lie in another one,
/// count once.
pub(super) fn together(mut list: Vec<[usize; 4]>) -> Vec<[usize; 4]> {
    let mut out: Vec<[usize; 4]> = Vec::new();
    let size = |a: &[usize; 4]| return (a[1] - a[0]) * (a[3] - a[2]);
    list.sort_by_key(|a| return std::cmp::Reverse(size(a)));
    for a in list {
        // Nearly the same place: one block around both is less work than two.
        match out.iter_mut().find(|b| {
            let both = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])];
            return size(&both) <= size(b) + size(&a)
        }) {
            Some(b) => *b = [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])],
            None => out.push(a),
        }
    }
    return out
}

/// Pack the strips the camera is about to see.
pub(super) fn feed(mut terrain: ResMut<Terrain>, view: Res<View>, mut ring: ResMut<Ring>, mut up: ResMut<Uploads>, tex: Res<MapTextures>) {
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
        up.0.extend(out.into_iter().map(|p| return (tex.get(p.tex), p)));
        ring.slots[s % SLOTS] = Some(s);
        ring.next = None;
    }
    let need: Vec<usize> = (lo..=hi.min(last)).filter(|s| return ring.slots[s % SLOTS] != Some(*s)).collect();
    let mut packed: Vec<Vec<Patch>> = Vec::new();
    if !need.is_empty() {
        let n = std::thread::available_parallelism().map_or(4, |n| return n.get()).min(8);
        if need.len() <= 2 {
            for s in &need {
                let mut out = Vec::new();
                terrain.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                packed.push(out);
            }
        } else {
            // A whole new place: share the work.
            let shared_terrain = &*terrain;
            packed = std::thread::scope(|sc| {
                let jobs: Vec<_> = need
                    .chunks(need.len().div_ceil(n))
                    .map(|part| {
                        return sc.spawn(move || {
                            let mut out = Vec::new();
                            for s in part {
                                shared_terrain.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                            }
                            return out
                        })
                    })
                    .collect();
                return jobs.into_iter().map(|j| return j.join().expect("no terrain strip worker panicked")).collect()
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
        let next_row = if ring.ahead { Some(hi + 1).filter(|strip| return *strip <= last) } else { lo.checked_sub(1) };
        if let Some(strip) = next_row.filter(|row| return ring.slots[row % SLOTS] != Some(*row)) {
            let done = ring.next.filter(|n| return n.0 == strip).map_or(0, |n| return n.1);
            let mut out = Vec::new();
            terrain.pack(done * MAP_W / PIECES, (done + 1) * MAP_W / PIECES, strip * STRIP, (strip + 1) * STRIP, &mut out);
            packed.push(out);
            // What the slot held before lies out of view.
            ring.slots[strip % SLOTS] = None;
            ring.next = Some((strip, done + 1));
            if done + 1 == PIECES {
                ring.slots[strip % SLOTS] = Some(strip);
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
    up.0.extend(packed.into_iter().flatten().map(|p| return (tex.get(p.tex), p)));
}

//! Two small repeating pictures of damage,
//! and what each picture of a machine is made of.
//! The shaders lay them over whatever has lost some of its hull:
//! see marks.wgsl.
use super::grain::mipped;
use super::sprites::Pic;
use crate::world::noise::rand2;
use bevy::math::{Vec2, vec2};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureDataOrder, TextureFormat, TextureViewDescriptor, TextureViewDimension};

const N: usize = 512;
/// The farthest a crack is told of,
/// as a share of the picture's side.
/// The same number stands in marks.wgsl.
const FAR: f32 = 0.06;

/// What a machine is made of,
/// for the marks that a fight leaves on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Stuff {
    /// Has no hull of its own:
    /// a coin,
    /// a stone,
    /// a shot.
    None = 0,
    /// Holes,
    /// bare metal,
    /// soot and torn plates.
    Metal = 1,
    /// Cracks,
    /// splinters gone dull,
    /// and less light.
    Crystal = 2,
    /// Like metal,
    /// but thick:
    /// bigger holes,
    /// more soot,
    /// less glow.
    Armour = 3,
}
/// No kind of picture can be left out here.
pub fn stuff(p: Pic) -> Stuff {
    match p {
        Pic::Kestrel | Pic::Tempest | Pic::Cinder | Pic::Anvil | Pic::Longbow | Pic::Scythe | Pic::Broadside | Pic::Falcon => Stuff::Metal,
        Pic::RivalTempest | Pic::RivalCinder | Pic::RivalLongbow | Pic::RivalScythe | Pic::RivalBroadside | Pic::RivalFalcon => Stuff::Metal,
        Pic::Wraith | Pic::Scarab | Pic::Manta | Pic::Seeker => Stuff::Metal,
        Pic::Crawler | Pic::Cannon | Pic::Gunboat | Pic::Golem | Pic::Mine => Stuff::Armour,
        Pic::Crystal | Pic::Prism => Stuff::Crystal,
        Pic::Rock | Pic::Coin | Pic::Missile | Pic::Blade => Stuff::None,
    }
}

/// The nearest points of a net of cells that repeats after `n` of them:
/// the way to the border between
/// the two nearest,
/// and the numbers of both.
fn net(p: Vec2, n: i32, seed: u32) -> (f32, [IVec2; 2]) {
    let q = p * n as f32;
    let c = q.floor().as_ivec2();
    let point = |k: IVec2| {
        let w = k.rem_euclid(IVec2::splat(n));
        k.as_vec2() + vec2(rand2(w.x, w.y, seed), rand2(w.x, w.y, seed + 1)) * 0.86 + 0.07
    };
    let (mut best, mut near) = (9.0, IVec2::ZERO);
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let d = point(k).distance_squared(q);
            if d < best {
                (best, near) = (d, k);
            }
        }
    }
    let a = point(near);
    let (mut gap, mut next) = (9.0f32, near);
    for y in -2..=2 {
        for x in -2..=2 {
            let k = near + IVec2::new(x, y);
            if k == near {
                continue;
            }
            let b = point(k);
            let d = ((a + b) * 0.5 - q).dot((b - a).normalize());
            if d < gap {
                (gap, next) = (d, k);
            }
        }
    }
    let wrap = |k: IVec2| k.rem_euclid(IVec2::splat(n));
    (gap / n as f32, [wrap(near), wrap(next)])
}
/// Smooth noise between -1 and 1 that repeats after `n` cells.
fn wave(p: Vec2, n: i32, seed: u32) -> f32 {
    let q = p * n as f32;
    let c = q.floor();
    let f = q - c;
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let g = |x: i32, y: i32| rand2((c.x as i32 + x).rem_euclid(n), (c.y as i32 + y).rem_euclid(n), seed);
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * f.x;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * f.x;
    (a + (b - a) * f.y) * 2.0 - 1.0
}
fn ragged(p: Vec2, seed: u32) -> Vec2 {
    let one = |s: u32| wave(p, 14, s) * 0.55 + wave(p, 31, s + 1) * 0.30 + wave(p, 67, s + 2) * 0.15;
    vec2(one(seed), one(seed + 10))
}
/// How late the harm gets to a place,
/// 0 to 1:
/// it spreads from a few spots.
fn late(p: Vec2, spots: i32, seed: u32) -> f32 {
    let q = p * spots as f32;
    let c = q.floor().as_ivec2();
    let mut best = 9.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let w = k.rem_euclid(IVec2::splat(spots));
            best = best.min((k.as_vec2() + vec2(rand2(w.x, w.y, seed), rand2(w.x, w.y, seed + 1))).distance(q));
        }
    }
    (best / 0.95).min(1.0)
}

/// For walls.
/// Red:
/// how far the nearest crack is.
/// Green:
/// the share of the hull that is gone when it opens.
/// Blue:
/// how far the middle of the nearest hole is,
/// 0.5 at its rim.
/// Alpha:
/// when that one comes.
fn wall(p: Vec2) -> [f32; 4] {
    let bend = ragged(p, 300);
    let when = |id: [IVec2; 2], n: i32, seed: u32, from: f32| {
        let mid = |k: IVec2| (k.as_vec2() + 0.5) / n as f32;
        let own = rand2(id[0].x + id[1].x + 40 * (id[0].y + id[1].y), id[0].x * id[1].x + 40 * id[0].y * id[1].y, seed);
        let there = if id[0].as_vec2().distance(id[1].as_vec2()) < 2.5 { (mid(id[0]) + mid(id[1])) * 0.5 } else { mid(id[0]) };
        (from + (0.92 - from) * (late(there, 3, 330) * 0.62 + own * 0.38)).min(0.95)
    };
    // Long cracks, and thin ones between them that come later.
    let (a, ia) = net(p + bend * 0.012, 5, 310);
    let (b, ib) = net(p + bend * 0.012 + 0.37, 13, 320);
    let (ta, tb) = (when(ia, 5, 311, 0.02), when(ib, 13, 321, 0.22));
    let b = b * 1.7 + 0.0022;
    let (crack, open) = if a < b { (a, ta) } else { (b, tb) };
    // Holes where shots went in, near the same spots first: a few big ones, many small ones, none of them round.
    let n = 9;
    let tear = ragged(p * 2.0, 360) * 0.5 + ragged(p * 3.0 + 0.5, 380) * 0.5;
    let q = p * n as f32 + tear * 0.13;
    let c = q.floor().as_ivec2();
    let (mut hole, mut comes) = (1.0f32, 1.0f32);
    for y in -1..=1 {
        for x in -1..=1 {
            let k = c + IVec2::new(x, y);
            let w = k.rem_euclid(IVec2::splat(n));
            let at = k.as_vec2() + vec2(rand2(w.x, w.y, 340), rand2(w.x, w.y, 341));
            // Wherever you look, one of them comes with the first hit.
            let first = w.x % 3 == 1 && w.y % 3 == 1 || rand2(w.x, w.y, 344) < 0.06;
            let when = if first { 0.0 } else { (late((w.as_vec2() + 0.5) / n as f32, 3, 330) * 0.55 + rand2(w.x, w.y, 343) * 0.60 - 0.32).clamp(0.0, 0.95) };
            // The first ones are big enough to be seen at once.
            let r = (0.11 + 0.36 * rand2(w.x, w.y, 342).powi(4)).max(0.30 - when * 2.0);
            // The dark sits high in it, so its lower edge shows.
            let to = (q - at) / r;
            let d = (to - Vec2::Y * 0.34 * (1.0 - to.length()).max(-0.4)).length() * 0.5;
            if d < hole {
                (hole, comes) = (d, when);
            }
        }
    }
    [(crack / FAR).min(1.0), open, hole, comes]
}
/// For crystal.
/// Red and green as above,
/// with straight cracks.
/// Blue:
/// when this splinter goes dull.
fn crystal(p: Vec2) -> [f32; 4] {
    let (a, id) = net(p, 6, 350);
    let own = |k: IVec2, s: u32| rand2(k.x, k.y, s);
    let open = (own(id[0] + id[1], 352) * 0.86).max(0.0);
    let dull = 0.10 + 0.88 * own(id[0], 353);
    [(a / FAR).min(1.0), open, dull, own(id[0], 354)]
}

/// Both pictures,
/// one behind the other.
pub fn marks_image() -> Image {
    let draw = |f: fn(Vec2) -> [f32; 4]| {
        let mut px = vec![[0.0; 4]; N * N];
        let rows = N / 4;
        std::thread::scope(|s| {
            for (i, part) in px.chunks_mut(rows * N).enumerate() {
                s.spawn(move || {
                    for (k, o) in part.iter_mut().enumerate() {
                        *o = f(vec2((k % N) as f32 + 0.5, (i * rows + k / N) as f32 + 0.5) / N as f32);
                    }
                });
            }
        });
        mipped(px, N, N, TextureFormat::Rgba8Unorm)
    };
    let (mut img, second) = (draw(wall), draw(crystal));
    if let (Some(a), Some(b)) = (&mut img.data, &second.data) {
        a.extend_from_slice(b);
    }
    img.texture_descriptor.size.depth_or_array_layers = 2;
    img.data_order = TextureDataOrder::LayerMajor;
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The share of a wall that is a hole or a crack,
    /// with this much of the hull gone.
    fn marked(p: Vec2, harm: f32) -> bool {
        let [crack, open, hole, comes] = wall(p);
        harm > comes && hole < 0.5 || harm > open + 0.05 && crack < 0.12
    }

    #[test]
    fn the_first_hit_shows_on_every_wall_and_more_with_every_quarter() {
        // Parts of the picture as big as the side of a small tower: 9 units.
        for part in 0..9 {
            let corner = vec2((part % 3) as f32, (part / 3) as f32) / 3.0;
            let share = |harm: f32| (0..3600).filter(|i| marked(corner + vec2((i % 60) as f32, (i / 60) as f32) / 180.0, harm)).count() as f32 / 3600.0;
            let steps = [0.032, 0.25, 0.50, 0.75].map(share);
            assert!(steps[0] > 0.004, "part {part}: {steps:?}");
            assert!(steps.windows(2).all(|w| w[1] > w[0] * 1.15), "part {part}: {steps:?}");
        }
    }

    #[test]
    fn the_pictures_repeat_without_a_seam() {
        for f in [wall, crystal] {
            for i in 0..200 {
                let t = i as f32 / 200.0;
                for (a, b) in [(vec2(t, 1e-4), vec2(t, 1.0 + 1e-4)), (vec2(1e-4, t), vec2(1.0 + 1e-4, t))] {
                    let (a, b) = (f(a), f(b));
                    assert!((a[0] - b[0]).abs() < 0.02 && (a[2] - b[2]).abs() < 0.02, "{a:?} {b:?}");
                }
            }
        }
    }
}

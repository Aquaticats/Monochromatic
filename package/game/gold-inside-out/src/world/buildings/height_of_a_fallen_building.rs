//! The low heap a fallen building leaves.
//!
//! What:
//!     `height_of_a_fallen_building.rs` holds `rubble`,
//!     which gives the height of the broken heap a building leaves after it falls at a point in its own axes,
//!     and `slabs`,
//!     the field of tumbled pieces that roughens the heap.
//! Why:
//!     The terrain and the scars call `rubble` to lower a fallen building's stamp to a low pile of debris,
//!     so a wrecked building still shows where it stood without blocking the valley like a standing one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function rubble(site: Site, p: Vec2): number;
//! function slabs(p: Vec2, size: number, seed: Vec2): number;
//! ```

/// What:
///     `use super::*;` brings the parent `src/world/buildings.rs` names this part uses:
///     `Site`,
///     `Kind`,
///     `Vec2` with `vec2`,
///     `profile`,
///     `noise`,
///     `rand2` and `smoothstep`.
/// Why:
///     `rubble` compares the site's kind and caps the heap at the standing height `profile` gives,
///     does its vector arithmetic with `Vec2` and `vec2`,
///     and roughens the outline and the slabs with `noise`,
///     `rand2` and `smoothstep`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Site, profile } from './index';
/// import { Vec2, vec2 } from 'math';
/// import { noise, rand2, smoothstep } from '../noise';
/// ```
use super::*;

/// Height above the base once the building has fallen:
/// a low,
/// broken heap.
pub fn rubble(s: &Site, p: Vec2) -> f32 {
    let full = profile(s, p);
    if full <= 0.0 {
        return 0.0;
    }
    if s.kind == Kind::Pad {
        return full;
    }
    let wall = s.kind == Kind::Wall;
    // Across the building: 0 in the middle, 1 at the walls.
    let d = match s.kind {
        Kind::Wall => p.y.abs() / 3.0,
        Kind::Ziggurat | Kind::Vault | Kind::Obelisk | Kind::TankWorks | Kind::Hangar | Kind::Shipyard | Kind::Yard => p.abs().max_element() / s.r,
        _ => p.length() / s.r,
    };
    let heap = (s.tall * 0.15).clamp(1.5, 5.0) * (1.15 - if wall { 0.3 } else { 0.7 } * d).max(0.25);
    // Broken slabs, large ones and small ones between them.
    let h = (heap * slabs(p, 3.4, s.pos)).max(heap * 0.62 * slabs(p + 7.0, 1.6, s.pos)).max(0.35);
    // Pieces of the outer wall still stand.
    let around = if wall { p.x * 0.35 } else { p.y.arctan2(p.x) * 2.2 };
    let n = noise(around + s.pos.x, s.pos.y, 9) + 0.35 * noise(around * 5.0, s.pos.x, 10);
    let line = ((d - 0.86).abs() * if wall { 3.0 } else { s.r } - 0.75) / 0.4;
    let left = if n > 0.12 && line < 1.0 { s.tall * (0.10 + 0.30 * (n - 0.12)).min(0.24) * (1.0 - line.max(0.0)) } else { 0.0 };
    // The outline crumbles away.
    let worn = d + 0.30 * noise(p.x * 0.55 + s.pos.y, p.y * 0.55, 11) + 0.16 * noise(p.x * 1.9, p.y * 1.9 + s.pos.x, 12);
    return full.min((h * (1.0 - smoothstep(0.86, 1.02, worn))).max(left))
}

/// Height of a field of tumbled slabs,
/// about 0 to 1.4.
fn slabs(p: Vec2, size: f32, seed: Vec2) -> f32 {
    let q = p / size;
    let c = q.floor();
    let (mut a, mut b, mut top) = (9.0f32, 9.0f32, 0.0);
    for j in -1..=1 {
        for i in -1..=1 {
            let k = c + vec2(i as f32, j as f32);
            let (x, y) = (k.x as i32 + seed.x as i32 * 7, k.y as i32 + seed.y as i32);
            let o = k + vec2(rand2(x, y, 90), rand2(x, y, 91));
            let e = q.distance(o);
            if e < a {
                b = a;
                a = e;
                // Each slab leans its own way.
                let lean = vec2(rand2(x, y, 92) - 0.5, rand2(x, y, 93) - 0.5) * 1.1;
                top = 0.30 + 0.80 * rand2(x, y, 94) + (q - o).dot(lean);
            } else if e < b {
                b = e;
            }
        }
    }
    return top.max(0.0) * smoothstep(0.03, 0.22, b - a)
}

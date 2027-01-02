//! Writes a picture of the whole stage from above,
//! for checking the level.
//!
//! What:
//!     A small command line program that grows the stage's land and saves one picture of it as a PPM image,
//!     one pixel per world unit,
//!     or heights alone when a second argument is given.
//! Why:
//!     A programmer changing the valley's ridges,
//!     lakes and roads wants to see the result,
//!     and nothing in the game reads this picture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node mapview.ts [out.ppm] [hi]
//! // grows the stage and writes one PPM picture of the land
//! ```

/// What:
///     `gold_inside_out` is the game's own library crate,
///     and `world` is the folder that holds the valley.
///     `level::Level` describes one stage before it is grown:
///     its ridges,
///     lakes,
///     roads and what stands on it.
///     `terrain::*` brings everything public from the terrain module,
///     namely the `Terrain` height map type,
///     `MAP_W` (map width in cells),
///     `UNITS_W` (map width in world units) and the other constants of that module.
/// Why:
///     The program grows the stage with `Terrain::grow(&Level::stage_one())`,
///     then reads the `Terrain` fields `rows`,
///     `h`,
///     `col` and `ao` to fill the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Level } from '../world/level';
/// import * as terrain from '../world/terrain';
/// ```
use gold_inside_out::world::{level::Level, terrain::*};
/// What:
///     `main` is where the program starts.
///     It grows the stage,
///     builds the PPM pixels from the terrain's heights and colours,
///     and writes them to the file named by the first argument,
///     or `map.ppm` when there is none.
/// Why:
///     One picture per run is the whole program,
///     with no window and no game state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const level = Level.stageOne();
///   const terrain = Terrain.grow(level);
///   // ... fill the pixels and write the PPM file ...
/// }
/// ```
fn main() -> std::io::Result<()> {
    let t0 = std::time::Instant::now();
    let level = Level::stage_one();
    let t = Terrain::grow(&level);
    eprintln!("grown in {:?}: {} rows, {:.0} units", t0.elapsed(), t.rows, t.length());
    let t1 = std::time::Instant::now();
    let mut out = Vec::new();
    for s in 0..32 {
        t.pack(0, MAP_W, s * 64, s * 64 + 64, &mut out);
    }
    eprintln!("packed a full window in {:?}", t1.elapsed());
    // One pixel per unit, the valley running left to right.
    let (w, h) = (t.rows / 4, UNITS_W);
    let mut px = vec![0u8; w * h * 3];
    let hi = std::env::args().nth(2).is_some();
    for y in 0..h {
        for x in 0..w {
            let (mx, my) = (h - 1 - y, x);
            let hh = |a: usize, b: usize| return t.h[(b * 4).min(t.rows - 1) * MAP_W + (a * 4).min(MAP_W - 1)] as f32 / 256.0;
            let z = hh(mx, my);
            let c = t.col[my * 2 * 1024 + mx * 2];
            let lit = 1.0 + (hh(mx + 1, my) - z) * 0.35;
            let ao = t.ao[my * 512 + mx] as f32 / 255.0;
            for k in 0..3 {
                let v = if hi { (z * 2.5).min(255.0) } else { c[k] as f32 * lit.clamp(0.4, 1.6) * ao };
                px[(y * w + x) * 3 + k] = v.min(255.0) as u8;
            }
        }
    }
    let path = std::env::args().nth(1).unwrap_or("map.ppm".into());
    let mut f = format!("P6 {w} {h} 255\n").into_bytes();
    f.extend(px);
    std::fs::write(path, f)?;
    return Ok(())
}

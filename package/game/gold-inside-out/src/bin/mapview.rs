//! Writes a picture of the whole stage from above,
//! for checking the level.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use gold_inside_out::world::{level::Level, terrain::*};
fn main() {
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
            let hh = |a: usize, b: usize| t.h[(b * 4).min(t.rows - 1) * MAP_W + (a * 4).min(MAP_W - 1)] as f32 / 256.0;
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
    std::fs::write(path, f).unwrap();
}

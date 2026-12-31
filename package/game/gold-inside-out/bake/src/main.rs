//! Draws the picture sheets:
//! `pants --no-pantsd export-codegen //package/game/gold-inside-out:draw`.
//!
//! Every model is drawn from many sides without perspective.
//! Two sheets come out:
//! colour (rgb) with coverage (alpha),
//! and at a lower size the surface direction as seen
//! from the picture (rg),
//! its depth (b) and its glow (a).
//! The game lights them live.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use bake::models::{Model, Views, all};
use bake::{draw, frame_basis};
use glam::vec3;
use std::sync::Mutex;

/// Side of one sheet layer in pixels.
const SHEET: usize = 3072;
/// The surface sheet is this many times smaller.
const SURF_DIV: usize = 2;

fn save(path: &str, w: usize, h: usize, data: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut e = png::Encoder::new(f, w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::High);
    e.write_header().unwrap().write_image_data(data).unwrap();
}

fn load(path: &str, side: usize) -> Vec<u8> {
    let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap())).read_info().unwrap();
    let mut px = vec![0; side * side * 4];
    r.next_frame(&mut px).unwrap();
    px
}

fn main() {
    let arg = std::env::args().nth(1);
    let out_dir = "assets/pictures";
    std::fs::create_dir_all(out_dir).unwrap();
    let models = all();
    let q8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;

    // `bake look <name>`: one model from a few sides, lit, for checking the shapes.
    if arg.as_deref() == Some("look") {
        // More names than one show side by side.
        let only: Vec<String> = std::env::args().skip(2).collect();
        let size = 300;
        let picks: Vec<&Model> = models.iter().filter(|m| only.is_empty() || only.iter().any(|n| n == m.name)).collect();
        let (w, h) = (size * 4, size * picks.len());
        let img = Mutex::new(vec![30u8; w * h * 4]);
        let jobs = Mutex::new((0..picks.len() * 4).collect::<Vec<_>>());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    loop {
                        let Some(k) = jobs.lock().unwrap().pop() else { break };
                        let (row, c) = (k / 4, k % 4);
                        let m = picks[row];
                        let (i, j) = match m.views {
                            Views::Chase { rows, .. } => [(0, rows / 2), (3, rows / 2), (7, rows - 3), (0, 1)][c],
                            Views::Half { rows, .. } => [(0, rows / 5), (3, rows / 3), (0, rows / 2), (4, rows * 3 / 4)][c],
                            Views::Above { n } => [(n / 2, n / 5), (n / 5, n / 3), (n / 2, n / 2), (n * 3 / 4, n * 3 / 4)][c],
                        };
                        let (f, u, v) = frame_basis(m.views, i, j);
                        let px = draw(m, i, j, size, 2);
                        let sun = vec3(-0.62, -0.25, 0.62).normalize();
                        let mut img = img.lock().unwrap();
                        for (n, p) in px.iter().enumerate() {
                            let nn = u * p.n.x + v * p.n.y + f * (1.0 - p.n.length_squared()).max(0.0).sqrt();
                            let lin = p.col.powf(2.2);
                            let l = lin * (vec3(2.35, 1.48, 0.95) * nn.dot(sun).max(0.0) + vec3(0.32, 0.27, 0.62)) + lin * p.glow * 3.0;
                            let l = (l / (l + 0.6) * 1.35).powf(1.0 / 2.2);
                            let bg = vec3(0.16, 0.22, 0.30);
                            let o = bg.lerp(l, p.a);
                            let at = ((row * size + n / size) * w + c * size + n % size) * 4;
                            img[at..at + 4].copy_from_slice(&[q8(o.x), q8(o.y), q8(o.z), 255]);
                        }
                    }
                });
            }
        });
        save("assets/pictures/look.png", w, h, &img.into_inner().unwrap());
        return;
    }

    let mut table = String::from("// Written by bake. Do not edit.\n//\n// name, first layer, first slot, picture size, view kind (0 chase, 1 above, 2 half), columns, rows\n");
    table += "pub const PICTURES: &[(&str, u32, u32, u32, u32, u32, u32)] = &[\n";
    // Big pictures first, then small ones, each group on its own layers.
    let mut layer0 = 0usize;
    let mut slots: Vec<(usize, u32, u32, usize, usize)> = Vec::new(); // model, i, j, size, global slot
    for (size, chase) in [(384usize, true), (192, false)] {
        let per = (SHEET / size) * (SHEET / size);
        let mut at = 0;
        for (mi, m) in models.iter().enumerate() {
            let (kind, c, r) = match m.views {
                Views::Chase { cols, rows } => (0u32, cols, rows),
                Views::Above { n } => (1, n, n),
                Views::Half { cols, rows } => (2, cols, rows),
            };
            if (kind == 0) != chase {
                continue;
            }
            table += &format!("    (\"{}\", {}, {}, {}, {}, {}, {}),\n", m.name, layer0, at, size, kind, c, r);
            for j in 0..r {
                for i in 0..c {
                    slots.push((mi, i, j, size, layer0 * 1_000_000 + at));
                    at += 1;
                }
            }
        }
        layer0 += at.div_ceil(per);
    }
    table += &format!("];\npub const LAYERS: u32 = {layer0};\npub const SHEET: u32 = {SHEET};\npub const SURFACE_DIV: u32 = {SURF_DIV};\n");
    eprintln!("{} pictures on {layer0} layers", slots.len());

    let surf = SHEET / SURF_DIV;
    // `bake only <names>`: draw just these again, into the sheets that are there.
    let only: Vec<String> = if arg.as_deref() == Some("only") { std::env::args().skip(2).collect() } else { Vec::new() };
    if !only.is_empty() {
        slots.retain(|s| only.iter().any(|n| n == models[s.0].name));
    }
    let old = |name: String, side: usize| if only.is_empty() { vec![0u8; side * side * 4] } else { load(&name, side) };
    let sheets = Mutex::new((0..layer0).map(|l| (old(format!("{out_dir}/colour_{l}.png"), SHEET), old(format!("{out_dir}/surface_{l}.png"), surf))).collect::<Vec<_>>());
    let jobs = Mutex::new(slots.into_iter());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((mi, i, j, size, g)) = jobs.lock().unwrap().next() else { break };
                    let m = &models[mi];
                    let px = draw(m, i, j, size, 3);
                    let (l0, at) = (g / 1_000_000, g % 1_000_000);
                    let row = SHEET / size;
                    let (l, slot) = (l0 + at / (row * row), at % (row * row));
                    let (x0, y0) = (slot % row * size, slot / row * size);
                    let mut sheets = sheets.lock().unwrap();
                    let (col, sf) = &mut sheets[l];
                    for (n, p) in px.iter().enumerate() {
                        let at = ((y0 + n / size) * SHEET + x0 + n % size) * 4;
                        col[at..at + 4].copy_from_slice(&[q8(p.col.x), q8(p.col.y), q8(p.col.z), q8(p.a)]);
                    }
                    let ss = size / SURF_DIV;
                    for (y, row) in bake::surface(&px, size).chunks_exact(ss * 4).enumerate() {
                        let at = ((y0 / SURF_DIV + y) * surf + x0 / SURF_DIV) * 4;
                        sf[at..at + ss * 4].copy_from_slice(row);
                    }
                }
            });
        }
    });
    let sheets = sheets.into_inner().unwrap();
    std::thread::scope(|s| {
        for (l, (c, n)) in sheets.iter().enumerate() {
            s.spawn(move || {
                save(&format!("{out_dir}/colour_{l}.png"), SHEET, SHEET, c);
                save(&format!("{out_dir}/surface_{l}.png"), surf, surf, n);
            });
        }
    });
    std::fs::write("src/render/pictures.rs", table).unwrap();
}

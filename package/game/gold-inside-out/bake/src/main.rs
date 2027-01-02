//! Draws the picture sheets:
//! `pants --no-pantsd export-codegen //package/game/gold-inside-out:generate.art`.
//!
//! Every model is drawn from many sides without perspective.
//! Two sheets come out:
//! colour (rgb) with coverage (alpha),
//! and at a lower size the surface direction as seen from the picture (rg),
//! its depth (b) and its glow (a).
//! The game lights them live.
//!
//! What:
//!     The program that draws the picture sheets,
//!     writes the `PICTURES` table the game reads in `src/render/pictures.rs`,
//!     and also draws one lit check picture of chosen models.
//!     It has three ways to run:
//!     with no argument it draws every picture into the sheets,
//!     `look <names...>` draws one lit picture of the named models for checking their shapes,
//!     and `only <names...>` draws just those models again into the sheets that are already there.
//! Why:
//!     Git holds no picture,
//!     letter or icon of the game:
//!     this program produces every look of every plane and machine from its formulas.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bake.ts [look names... | only names...]
//! // renders every model from its views into colour and surface sheets
//! ```

/// What:
///     `bake::models` is this program's own module of shapes and paint in `bake/src/models.rs`.
///     `Model` describes one moving thing:
///     its name,
///     a function that gives the signed distance to its shape,
///     a function that gives its paint at a point,
///     and the directions its pictures are drawn from.
///     `Views` is the enum that says whether those directions come from behind (chase),
///     from above on a disc,
///     or from the right half of that disc.
///     `all()` builds the list of every model the game draws.
/// Why:
///     `main` loops over `all()` and matches on each model's `Views` to know its picture grid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { all, Model, Views } from './models';
/// ```
use bake::models::{Model, Views, all};
/// What:
///     `bake` is the crate of the shapes and the way one picture is drawn.
///     `draw` draws one picture of a model from side number `i`,
///     `j` with `ss` by `ss` samples per pixel.
///     `frame_basis` gives the direction from the model to the viewer and the picture's right and up for that side.
/// Why:
///     `main` draws every picture with `draw`,
///     and the lit check picture needs `frame_basis` to turn a stored surface direction into a world direction,
///     so the sun can light it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw, frameBasis } from './lib';
/// ```
use bake::{draw, frame_basis};
/// What:
///     `vec3` comes from `glam`,
///     a small and fast linear algebra crate for 2D and 3D vectors used in Rust graphics programs.
///     `vec3(x, y, z)` builds a `Vec3` of three 32-bit floats.
/// Why:
///     The check picture adds the light from the sun and the glow as 3D colours of three channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { vec3 } from 'gl-matrix';
/// ```
use glam::vec3;
/// What:
///     `std::sync::Mutex` is Rust's standard lock around one value:
///     threads take turns to read or write it so no two write at once.
///     Its siblings are `RwLock` (many readers or one writer) and `Atomic*` (one number without a lock),
///     and it lives in the standard library of both threads and the `std` crate.
/// Why:
///     The drawing threads share the job list and the picture bytes,
///     and each thread locks only to take its next job or to write its own rows of the sheet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to JS workers: no shared mutable object; a worker gets messages or a SharedArrayBuffer with Atomics.
/// ```
use std::sync::Mutex;

/// What:
///     Side of one sheet layer in pixels.
///     `SHEET` is both the width and the height of a colour layer picture,
///     3072 pixels.
///     One such square holds 64 pictures of 384 pixels or 256 of 192 pixels.
/// Why:
///     All pictures of one group share a layer,
///     so the game loads one picture per layer instead of one per model and side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHEET = 3072;
/// ```
const SHEET: usize = 3072;
/// What:
///     The surface sheet is this many times smaller.
///     `SURF_DIV` is 2,
///     so a surface layer is 1536 pixels on a side,
///     a quarter of the colour layer's pixels.
/// Why:
///     The game reads the surface direction and depth blurred over nearby pixels,
///     so they can be at half the detail of colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SURF_DIV = 2;
/// ```
const SURF_DIV: usize = 2;

/// What:
///     `save` writes raw RGBA pixel bytes as one PNG picture at `path`,
///     `w` pixels wide and `h` pixels high,
///     with eight bits per channel and the highest compression.
/// Why:
///     The colour and surface sheets and the check picture all leave the program as PNG files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// import { PNG } from 'pngjs';
/// function save(path: string, w: number, h: number, data: Uint8Array): void {
///   writeFileSync(path, PNG.sync.write({ width: w, height: h, data }));
/// }
/// ```
fn save(path: &str, w: usize, h: usize, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut e = png::Encoder::new(f, w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::High);
    e.write_header()?.write_image_data(data)?;
    return Ok(())
}

/// What:
///     `load` reads one sheet layer picture of `side` by `side` pixels from `path` into raw RGBA bytes,
///     one byte per channel per pixel.
/// Why:
///     `only` redraws a few models onto the sheets that already exist,
///     so the bytes of all other pictures must be kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// function load(path: string, side: number): Uint8Array {
///   return PNG.sync.read(readFileSync(path)).data;
/// }
/// ```
fn load(path: &str, side: usize) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?)).read_info()?;
    let mut px = vec![0; side * side * 4];
    r.next_frame(&mut px)?;
    return Ok(px)
}

/// What:
///     `main` is where the program starts.
///     It reads the first argument for `look` or `only`,
///     builds the picture table and the list of pictures to draw for the two sizes,
///     draws them on a thread for every processor on the machine,
///     saves the colour and surface sheets under `assets/pictures/`,
///     and writes `src/render/pictures.rs`.
///     With `look` it instead draws one lit check picture of the named models and stops.
/// Why:
///     One run regenerates everything the game loads as pictures,
///     and the table written beside the sheets lists where each model's pictures sit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const out = 'assets/pictures';
///   if (args[0] === 'look') { save('assets/pictures/look.png', ...); return; }
///   drawSheets(all(), out);
///   writeFileSync('src/render/pictures.rs', table);
/// }
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arg = std::env::args().nth(1);
    let out_dir = "assets/pictures";
    std::fs::create_dir_all(out_dir)?;
    let models = all();
    let q8 = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;

    // `bake look <name>`: one model from a few sides, lit, for checking the shapes.
    if arg.as_deref() == Some("look") {
        // More names than one show side by side.
        let only: Vec<String> = std::env::args().skip(2).collect();
        let size = 300;
        let picks: Vec<&Model> = models.iter().filter(|m| return only.is_empty() || only.iter().any(|n| return n == m.name)).collect();
        let (w, h) = (size * 4, size * picks.len());
        let img = Mutex::new(vec![30u8; w * h * 4]);
        let jobs = Mutex::new((0..picks.len() * 4).collect::<Vec<_>>());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    loop {
                        let Some(k) = jobs.lock().expect("the places to draw are only held to take one").pop() else { break };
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
                        let mut picture = img.lock().expect("the look picture is only held to add one model's side");
                        for (n, p) in px.iter().enumerate() {
                            let nn = u * p.n.x + v * p.n.y + f * (1.0 - p.n.length_squared()).max(0.0).sqrt();
                            let lin = p.col.powf(2.2);
                            let lit = lin * (vec3(2.35, 1.48, 0.95) * nn.dot(sun).max(0.0) + vec3(0.32, 0.27, 0.62)) + lin * p.glow * 3.0;
                            let tone = (lit / (lit + 0.6) * 1.35).powf(1.0 / 2.2);
                            let bg = vec3(0.16, 0.22, 0.30);
                            let o = bg.lerp(tone, p.a);
                            let at = ((row * size + n / size) * w + c * size + n % size) * 4;
                            picture[at..at + 4].copy_from_slice(&[q8(o.x), q8(o.y), q8(o.z), 255]);
                        }
                    }
                });
            }
        });
        save("assets/pictures/look.png", w, h, &img.into_inner().expect("no thread panics while drawing the look picture"))?;
        return Ok(());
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
        slots.retain(|s| return only.iter().any(|n| return n == models[s.0].name));
    }
    let old = |name: String, side: usize| if only.is_empty() { return Ok(vec![0u8; side * side * 4]) } else { return load(&name, side) };
    let sheets = Mutex::new((0..layer0).map(|l| return Ok((old(format!("{out_dir}/colour_{l}.png"), SHEET)?, old(format!("{out_dir}/surface_{l}.png"), surf)?))).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?);
    let jobs = Mutex::new(slots.into_iter());
    let threads = std::thread::available_parallelism().map_or(4, |n| return n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((mi, i, j, size, g)) = jobs.lock().expect("the pictures to draw are only held to take one").next() else { break };
                    let m = &models[mi];
                    let px = draw(m, i, j, size, 3);
                    let (l0, at) = (g / 1_000_000, g % 1_000_000);
                    let row = SHEET / size;
                    let (l, slot) = (l0 + at / (row * row), at % (row * row));
                    let (x0, y0) = (slot % row * size, slot / row * size);
                    let mut locked = sheets.lock().expect("the sheets are only held to draw one picture into");
                    let (col, sf) = &mut locked[l];
                    for (n, p) in px.iter().enumerate() {
                        let at_px = ((y0 + n / size) * SHEET + x0 + n % size) * 4;
                        col[at_px..at_px + 4].copy_from_slice(&[q8(p.col.x), q8(p.col.y), q8(p.col.z), q8(p.a)]);
                    }
                    let ss = size / SURF_DIV;
                    for (y, chunk) in bake::surface(&px, size).chunks_exact(ss * 4).enumerate() {
                        let at_px = ((y0 / SURF_DIV + y) * surf + x0 / SURF_DIV) * 4;
                        sf[at_px..at_px + ss * 4].copy_from_slice(chunk);
                    }
                }
            });
        }
    });
    let finished_sheets = sheets.into_inner().expect("no thread panics while drawing pictures into the sheets");
    let unwritten = std::thread::scope(|s| {
        let saves: Vec<_> = finished_sheets.iter().enumerate().map(|(l, (c, n))| {
            return s.spawn(move || {
                save(&format!("{out_dir}/colour_{l}.png"), SHEET, SHEET, c).map_err(|e| format!("colour_{l}.png: {e}"))?;
                return save(&format!("{out_dir}/surface_{l}.png"), surf, surf, n).map_err(|e| format!("surface_{l}.png: {e}"))
            })
        }).collect();
        return saves.into_iter().filter_map(|h| return h.join().expect("no thread panics while saving sheets").err()).next()
    });
    if let Some(e) = unwritten {
        return Err(e.into())
    }
    std::fs::write("src/render/pictures.rs", table)?;
    return Ok(())
}

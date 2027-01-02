//! How long one large picture takes both ways,
//! and how far they are apart.
//!
//! What:
//!     A small command line program that draws every model at one chosen side twice,
//!     once with the careful `draw` and once with the quick `draw_fast`,
//!     and prints both times,
//!     their ratio and how far apart the two pictures are.
//! Why:
//!     The game draws larger pictures while you fly with the quick way,
//!     so this program checks what the quick way saves and what it changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node speed.ts [size=768]
//! // times the careful and the quick pictogram drawing for every model
//! ```

/// What:
///     `bake` is the game's own crate that holds the shapes of everything that moves,
///     in the folder `bake` of the game package.
///     `draw` draws one picture with the same care for every pixel,
///     `draw_fast` draws it several times as fast by letting neighbours share the way to the shape,
///     and `models::*` brings the `Model` type,
///     the `Views` enum and `all()`,
///     which lists every model the game draws.
/// Why:
///     The program loops over `all()` and times both ways of drawing on the same model at the same side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw, drawFast } from '../src/lib';
/// import { all, Model, Views } from '../src/models';
/// ```
use bake::{draw, draw_fast, models::*};
/// What:
///     `main` is where the program starts.
///     It reads an optional side length in pixels from the first argument,
///     or uses 768,
///     draws every model at one chosen side with `draw` and with `draw_fast` on four threads,
///     and prints the times,
///     their ratio and how far off the quick picture is.
/// Why:
///     The game draws larger close-up pictures with `draw_fast`,
///     so this program measures what that choice costs and gains against the careful `draw`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const size = Number(process.argv[2] ?? 768);
///   for (const model of all()) {
///     const slow = timed(() => draw(model, i, j, size, 3));
///     const fast = timed(() => drawFast(model, i, j, size));
///     console.log(model.name, slow, fast, compare(slow.pixels, fast.pixels));
///   }
/// }
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let size: usize = std::env::args().nth(1).map_or(Ok(768), |a| return a.parse())?;
    let all = all();
    let t0 = std::sync::Mutex::new((0.0, 0.0));
    let jobs = std::sync::Mutex::new(all.iter());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let Some(m) = jobs.lock().expect("the models to draw are only held to take one").next() else { break };
                    let (i, j) = match m.views {
                        Views::Chase { .. } => (2, 3),
                        Views::Half { cols, rows } => (cols / 3, rows / 3),
                        Views::Above { n } => (n / 2, n / 3),
                    };
                    let slow_at = std::time::Instant::now();
                    let slow = draw(m, i, j, size, 3);
                    let a = slow_at.elapsed().as_secs_f32();
                    let fast_at = std::time::Instant::now();
                    let fast = draw_fast(m, i, j, size);
                    let b = fast_at.elapsed().as_secs_f32();
                    let (mut off, mut far, mut n) = (0.0, 0, 0);
                    for (p, q) in slow.iter().zip(&fast) {
                        if p.a > 0.0 || q.a > 0.0 {
                            let d = (p.col * p.a - q.col * q.a).abs().max_element().max((p.a - q.a).abs());
                            off += d * d;
                            far += (d > 0.12) as u32;
                            n += 1;
                        }
                    }
                    println!("{:16} {a:6.2} s  {b:5.2} s  {:4.1}x  off {:.4}, far off {:.2}%", m.name, a / b, (off / n as f32).sqrt(), far as f32 / n as f32 * 100.0);
                    let mut totals = t0.lock().expect("the running totals are only held to add one");
                    totals.0 += a;
                    totals.1 += b;
                }
            });
        }
    });
    let t = t0.into_inner().expect("no thread panics while timing the drawings");
    println!("all: {:.1} s, {:.1} s", t.0, t.1);
    return Ok(())
}

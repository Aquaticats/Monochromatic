//! How long one large picture takes both ways,
//! and how far they are apart.
use bake::{draw, draw_fast, models::*};
fn main() {
    let size: usize = std::env::args().nth(1).map_or(768, |a| a.parse().unwrap());
    let all = all();
    let t0 = std::sync::Mutex::new((0.0, 0.0));
    let jobs = std::sync::Mutex::new(all.iter());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let Some(m) = jobs.lock().unwrap().next() else { break };
                    let (i, j) = match m.views {
                        Views::Chase { .. } => (2, 3),
                        Views::Half { cols, rows } => (cols / 3, rows / 3),
                        Views::Above { n } => (n / 2, n / 3),
                    };
                    let t = std::time::Instant::now();
                    let slow = draw(m, i, j, size, 3);
                    let a = t.elapsed().as_secs_f32();
                    let t = std::time::Instant::now();
                    let fast = draw_fast(m, i, j, size);
                    let b = t.elapsed().as_secs_f32();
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
                    let mut t = t0.lock().unwrap();
                    t.0 += a;
                    t.1 += b;
                }
            });
        }
    });
    let t = t0.into_inner().unwrap();
    println!("all: {:.1} s, {:.1} s", t.0, t.1);
}

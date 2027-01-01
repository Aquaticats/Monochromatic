//! How well the game puts a thing together from its three nearest pictures,
//! for sides in between:
//! against
//! the shape itself.
//! Prints how far off each way of doing it is,
//! and writes pictures of it.
//! `cargo run --release --manifest-path bake/Cargo.toml --example leaves -- side folder names...`
use bake::{PAD, Px, draw_fast, draw_from, frame_basis, models::*, place};
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
use std::collections::HashMap;

thread_local! {
    /// How often a picture was read.
    static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

struct Pic {
    f: Vec3,
    u: Vec3,
    v: Vec3,
    side: usize,
    px: Vec<Px>,
    deep: Vec<f32>,
    /// Between which depths all of it lies.
    slab: (f32, f32),
}
impl Pic {
    fn bil<T: Copy>(uv: Vec2, w: usize, at: impl Fn(usize) -> T, mix: impl Fn(T, T, f32) -> T) -> T {
        let p = (uv.clamp(Vec2::splat(0.008), Vec2::splat(0.992)) * w as f32 - 0.5).max(Vec2::ZERO);
        let (x, y) = ((p.x as usize).min(w - 2), (p.y as usize).min(w - 2));
        let (fx, fy) = (p.x - x as f32, p.y - y as f32);
        let c = y * w + x;
        mix(mix(at(c), at(c + 1), fx), mix(at(c + w), at(c + w + 1), fx), fy)
    }
    fn depth(&self, uv: Vec2) -> f32 {
        READS.with(|r| r.set(r.get() + 1));
        Self::bil(uv, self.side / 2, |c| self.deep[c], |a, b, t| a + (b - a) * t)
    }
    fn colour(&self, uv: Vec2) -> Vec4 {
        READS.with(|r| r.set(r.get() + 1));
        Self::bil(uv, self.side, |c| self.px[c].col.extend(self.px[c].a), |a, b, t| a + (b - a) * t)
    }
    fn face(&self, uv: Vec2) -> Vec2 {
        Self::bil(uv, self.side, |c| self.px[c].n, |a, b, t| a + (b - a) * t)
    }
    fn uv(&self, x: Vec3) -> Vec2 {
        vec2(x.dot(self.u), -x.dot(self.v)) / PAD * 0.5 + 0.5
    }
}

/// As in the sheets:
/// guess the middle plane,
/// read its depth,
/// step there,
/// twice more.
fn guess(l: &Pic, ro: Vec3, rd: Vec3) -> (f32, f32, Vec2) {
    let (rf, off) = (rd.dot(l.f), ro.dot(l.f));
    let mut t = -off / rf;
    let mut uv = l.uv(ro + rd * t);
    for k in 0..3 {
        let to = (l.depth(uv) - off) / rf;
        t += (to - t) * if k == 0 { 1.0 } else { 0.75 };
        uv = l.uv(ro + rd * t);
    }
    (t, 1.0, uv)
}
include!("meet.rs");

fn put(at: &[(&Pic, f32)], ro: Vec3, rd: Vec3, how: usize) -> Vec4 {
    let (mut col, mut a, mut known) = (Vec3::ZERO, 0.0, 1.0f32);
    for &(l, w) in at {
        let mut w = w;
        let (_, state, uv) = if how == 0 { guess(l, ro, rd) } else { meet(l, ro, rd) };
        if state == 0.0 || uv.cmplt(Vec2::ZERO).any() || uv.cmpgt(Vec2::ONE).any() {
            continue;
        }
        if state < -1.0 {
            known -= w;
            continue;
        }
        if state < 0.0 {
            let k = var("K", 0.003);
            known -= w * (1.0 - k);
            w *= k;
        }
        let c = l.colour(uv);
        col += c.truncate() * w * c.w;
        a += w * c.w;
    }
    if how == 1 && known < 0.05 && a < 0.5 * known {
        return put(at, ro, rd, 0);
    }
    if a < 0.001 {
        return Vec4::ZERO;
    }
    let al = (a / known.max(var("M", 0.003))).min(1.0);
    let t = ((al - 0.02) / 0.96).clamp(0.0, 1.0);
    (col / a * (t * t * (3.0 - 2.0 * t))).extend(t * t * (3.0 - 2.0 * t))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let side: usize = args.next().unwrap().parse().unwrap();
    let dir = args.next().unwrap();
    let names: Vec<String> = args.collect();
    let finer = ["mine", "crystal"];
    let mut sum = [[0.0f64; 2]; 2];
    let mut n = 0.0;
    for name in &names {
        let all = all();
        let m = all.iter().find(|m| m.name == name).unwrap();
        let views = match m.views {
            Views::Above { n } if finer.contains(&m.name) => Views::Above { n: n * 2 - 1 },
            v => v,
        };
        let m = Model { views, ..*m };
        let (cols, rows) = match views {
            Views::Chase { cols, rows } | Views::Half { cols, rows } => (cols, rows),
            Views::Above { n } => (n, n),
        };
        const SHOTS: usize = 8;
        // Somewhere between the pictures, on the side the game shows: some in the middle of three, some close to one.
        let looks: Vec<Vec2> = (0..SHOTS)
            .map(|k| {
                let g = vec2([0.31, 0.12, 0.55, 0.73, 0.42, 0.65, 0.25, 0.5][k], [0.36, 0.22, 0.31, 0.27, 0.30, 0.42, 0.45, 0.2][k]) * vec2(cols as f32 - 1.0, rows as f32 - 1.0);
                g.floor() + [vec2(0.35, 0.30), vec2(0.5, 0.2), vec2(0.7, 0.6), vec2(0.25, 0.65), vec2(0.12, 0.10), vec2(0.90, 0.95), vec2(0.45, 0.04), vec2(0.15, 0.80)][k]
            })
            .collect();
        // `MANY=1`: other sides, spread evenly.
        let looks: Vec<Vec2> = if var("MANY", 0.0) > 0.0 {
            (0..SHOTS).map(|k| (k as f32 + var("MANY", 0.0) * 8.0) * vec2(0.754_877_7, 0.569_840_3)).map(|p| (p - p.floor()) * vec2(cols as f32 - 1.01, (rows as f32 - 1.01) * 0.7) + vec2(0.0, rows as f32 * 0.1)).collect()
        } else {
            looks
        };
        let last = vec2(cols as f32 - 1.0, rows as f32 - 1.0);
        let corners = |g: Vec2| {
            let b = g.floor().min(last - 1.0);
            let t = g - b;
            let l = if t.x + t.y < 1.0 { [(b, 1.0 - t.x - t.y), (b + Vec2::X, t.x), (b + Vec2::Y, t.y)] } else { [(b + 1.0, t.x + t.y - 1.0), (b + Vec2::X, 1.0 - t.y), (b + Vec2::Y, 1.0 - t.x)] };
            let s: f32 = l.iter().map(|l| l.1 * l.1).sum();
            l.map(|(p, w)| ((p.x as u32, p.y as u32), w * w / s))
        };
        let mut need: Vec<(u32, u32)> = looks.iter().flat_map(|&g| corners(g).map(|c| c.0)).collect();
        need.sort();
        need.dedup();
        let jobs = std::sync::Mutex::new(need);
        let pics = std::sync::Mutex::new(HashMap::new());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    loop {
                        let Some((i, j)) = jobs.lock().unwrap().pop() else { break };
                        let (f, u, v) = frame_basis(m.views, i, j);
                        let px = draw_fast(&m, i, j, side);
                        let deep = bake::depth(&px, side);
                        let slab = px.iter().filter(|p| p.a > 0.0).fold((1.0f32, -1.0f32), |(a, b), p| (a.min(p.depth), b.max(p.depth)));
                        pics.lock().unwrap().insert((i, j), Pic { f, u, v, side, px, deep, slab });
                    }
                });
            }
        });
        let pics = pics.into_inner().unwrap();
        let size = 384;
        let rows_out: Vec<_> = std::thread::scope(|s| {
            let jobs: Vec<_> = looks
                .iter()
                .map(|&g| {
                    let (pics, m, corners) = (&pics, &m, &corners);
                    s.spawn(move || {
                        // The direction whose place is g: from its nearest whole one on, by small steps.
                        let mut f = frame_basis(m.views, g.x.round() as u32, g.y.round() as u32).0;
                        for _ in 0..200 {
                            let off = |f: Vec3| (place(m.views, f) * last - g).length();
                            let h = 0.02 * off(f).min(1.0);
                            for d in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
                                let q = (f + d * h).normalize();
                                if off(q) < off(f) {
                                    f = q;
                                }
                            }
                        }
                        let v = (Vec3::Y - f * f.y).normalize();
                        let u = v.cross(f);
                        let truth = draw_from(m, (f, u, v), size, 2);
                        let at: Vec<(&Pic, f32)> = corners(g).iter().filter(|c| c.1 > 0.02).map(|(c, w)| (&pics[c], *w)).collect();
                        let mut img = vec![truth.iter().map(|p| (p.col * p.a).extend(p.a)).collect::<Vec<Vec4>>()];
                        for how in 0..2 {
                            img.push(
                                (0..size * size)
                                    .map(|c| {
                                        let (sx, sy) = (((c % size) as f32 + 0.5) / size as f32 * 2.0 - 1.0, 1.0 - ((c / size) as f32 + 0.5) / size as f32 * 2.0);
                                        put(&at, (u * sx + v * sy) * PAD + f * 5.0, -f, how)
                                    })
                                    .collect(),
                            );
                        }
                        // Not the first way, only the second.
                        READS.with(|r| r.set(0));
                        let hits = (0..size * size).filter(|c| {
                            let (sx, sy) = (((c % size) as f32 + 0.5) / size as f32 * 2.0 - 1.0, 1.0 - ((c / size) as f32 + 0.5) / size as f32 * 2.0);
                            put(&at, (u * sx + v * sy) * PAD + f * 5.0, -f, 1).w > 0.0
                        }).count();
                        img.push(vec![Vec4::splat(READS.with(|r| r.get()) as f32 / (size * size) as f32), Vec4::splat(hits as f32)]);
                        img
                    })
                })
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        print!("{name:16}");
        for how in 0..2 {
            let (mut off, mut far, mut seen) = (0.0f64, 0.0f64, 0.0f64);
            for r in &rows_out {
                for (a, b) in r[0].iter().zip(&r[how + 1]) {
                    if a.w > 0.0 || b.w > 0.0 {
                        let d = (*a - *b).abs().max_element() as f64;
                        off += d * d;
                        far += (d > 0.2) as u32 as f64;
                        seen += 1.0;
                    }
                }
            }
            print!("  {}: off {:.4}, clearly wrong {:5.2}%", ["guess", "meet"][how], (off / seen).sqrt(), far / seen * 100.0);
            sum[how][0] += (off / seen).sqrt();
            sum[how][1] += far / seen * 100.0;
        }
        n += 1.0;
        println!("  {:.1} reads for each pixel of its square", rows_out.iter().map(|r| r[3][0].x).sum::<f32>() / rows_out.len() as f32);
        let (w, h) = (size * 3, size * SHOTS);
        let mut out = vec![0u8; w * h * 4];
        for (r, row) in rows_out.iter().enumerate() {
            for (k, img) in row.iter().take(3).enumerate() {
                for (c, p) in img.iter().enumerate() {
                    let o = ((r * size + c / size) * w + k * size + c % size) * 4;
                    let q = p.truncate() + vec3(0.16, 0.22, 0.30) * (1.0 - p.w);
                    out[o..o + 4].copy_from_slice(&[(q.x * 255.0) as u8, (q.y * 255.0) as u8, (q.z * 255.0) as u8, 255]);
                }
            }
        }
        let f = std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{name}.png")).unwrap());
        let mut e = png::Encoder::new(f, w as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&out).unwrap();
    }
    println!("all              guess: {:.4}, {:.2}%   meet: {:.4}, {:.2}%", sum[0][0] / n, sum[0][1] / n, sum[1][0] / n, sum[1][1] / n);
}

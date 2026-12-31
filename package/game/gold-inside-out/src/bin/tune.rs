//! Looks for the best way to fly a kind of plane:
//! tries many styles in the same games and keeps what wins.
//! `tune kind [rounds=3] [tries=24] [seed=1]`.
//! In two games of three the plane is all by itself,
//! and
//! in the third a Kestrel is bought to fly along (a Tempest for the Kestrel).

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use gold_inside_out::game::{pilot::{STYLES, Style}, planes::*};
use gold_inside_out::trial::{Squad, average, many};
use gold_inside_out::world::{level::Level, terrain::Terrain};

const WHATS: [(&str, f32, f32, f32); 12] = [("from", 15.0, 20.0, 230.0), ("hold", 12.0, 2.0, 130.0), ("slow", 8.0, 0.0, 50.0), ("trust", 0.2, 0.2, 2.0), ("over", 0.3, 0.3, 4.0), ("keep", 0.8, 0.0, 8.0), ("hunt", 0.4, 0.2, 6.0), ("fear", 0.25, 0.3, 3.0), ("home", 0.25, 0.0, 2.0), ("patience", 1.2, 1.5, 12.0), ("gear", 0.3, 0.4, 3.0), ("tanks", 0.3, 0.2, 3.0)];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |w: &str, d: f32| args.iter().find_map(|a| a.strip_prefix(w)?.parse::<f32>().ok()).unwrap_or(d);
    let named = |n: &str| KINDS.into_iter().find(|k| k.name().eq_ignore_ascii_case(n));
    let k = named(&args[0]).expect("a kind");
    let (rounds, tries) = (num("rounds=", 3.0) as usize, num("tries=", 24.0) as usize);
    let mut seed = num("seed=", 1.0) as u64 * 7919;
    let mut dice = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as f64 / (1u64 << 31) as f64) as f32
    };
    let land = Terrain::grow(&Level::stage_one());
    let mate = if k == Kind::Kestrel { Kind::Tempest } else { Kind::Kestrel };
    let squads: Vec<Squad> = ["-", "-", mate.name()].iter().map(|m| Squad::read(&format!("{}/{m}", k.name())).unwrap()).collect();
    let read = |s: &Style| [s.from, s.hold, s.slow, s.trust, s.over, s.keep, s.hunt, s.fear, s.home, s.patience, s.gear, s.tanks];
    let make = |v: [f32; 12]| Style { from: v[0], hold: v[1], slow: v[2], trust: v[3], over: v[4], keep: v[5], hunt: v[6], fear: v[7], home: v[8], patience: v[9], gear: v[10], tanks: v[11] };
    // The best so far, with all their games.
    let mut best: Vec<([f32; 12], Vec<f32>)> = vec![(read(&STYLES[k.number()]), Vec::new())];
    let mut wide = 1.0;
    for round in 0..rounds {
        let mut list = best.clone();
        while list.len() < tries {
            let mut v = best[(dice() * best.len() as f32) as usize % best.len()].0;
            for (x, (_, step, lo, hi)) in v.iter_mut().zip(WHATS) {
                if dice() < 0.4 {
                    let g = (0..6).map(|_| dice()).sum::<f32>() - 3.0;
                    *x = (*x + g * 1.4 * step * wide).clamp(lo, hi);
                }
            }
            list.push((v, Vec::new()));
        }
        // All of them play a few games, the better half some more, and the best quarter more again.
        for (share, games) in [(1.0, 9usize), (0.4, 21), (0.15, 60)] {
            let n = ((tries as f32 * share).ceil() as usize).max(3).min(list.len());
            list.truncate(n);
            let mut jobs = Vec::new();
            for (i, x) in list.iter().enumerate() {
                for g in x.1.len()..games {
                    let mut styles = STYLES;
                    styles[k.number()] = make(x.0);
                    jobs.push((i, squads[g % squads.len()].clone(), styles, g as f32 * 7.0));
                }
            }
            let got = many(&land, &jobs, 0);
            for ((i, ..), g) in jobs.iter().zip(got) {
                list[*i].1.push(g.done());
            }
            list.sort_by(|a, b| average(&b.1).total_cmp(&average(&a.1)));
        }
        println!("{} round {round}", k.name());
        for (v, s) in &list {
            println!("  {:.3} in {}: {}", average(s), s.len(), WHATS.iter().zip(v).map(|(w, x)| format!("{} {:.2}", w.0, x)).collect::<Vec<_>>().join(", "));
        }
        best = list;
        wide *= 0.75;
    }
}

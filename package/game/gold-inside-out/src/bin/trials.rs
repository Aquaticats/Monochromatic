//! Plays many whole games without a window,
//! on all cores,
//! and says how each squadron did.
//! `trials [games=40] [late=0] [up=n] [gold=n] [lines] squadron ...` where a squadron is the first plane and those
//! bought later:
//! `kestrel/tempest/falcon`,
//! `kestrel` with the usual fleet,
//! `kestrel/-` with no other plane,
//! or
//! `kestrel/?` with the others in another order each game.
//! `late=600` starts every game ten seconds later,
//! `up=1` with every upgrade one step up.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use gold_inside_out::game::{pilot, planes::KINDS};
use gold_inside_out::trial::{Did, Game, SOURCES, Squad, kind, play};
use gold_inside_out::world::{level::Level, terrain::Terrain};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

const WHATS: [&str; 12] = ["from", "hold", "slow", "trust", "over", "keep", "hunt", "fear", "home", "patience", "gear", "tanks"];
fn set(s: &mut pilot::Style, what: &str, v: f32) {
    let i = WHATS.iter().position(|w| *w == what).unwrap_or_else(|| panic!("no {what} in a style"));
    *[&mut s.from, &mut s.hold, &mut s.slow, &mut s.trust, &mut s.over, &mut s.keep, &mut s.hunt, &mut s.fear, &mut s.home, &mut s.patience, &mut s.gear, &mut s.tanks][i] = v;
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |w: &str, d: f32| args.iter().find_map(|a| a.strip_prefix(w)?.parse::<f32>().ok()).unwrap_or(d);
    let (n, late, up, gold) = (num("games=", 40.0) as usize, num("late=", 0.0), num("up=", 0.0) as usize, num("gold=", 0.0) as u32);
    let lines = args.iter().any(|a| a == "lines");
    let squads: Vec<Squad> = args.iter().filter(|a| !a.contains('.')).filter_map(|a| Squad::read(a)).collect();
    // `tempest.hold=30` tries another way to fly one.
    let mut styles = pilot::Styles::default();
    for (k, rest) in args.iter().filter_map(|a| a.split_once('.')).filter_map(|(k, r)| kind(k).map(|k| (k, r))) {
        let (what, v) = rest.split_once('=').expect("kind.what=number");
        set(&mut styles.0[k.number()], what, v.parse().expect("a number"));
    }
    let land = Terrain::grow(&Level::stage_one());
    let next = AtomicUsize::new(0);
    let done: Vec<Mutex<Vec<(usize, Game)>>> = squads.iter().map(|_| Mutex::new(Vec::new())).collect();
    let cores = num("cores=", std::thread::available_parallelism().map_or(4, |x| x.get()) as f32) as usize;
    let t0 = std::time::Instant::now();
    std::thread::scope(|sc| {
        for _ in 0..cores {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n * squads.len() {
                        break;
                    }
                    let (s, k) = (i / n, i % n);
                    // Each game starts a little later than the one before: that is enough to make another game of it.
                    let g = play(&land, &squads[s], &styles, late + k as f32 * 7.0, up, gold);
                    let mut list = done[s].lock().unwrap();
                    list.push((k, g));
                    if list.len() == n {
                        list.sort_by_key(|x| x.0);
                        report(&squads[s], &list, lines, late);
                    }
                }
            });
        }
    });
    eprintln!("{:.0} s", t0.elapsed().as_secs_f32());
}

fn report(s: &Squad, list: &[(usize, Game)], lines: bool, late: f32) {
    let n = list.len() as f32;
    let mean = |f: &dyn Fn(&Game) -> f32| list.iter().map(|x| f(&x.1)).sum::<f32>() / n;
    let won: Vec<&Game> = list.iter().map(|x| &x.1).filter(|g| g.won).collect();
    let of_won = |f: &dyn Fn(&Game) -> f32| if won.is_empty() { 0.0 } else { won.iter().map(|g| f(g)).sum::<f32>() / won.len() as f32 };
    let mut out = format!(
        "{:<28} won {:>3}/{:<3} | score {:.3} | time {:>4.0} s | lost {:.2} (won games {:.2}) | wrecked {:>4.1} | gold: loads {:>4.0} planes {:>4.0} gear {:>4.0} left {:>4.0}\n",
        s.name, won.len(), list.len(), mean(&|g| g.score()), of_won(&|g| g.time), mean(&|g| g.lost as f32), of_won(&|g| g.lost as f32), mean(&|g| g.wrecked as f32), mean(&|g| g.loads as f32), mean(&|g| g.planes as f32), mean(&|g| g.gear as f32), mean(&|g| g.left as f32)
    );
    out += &format!("    earned {:.0} | harm a game: {}\n", mean(&|g| g.earned as f32), SOURCES.iter().enumerate().map(|(i, s)| format!("{s} {:.0}", mean(&|g| g.harm[i]))).collect::<Vec<_>>().join(", "));
    for k in KINDS {
        let sum = |f: &dyn Fn(&Did) -> f32| list.iter().map(|x| f(&x.1.did[k.number()])).sum::<f32>();
        let air = sum(&|d| d.air);
        if air > 0.0 {
            let lost = sum(&|d| d.lost as f32);
            out += &format!(
                "    {:<10} air {:>5.0} s | a life {:>4.0} s | in a minute: {:.2} buildings {:.2} machines, harm walls {:>5.0} foes {:>5.0}, hurt {:>4.0} | bought {:.2} | still {:.0}% back {:.0}% dry {:.1}% | fuel {:.0} a game, {:.2} a second\n",
                k.name(), air / n, air / lost.max(1.0), sum(&|d| d.buildings as f32) / air * 60.0, sum(&|d| d.machines as f32) / air * 60.0, sum(&|d| d.walls) / air * 60.0, sum(&|d| d.foes) / air * 60.0, sum(&|d| d.hurt) / air * 60.0, sum(&|d| d.bought as f32) / n,
                sum(&|d| d.still) / air * 100.0, sum(&|d| d.back) / air * 100.0, sum(&|d| d.dry) / air * 100.0, sum(&|d| d.burnt) / n, sum(&|d| d.burnt) / air
            );
        }
    }
    if s.mixed {
        // Which plane does best when it is one of the first two that are bought?
        for k in KINDS.into_iter().filter(|k| *k != s.first) {
            let with: Vec<f32> = list.iter().filter(|x| s.buys((late + x.0 as f32 * 7.0) as u32)[..2].contains(&k)).map(|x| x.1.won as u8 as f32).collect();
            out += &format!("    {:<10} bought first or second: won {:.0}% of {}\n", k.name(), 100.0 * with.iter().sum::<f32>() / with.len().max(1) as f32, with.len());
        }
    }
    if lines {
        for (k, g) in list {
            out += &format!("      #{k} {} {:.0} s, wrecked {}, lost {}, left {} {}{}\n", if g.won { "WON " } else { "lost" }, g.time, g.wrecked, g.lost, g.left, if g.won { "" } else { &g.last }, g.log);
        }
    }
    println!("{out}");
}

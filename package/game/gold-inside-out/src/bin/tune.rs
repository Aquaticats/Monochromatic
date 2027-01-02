//! Looks for the best way to fly a kind of plane:
//! tries many styles in the same games and keeps what wins.
//! `tune kind [rounds=3] [tries=24] [seed=1]`.
//! In two games of three the plane is all by itself,
//! and in the third a Kestrel is bought to fly along (a Tempest for the Kestrel).
//!
//! What:
//!     A search program that tries many values of the twelve numbers of a pilot style for one kind of plane.
//!     Every round it plays whole games without a window with each candidate style,
//!     keeps the better ones and tries small changes of them,
//!     and prints the ranking and the twelve numbers of each style.
//! Why:
//!     How a plane is flown is a dozen weights,
//!     from how far in front of a wall a run begins to how long it waits at a building,
//!     and playing games shows which values win more.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node tune.ts <kind> [rounds=3] [tries=24] [seed=1]
//! // searches the pilot style of one plane kind by playing games
//! ```

/// What:
///     `gold_inside_out::game::pilot` is the module that says how the computer flies a plane.
///     `Style` is the set of twelve numbers that describes how a pilot flies one kind of plane,
///     and `STYLES` is the starting style of each of the eight kinds.
///     `planes::*` brings `KINDS`,
///     the list of the eight plane kinds,
///     and `Kind`,
///     with methods `name()` and `number()`.
/// Why:
///     `main` reads the starting style of the chosen kind,
///     copies `STYLES` into each game and replaces only that kind's entry with the style under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STYLES, Style } from '../game/pilot';
/// import { KINDS, Kind } from '../game/planes';
/// ```
use gold_inside_out::game::{pilot::{STYLES, Style}, planes::*};
/// What:
///     `gold_inside_out::trial` is the module that plays whole games without a window.
///     `Squad` is the first plane of a game and the planes the computer buys later,
///     `average` is the mean of a list of numbers,
///     and `many` plays a list of games on every core and returns their results.
/// Why:
///     Every candidate style is scored by the average of its games,
///     and the three squads here are the same in every round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Squad, average, many } from '../trial';
/// ```
use gold_inside_out::trial::{Squad, average, many};
/// What:
///     `gold_inside_out::world` holds the valley.
///     `Level` describes the one stage and `Terrain` is that stage grown into a height map.
/// Why:
///     `main` grows the stage once with `Terrain::grow(&Level::stage_one())` and hands it to every game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Level } from '../world/level';
/// import { Terrain } from '../world/terrain';
/// ```
use gold_inside_out::world::{level::Level, terrain::Terrain};

/// What:
///     `WHATS` lists the twelve numbers of a `Style` in field order:
///     `from`,
///     `hold`,
///     `slow`,
///     `trust`,
///     `over`,
///     `keep`,
///     `hunt`,
///     `fear`,
///     `home`,
///     `patience`,
///     `gear` and `tanks`.
///     Each row holds the name,
///     the step of one unit of change,
///     the lowest allowed value and the highest allowed value.
///     `from` and `hold` are distances in game units,
///     `slow` is a speed in units per second,
///     `patience` is seconds,
///     and the rest are shares or relative weights.
/// Why:
///     The search changes each number by a random amount times its step and keeps it between its limits,
///     and prints the names beside the chosen values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHATS: readonly [name: string, step: number, lo: number, hi: number][] = [
///   ['from', 15, 20, 230], ['hold', 12, 2, 130], /* ... */
/// ];
/// ```
const WHATS: [(&str, f32, f32, f32); 12] = [("from", 15.0, 20.0, 230.0), ("hold", 12.0, 2.0, 130.0), ("slow", 8.0, 0.0, 50.0), ("trust", 0.2, 0.2, 2.0), ("over", 0.3, 0.3, 4.0), ("keep", 0.8, 0.0, 8.0), ("hunt", 0.4, 0.2, 6.0), ("fear", 0.25, 0.3, 3.0), ("home", 0.25, 0.0, 2.0), ("patience", 1.2, 1.5, 12.0), ("gear", 0.3, 0.4, 3.0), ("tanks", 0.3, 0.2, 3.0)];

/// What:
///     `main` is where the program starts.
///     It reads the kind of plane from the first argument and optional `rounds`,
///     `tries` and `seed` numbers,
///     builds the three squads,
///     and starts from the kind's style in `STYLES`.
///     In each round it makes up to `tries` styles by changing copies of the best ones,
///     plays 9 games with every style,
///     then 21 with the better share,
///     then 60 with the best fraction,
///     keeps them sorted by `average`,
///     prints the round and shrinks the change by 0.75.
/// Why:
///     Each round searches near the best styles found so far,
///     and playing more games only for the better styles saves time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const kind = KINDS.find(k => k.name().toLowerCase() === args[0].toLowerCase());
///   const squads = [Squad.read(`${kind}/${'-'}`), Squad.read(`${kind}/${'-'}`), Squad.read(`${kind}/${mate}`)];
///   for (let round = 0; round < rounds; round++) { /* try, play, sort, print */ }
/// }
/// ```
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |w: &str, d: f32| return args.iter().find_map(|a| return a.strip_prefix(w)?.parse::<f32>().ok()).unwrap_or(d);
    let named = |n: &str| return KINDS.into_iter().find(|k| return k.name().eq_ignore_ascii_case(n));
    let k = named(&args[0]).expect("a kind");
    let (rounds, tries) = (num("rounds=", 3.0) as usize, num("tries=", 24.0) as usize);
    let mut seed = num("seed=", 1.0) as u64 * 7919;
    let mut dice = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        return ((seed >> 33) as f64 / (1u64 << 31) as f64) as f32
    };
    let land = Terrain::grow(&Level::stage_one());
    let mate = if k == Kind::Kestrel { Kind::Tempest } else { Kind::Kestrel };
    let squads: Vec<Squad> = ["-", "-", mate.name()].iter().map(|m| return Squad::read(&format!("{}/{m}", k.name())).unwrap()).collect();
    let read = |s: &Style| return [s.from, s.hold, s.slow, s.trust, s.over, s.keep, s.hunt, s.fear, s.home, s.patience, s.gear, s.tanks];
    let make = |v: [f32; 12]| return Style { from: v[0], hold: v[1], slow: v[2], trust: v[3], over: v[4], keep: v[5], hunt: v[6], fear: v[7], home: v[8], patience: v[9], gear: v[10], tanks: v[11] };
    // The best so far, with all their games.
    let mut best: Vec<([f32; 12], Vec<f32>)> = vec![(read(&STYLES[k.number()]), Vec::new())];
    let mut wide = 1.0;
    for round in 0..rounds {
        let mut list = best.clone();
        while list.len() < tries {
            let mut v = best[(dice() * best.len() as f32) as usize % best.len()].0;
            for (x, (_, step, lo, hi)) in v.iter_mut().zip(WHATS) {
                if dice() < 0.4 {
                    let g = (0..6).map(|_| return dice()).sum::<f32>() - 3.0;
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
            list.sort_by(|a, b| return average(&b.1).total_cmp(&average(&a.1)));
        }
        println!("{} round {round}", k.name());
        for (v, s) in &list {
            println!("  {:.3} in {}: {}", average(s), s.len(), WHATS.iter().zip(v).map(|(w, x)| format!("{} {:.2}", w.0, x)).collect::<Vec<_>>().join(", "));
        }
        best = list;
        wide *= 0.75;
    }
}

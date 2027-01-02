//! Plays many whole games without a window,
//! on all cores,
//! and says how each squadron did.
//! `trials [games=40] [late=0] [up=n] [gold=n] [lines] squadron ...` where a squadron is the first plane and those
//! bought later:
//! `kestrel/tempest/falcon`,
//! `kestrel` with the usual fleet,
//! `kestrel/-` with no other plane,
//! or `kestrel/?` with the others in another order each game.
//! `late=600` starts every game ten seconds later,
//! `up=1` with every upgrade one step up.
//!
//! What:
//!     A program that plays many whole games without a window on all processor cores
//!     and prints one report for each squadron:
//!     games won,
//!     score,
//!     time,
//!     planes lost,
//!     buildings wrecked,
//!     gold spent and earned,
//!     harm by source and what each plane kind did in the air.
//! Why:
//!     Which plane is strong and which pair works well is measured by playing whole games,
//!     and the balance figures in the README come from this program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node trials.ts [games=40] [late=0] [up=n] [gold=n] [lines] squadron...
//! // plays many games in parallel and prints a report for each squadron
//! ```

/// What:
///     `gold_inside_out::game::pilot` is the module that says how the computer flies a plane.
///     Its `Style` type holds the twelve numbers of one kind's flying style,
///     and its `Styles` type holds one style for each kind.
///     `planes::KINDS` is the list of the eight plane kinds.
/// Why:
///     `main` builds a `Styles` from the defaults and changes one field of one kind,
///     and `report` loops over `KINDS` for its per-kind lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pilot } from '../game/pilot';
/// import { KINDS } from '../game/planes';
/// ```
use gold_inside_out::game::{pilot, planes::KINDS};
/// What:
///     `gold_inside_out::trial` is the module that plays whole games without a window.
///     `Did` is what one kind of plane did in a game,
///     `Game` is the result of one whole game,
///     `SOURCES` names the ten sources of harm to your planes in the order of `Game::harm`,
///     `Squad` describes the first plane and those bought later,
///     `kind` turns a name into a plane kind,
///     and `play` plays one game and returns its `Game`.
/// Why:
///     `main` makes squads from the command line and plays games,
///     and `report` prints the fields of `Game` and `Did` with the names of `SOURCES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Did, Game, SOURCES, Squad, kind, play } from '../trial';
/// ```
use gold_inside_out::trial::{Did, Game, SOURCES, Squad, kind, play};
/// What:
///     `gold_inside_out::world` holds the valley.
///     `Level` describes the one stage and `Terrain` is that stage grown into a height map.
/// Why:
///     `main` grows the stage once and every game plays on the same grown land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Level } from '../world/level';
/// import { Terrain } from '../world/terrain';
/// ```
use gold_inside_out::world::{level::Level, terrain::Terrain};
/// What:
///     Three things from Rust's standard thread support:
///     `Mutex` is a lock around one value that threads take turns to read and write,
///     `AtomicUsize` is an unsigned integer that threads may change safely,
///     and `Ordering` says which promises around an atomic operation the machine must keep,
///     here `Relaxed` for a lone counter.
/// Why:
///     The worker threads take their next game number from one atomic counter,
///     and each squad's finished games wait in a list behind a `Mutex` until all of them are in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS workers: SharedArrayBuffer with Atomics for the counter and postMessage for the results.
/// ```
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

/// What:
///     `WHATS` names the twelve numbers of a `pilot::Style` in field order:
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
/// Why:
///     `set` looks up the index of a name in this list to pick the matching field of a style.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHATS = [
///   'from', 'hold', 'slow', 'trust', 'over', 'keep', 'hunt', 'fear', 'home', 'patience', 'gear', 'tanks',
/// ] as const;
/// ```
const WHATS: [&str; 12] = ["from", "hold", "slow", "trust", "over", "keep", "hunt", "fear", "home", "patience", "gear", "tanks"];
/// What:
///     `set` writes the number `v` into the field of the flying style `s` whose name `what` is,
///     and stops the program with a message when no field has that name.
/// Why:
///     An argument like `tempest.hold=30` changes one number of one kind's style without a rebuild,
///     so a person can try out another way of flying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function set(s: pilot.Style, what: string, v: number): void {
///   const i = WHATS.indexOf(what);
///   if (i < 0) throw new Error(`no ${what} in a style`);
///   s[STYLE_FIELDS[i]] = v;
/// }
/// ```
fn set(s: &mut pilot::Style, what: &str, v: f32) {
    let i = WHATS.iter().position(|w| return *w == what).unwrap_or_else(|| panic!("no {what} in a style"));
    *[&mut s.from, &mut s.hold, &mut s.slow, &mut s.trust, &mut s.over, &mut s.keep, &mut s.hunt, &mut s.fear, &mut s.home, &mut s.patience, &mut s.gear, &mut s.tanks][i] = v;
}

/// What:
///     `main` is where the program starts.
///     It reads the optional numbers `games`,
///     `late`,
///     `up`,
///     `gold` and `cores`,
///     the `lines` flag and each squadron name from the arguments,
///     and changes the styles named by `kind.what=number`.
///     It grows the stage once and starts one thread for each core;
///     each thread takes game numbers from one counter,
///     plays the game with that number shifted a little later each time,
///     stores the result,
///     and when a squadron has all its games it reports them.
/// Why:
///     Hundreds of whole games are quick when they run on all cores at once,
///     and starting each game a little later makes every game different.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const land = Terrain.grow(Level.stageOne());
///   const done = squads.map(() => []);
///   for (let core = 0; core < cores; core++) {
///     while (true) {
///       const i = next.fetchAdd(1);
///       if (i >= n * squads.length) break;
///       const g = play(land, squads[i / n], styles, late + (i % n) * 7, up, gold);
///       done[i / n].push([i % n, g]);
///     }
///   }
/// }
/// ```
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |w: &str, d: f32| return args.iter().find_map(|a| return a.strip_prefix(w)?.parse::<f32>().ok()).unwrap_or(d);
    let (n, late, up, gold) = (num("games=", 40.0) as usize, num("late=", 0.0), num("up=", 0.0) as usize, num("gold=", 0.0) as u32);
    let lines = args.iter().any(|a| return a == "lines");
    let squads: Vec<Squad> = args.iter().filter(|a| return !a.contains('.')).filter_map(|a| return Squad::read(a)).collect();
    // `tempest.hold=30` tries another way to fly one.
    let mut styles = pilot::Styles::default();
    for (kind_name, rest) in args.iter().filter_map(|a| return a.split_once('.')).filter_map(|(k, r)| return kind(k).map(|plane_kind| return (plane_kind, r))) {
        let (what, v) = rest.split_once('=').expect("kind.what=number");
        set(&mut styles.0[kind_name.number()], what, v.parse().expect("a number"));
    }
    let land = Terrain::grow(&Level::stage_one());
    let next = AtomicUsize::new(0);
    let done: Vec<Mutex<Vec<(usize, Game)>>> = squads.iter().map(|_| return Mutex::new(Vec::new())).collect();
    let cores = num("cores=", std::thread::available_parallelism().map_or(4, |x| return x.get()) as f32) as usize;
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
                    let mut list = done[s].lock().expect("a finished game never panics while holding the list");
                    list.push((k, g));
                    if list.len() == n {
                        list.sort_by_key(|x| return x.0);
                        report(&squads[s], &list, lines, late);
                    }
                }
            });
        }
    });
    eprintln!("{:.0} s", t0.elapsed().as_secs_f32());
}

/// What:
///     `report` prints the result of one squadron's games.
///     It takes the `Squad`,
///     the list of its `Game` results with the game number,
///     whether `lines` asks for one line per game,
///     and the `late` number of steps.
///     It prints the mean score,
///     time,
///     losses,
///     wrecks,
///     gold and harm by source,
///     the share of games won when each other kind is bought first or second,
///     and one line for each game when `lines` is set.
/// Why:
///     The printed numbers are how the planes and pairs are compared after a change to their values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(s: Squad, list: [number, Game][], lines: boolean, late: number): void {
///   console.log(`${s.name} won ${won.length}/${list.length} | score ...`);
/// }
/// ```
fn report(s: &Squad, list: &[(usize, Game)], lines: bool, late: f32) {
    let n = list.len() as f32;
    let mean = |f: &dyn Fn(&Game) -> f32| return list.iter().map(|x| return f(&x.1)).sum::<f32>() / n;
    let won: Vec<&Game> = list.iter().map(|x| return &x.1).filter(|g| return g.won).collect();
    let of_won = |f: &dyn Fn(&Game) -> f32| if won.is_empty() { return 0.0 } else { return won.iter().map(|g| return f(g)).sum::<f32>() / won.len() as f32 };
    let mut out = format!(
        "{:<28} won {:>3}/{:<3} | score {:.3} | time {:>4.0} s | lost {:.2} (won games {:.2}) | wrecked {:>4.1} | gold: loads {:>4.0} planes {:>4.0} gear {:>4.0} left {:>4.0}\n",
        s.name, won.len(), list.len(), mean(&|g| return g.score()), of_won(&|g| return g.time), mean(&|g| return g.lost as f32), of_won(&|g| return g.lost as f32), mean(&|g| return g.wrecked as f32), mean(&|g| return g.loads as f32), mean(&|g| return g.planes as f32), mean(&|g| return g.gear as f32), mean(&|g| return g.left as f32)
    );
    out += &format!("    earned {:.0} | harm a game: {}\n", mean(&|g| return g.earned as f32), SOURCES.iter().enumerate().map(|(i, name)| format!("{name} {:.0}", mean(&|g| return g.harm[i]))).collect::<Vec<_>>().join(", "));
    for k in KINDS {
        let sum = |f: &dyn Fn(&Did) -> f32| return list.iter().map(|x| return f(&x.1.did[k.number()])).sum::<f32>();
        let air = sum(&|d| return d.air);
        if air > 0.0 {
            let lost = sum(&|d| return d.lost as f32);
            out += &format!(
                "    {:<10} air {:>5.0} s | a life {:>4.0} s | in a minute: {:.2} buildings {:.2} machines, harm walls {:>5.0} foes {:>5.0}, hurt {:>4.0} | bought {:.2} | still {:.0}% back {:.0}% dry {:.1}% | fuel {:.0} a game, {:.2} a second\n",
                k.name(), air / n, air / lost.max(1.0), sum(&|d| return d.buildings as f32) / air * 60.0, sum(&|d| return d.machines as f32) / air * 60.0, sum(&|d| return d.walls) / air * 60.0, sum(&|d| return d.foes) / air * 60.0, sum(&|d| return d.hurt) / air * 60.0, sum(&|d| return d.bought as f32) / n,
                sum(&|d| return d.still) / air * 100.0, sum(&|d| return d.back) / air * 100.0, sum(&|d| return d.dry) / air * 100.0, sum(&|d| return d.burnt) / n, sum(&|d| return d.burnt) / air
            );
        }
    }
    if s.mixed {
        // Which plane does best when it is one of the first two that are bought?
        for k in KINDS.into_iter().filter(|k| return *k != s.first) {
            let with: Vec<f32> = list.iter().filter(|x| return s.buys((late + x.0 as f32 * 7.0) as u32)[..2].contains(&k)).map(|x| return x.1.won as u8 as f32).collect();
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

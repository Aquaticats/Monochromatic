//! Whole games without a window,
//! many at once:
//! for measuring how strong the planes are and how well they are flown.
//!
//! What:
//!     A headless driver that plays complete games with the real rules and the computer pilot,
//!     and records what each plane kind did.
//! Why:
//!     Balance tests and tuning tools need many full games without waiting for a window,
//!     and the same code gives every tool the same measurements.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function play(land: Terrain, squad: Squad, styles: Styles, late: number, up: number, gold: number): Game;
//! function many(jobs: Job[], up: number): Game[];
//! ```
/// What:
///     `bevy::prelude::*` brings Bevy's most used names into scope:
///     `App`,
///     `MinimalPlugins`,
///     `Resource` and `Component`,
///     `MessageReader` and `MessageWriter`,
///     `Query` and the maths types.
/// Why:
///     `play` builds a Bevy app and steps it without a window,
///     so it needs the app builder,
///     the plugin trait and the world queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Query, Entity, Vec3 } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `StatesPlugin` is the Bevy plugin that adds state machinery:
///     the `State<Mode>` resource,
///     the `NextState<Mode>` queue and the transition schedule.
/// Why:
///     `play` builds the app from `MinimalPlugins` rather than `DefaultPlugins`,
///     and the rules still need the `Mode` state to move from title to flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// app.addPlugin(StatesPlugin);
/// ```
use bevy::state::app::StatesPlugin;
/// What:
///     `TimeUpdateStrategy` tells Bevy how to advance time in an app without a window.
///     `FixedTimesteps(1)` makes every `app.update()` advance exactly one fixed step,
///     of one sixtieth of a second.
/// Why:
///     The rules run on fixed steps,
///     and a headless game that ran on real time would take minutes instead of seconds to simulate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// app.insertResource(new TimeUpdateStrategy('FixedTimesteps', 1));
/// ```
use bevy::time::TimeUpdateStrategy;
/// What:
///     One grouped import brings the game's public names here:
///     every public name of `crate::game::bot`,
///     the `Style` struct and `Styles` resource from `crate::game::pilot`,
///     every public name of `crate::game::planes`,
///     including `Kind`,
///     `KINDS` and `MOST_KINDS`,
///     and every public name of `crate::game` itself,
///     including `Upgrades`,
///     `Wallet`,
///     `Tally`,
///     `Goals`,
///     `Hangar`,
///     `Hit` and `Mode`.
/// Why:
///     `play` needs the bot,
///     the plane kinds,
///     the resources it inserts and the messages it reads,
///     and this keeps the long list short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from '../game/bot';
/// import { Style, Styles } from '../game/pilot';
/// import * as planes from '../game/planes';
/// import * as game from '../game';
/// ```
use crate::game::{bot::*, pilot::{Style, Styles}, planes::*, *};
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds every number worth changing and each enemy's stats.
/// Why:
///     `source` compares shot damage with the stats of `CRYSTAL`,
///     `TANK`,
///     `PRISM` and the other enemies,
///     and the flight stats compare speed with `WINGS_FROM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `Terrain` is the resource holding the valley:
///     its height map,
///     colours and building sites.
/// Why:
///     `play` clones it for the game,
///     marks the copy as unseen so drawing colours are skipped,
///     and `many` shares one terrain between all threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     Three thread-sharing primitives from the standard library:
///     `AtomicUsize` is an unsigned integer that several threads can increment safely,
///     `Mutex<T>` is a lock that lets only one thread read or write the `T` inside at a time,
///     and `Ordering` chooses the memory visibility rules for an atomic operation,
///     here `Relaxed` because the counter only hands out job numbers.
/// Why:
///     `many` runs games on every processor core at once,
///     and needs one shared job index and one shared list of finished results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = new Atomics.AtomicNumber();
/// const done = new Mutex<Array<[number, Game]>>();
/// ```
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

/// The plane that a game starts with,
/// and those that the computer buys,
/// in that order.
#[derive(Clone, Debug)]
pub struct Squad {
    /// The text that the squadron was written as,
    /// such as `kestrel/tempest/falcon`.
    pub name: String,
    /// The kind of plane that each game starts in.
    pub first: Kind,
    /// The kinds listed for purchase after the first,
    /// in the order they were written.
    pub fleet: Vec<Kind>,
    /// The computer picks what to buy.
    pub own: bool,
    /// Shuffle the fleet:
    /// every game buys in an order of its own.
    pub mixed: bool,
}
/// What:
///     `kind` finds the plane kind whose name matches `n`,
///     ignoring ASCII letter case.
///     It returns `Option<Kind>`:
///     Rust's optional value,
///     either `Some(kind)` when a name matches or `None` when none does,
///     like a TypeScript `Kind | undefined`.
/// Why:
///     `Squad::read` turns names typed on a command line into kinds,
///     and an unknown name must make the whole squadron invalid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kind(n: string): Kind | undefined {
///   return KINDS.find((k) => k.name().toLowerCase() === n.toLowerCase());
/// }
/// ```
pub fn kind(n: &str) -> Option<Kind> {
    return KINDS.into_iter().find(|k| return k.name().eq_ignore_ascii_case(n))
}
/// What:
///     `impl Squad` is an inherent implementation block:
///     Rust puts a type's methods inside `impl Type { ... }`,
///     like methods of a TypeScript class.
/// Why:
///     It groups the three methods that parse a squadron text,
///     choose its computer pilot and list the planes each game buys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Squad {
///   static read(s: string): Squad | null;
///   bot(n: number): Bot;
///   buys(n: number): Kind[];
/// }
/// ```
impl Squad {
    /// `kestrel/tempest/cinder` starts in a Kestrel and buys those two.
    /// `kestrel` buys what goes best with it,
    /// `kestrel/-` nothing,
    /// and `kestrel/?` all others in another order each game.
    /// `kestrel/tempest/?` buys the Tempest first.
    pub fn read(s: &str) -> Option<Squad> {
        let mut p = s.split('/');
        let first = kind(p.next()?)?;
        let (mut fleet, mut mixed) = (Vec::new(), false);
        let rest: Vec<&str> = p.collect();
        for part in &rest {
            match *part {
                "-" => {}
                "?" => mixed = true,
                name => fleet.push(kind(name)?),
            }
        }
        return Some(Squad { name: s.into(), first, fleet, own: rest.is_empty(), mixed })
    }
    /// Who flies game number `n`,
    /// and buys planes for it.
    pub fn bot(&self, n: u32) -> Bot {
        if self.own { return Bot::new() } else { return Bot::with(&self.buys(n)) }
    }
    /// What game number `n` buys.
    pub fn buys(&self, n: u32) -> Vec<Kind> {
        let mut v = self.fleet.clone();
        if self.mixed {
            let mut rest: Vec<Kind> = KINDS.into_iter().filter(|&k| return k != self.first && !v.contains(&k)).collect();
            let mut dice = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(n as u64 + 1);
            while !rest.is_empty() {
                dice = dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                v.push(rest.swap_remove((dice >> 33) as usize % rest.len()));
            }
        }
        return v
    }
}
/// What planes of one kind did in a game.
#[derive(Clone, Copy, Default, Debug)]
pub struct Did {
    /// Seconds that planes of this kind spent flying.
    pub air: f32,
    /// Number of planes of this kind that were lost.
    pub lost: u32,
    /// Buildings wrecked by planes of this kind.
    pub buildings: u32,
    /// Enemy machines destroyed by planes of this kind.
    pub machines: u32,
    /// Damage that planes of this kind took.
    pub hurt: f32,
    /// Number of planes of this kind bought from the shop.
    pub bought: u32,
    /// Harm done to buildings and sites.
    pub walls: f32,
    /// Harm done to enemy machines.
    pub foes: f32,
    /// Seconds in the air too slow for its wings to carry anything.
    pub still: f32,
    /// Seconds of them flying tail first.
    pub back: f32,
    /// Fuel burnt,
    /// leaks and flames included.
    pub burnt: f32,
    /// Seconds in the air with a dry tank.
    pub dry: f32,
}
/// What:
///     `Game` is the record of one whole game:
///     whether it was won,
///     how long it took,
///     how many planes were lost and buildings wrecked,
///     what gold was spent and earned,
///     what each plane kind did,
///     harm by source and a short log.
/// Why:
///     The balance tests and tuning tools compare squadrons and plane kinds by these fields,
///     and `score` and `done` turn them into single numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Game = {
///   won: boolean; time: number; lost: number; wrecked: number;
///   loads: number; planes: number; gear: number; left: number; last: string;
///   did: Did[]; harm: number[]; earned: number; log: string;
/// };
/// ```
#[derive(Clone, Debug)]
pub struct Game {
    /// Whether the game ended in a win rather than a loss or the time limit.
    pub won: bool,
    /// Seconds the game lasted.
    pub time: f32,
    /// Number of your planes that were lost.
    pub lost: u32,
    /// Number of buildings wrecked.
    pub wrecked: u32,
    /// Gold spent on loads and repairs.
    pub loads: u32,
    /// Gold spent on planes.
    pub planes: u32,
    /// Gold spent on gear and weapon upgrades.
    pub gear: u32,
    /// Gold left when the game ended.
    pub left: u32,
    /// The word for the cause of the last plane lost,
    /// or empty when no plane was lost.
    pub last: String,
    /// What each plane kind did,
    /// by `Kind::number`.
    /// It is a fixed array of eight records,
    /// a sibling of the growable `Vec` and of a borrowed slice.
    pub did: [Did; 8],
    /// Harm that your planes took,
    /// by who did it (see `SOURCES`).
    pub harm: [f32; SOURCES.len()],
    /// Gold earned.
    pub earned: u32,
    /// Extra text about losses,
    /// purchases and upgrades,
    /// written for the `lines` report.
    pub log: String,
}
/// What:
///     `SOURCES` names the entries of `Game::harm` in order:
///     crystal,
///     tank,
///     prism,
///     seeker,
///     the group called `8` (wraith,
///     scarab,
///     boat and Tempest),
///     golem,
///     mine,
///     crash,
///     copies and fire or skid.
///     The fourth entry starts with `8` because those four sources all deal 8 damage,
///     and `source` tells them apart by that damage alone.
/// Why:
///     The trials report prints each source's name beside the harm counted for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCES = ['crystal', 'tank', 'prism', 'seeker', '8 (wraith, scarab, boat, Tempest)', 'golem', 'mine', 'crash', 'copies', 'fire, skid'];
/// ```
pub const SOURCES: [&str; 10] = ["crystal", "tank", "prism", "seeker", "8 (wraith, scarab, boat, Tempest)", "golem", "mine", "crash", "copies", "fire, skid"];
/// Whose shot it was,
/// by what it does to a hull.
fn source(dealt: f32, cause: Cause) -> usize {
    match dealt {
        damage if damage.is_infinite() => return 7,
        _ if matches!(cause, Cause::Fire | Cause::Skid) => return 9,
        damage if damage == t::CRYSTAL.shot_damage => return 0,
        damage if damage == t::TANK.shot_damage => return 1,
        damage if damage == t::PRISM.shot_damage => return 2,
        damage if damage == t::SEEKER.shot_damage => return 3,
        damage if damage == t::WRAITH.shot_damage => return 4,
        damage if [t::RIVAL_CINDER, t::RIVAL_SCYTHE, t::RIVAL_BROADSIDE, t::RIVAL_FALCON].iter().any(|r| return (damage - r.shot_damage).abs() < 0.3) => return 8,
        damage if damage <= t::GOLEM.shot_damage => return 5,
        _ => return 6,
    }
}

/// What:
///     `play` runs one whole game without a window and returns its `Game` record.
///     It builds a minimal Bevy app with the rules and bot plugins,
///     sets `TimeUpdateStrategy::FixedTimesteps(1)` so one `app.update()` is one step,
///     inserts a copy of `land` marked `unseen`,
///     a `Bot` for `squad`,
///     the `styles` for each plane kind,
///     starting `Upgrades` raised to `up` steps,
///     and `gold` in the wallet.
///     Then it starts in `squad.first` and loops:
///     it reads the `Tally` and `Goals`,
///     attributes changes to the plane kinds from the step before,
///     reads `Hit` messages for harm and for damage to walls and enemies,
///     counts losses,
///     gear and planes bought in the shop,
///     seconds in the air,
///     still and tail-first time,
///     dry-tank time and fuel burnt,
///     and returns on a win,
///     a loss or after 900 seconds.
///     `late` is the number of steps the computer waits before taking off,
///     and it is also passed as the game number to `Squad::bot`,
///     which picks the shuffled fleet order for a mixed squadron.
/// Why:
///     The balance tests and tuning tools need many whole games quickly and repeatably,
///     and a window or real-time clock would make them slow and less comparable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function play(land: Terrain, s: Squad, styles: Styles, late: number, up: number, gold: number): Game {
///   const app = new App(MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin);
///   app.insertResource({ ...land, unseen: true });
///   const bot = s.bot(Math.trunc(late)); bot.late = late / 60; bot.pause = 1;
///   // start in s.first with upgrades and gold; loop update; return Game on Won or Lost or 900 s.
/// }
/// ```
pub fn play(land: &Terrain, s: &Squad, styles: &Styles, late: f32, up: usize, gold: u32) -> Game {
    let mut app = App::new();
    let mut land_copy = land.clone();
    land_copy.unseen = true;
    app.insert_resource(land_copy).add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    let mut bot = s.bot(late as u32);
    (bot.late, bot.pause) = (late / 60.0, 1);
    app.insert_resource(bot).insert_resource(styles.clone());
    one_thread(&mut app);
    app.update();
    app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    app.update();
    let world = app.world_mut();
    if up > 0 {
        let mut u = world.resource_mut::<Upgrades>();
        *u = Upgrades { planes: u.planes, arms: [[up.min(3); 3]; MOST_KINDS], bombs: up.min(2), hull: up.min(3), wings: up.min(2), stores: up.min(2) };
    }
    world.resource_mut::<Wallet>().gold = gold;
    start_in(world, s.first);
    let mut ups = *world.resource::<Upgrades>();
    let mut did = [Did::default(); 8];
    let mut was = Tally::default();
    let (mut planes, mut gear, mut lost) = (0, 0, 0);
    let mut log = String::new();
    let mut hangar = 0usize;
    let mut said = ups;
    let mut ear = app.world().resource::<Messages<Hit>>().get_cursor();
    let mut kinds = [None::<Kind>; 2];
    let mut tanks = [None::<f32>; 2];
    let mut harm = [0.0; SOURCES.len()];
    loop {
        app.update();
        let w = app.world_mut();
        w.resource_mut::<Messages<Fx>>().clear();
        let mode = *w.resource::<State<Mode>>().get();
        let now = *w.resource::<Tally>();
        let g = *w.resource::<Goals>();
        // Who did it: the kinds of both planes before this step.
        for (chosen, a, b) in [(kinds[0], now.lead, was.lead), (kinds[1], now.wing, was.wing)] {
            let Some(kind) = chosen else { continue };
            let d = &mut did[kind.number()];
            d.buildings += a.buildings - b.buildings;
            d.machines += a.machines - b.machines;
            d.hurt += a.hurt - b.hurt;
        }
        for h in ear.read(w.resource::<Messages<Hit>>()) {
            if let Hit::Plane { amount, cause, .. } = *h {
                let k = source(amount, cause);
                harm[k] += if amount.is_infinite() { 1.0 } else { amount };
            }
            let (lead, walls, foes) = match *h {
                Hit::Foe { amount, lead, .. } => (lead, 0.0, amount),
                Hit::Site { amount, lead, .. } => (lead, amount, 0.0),
                Hit::Scorch { what: blaze::Lit::Site(_), amount, lead } => (lead, amount, 0.0),
                Hit::Scorch { what: blaze::Lit::Foe(_), amount, lead } => (lead, 0.0, amount),
                Hit::Blast { amount, lead, .. } => (lead, amount, 0.0),
                _ => continue,
            };
            if let Some(k) = kinds[if lead { 0 } else { 1 }] {
                did[k.number()].walls += walls;
                did[k.number()].foes += foes;
            }
        }
        was = now;
        if g.planes_lost > lost {
            lost = g.planes_lost;
            let (k, why) = g.last.unwrap();
            did[k.number()].lost += 1;
            /// What:
            ///     `use std::fmt::Write;` brings the `Write` trait into this block's scope.
            ///     `Write` supplies the `write!` target behaviour that appends text,
            ///     which a `String` implements.
            /// Why:
            ///     `write!(log, ...)` below appends one loss note to the `log` string,
            ///     and the trait must be in scope for the macro to find its method.
            ///
            /// In TS you'd write (pseudocode):
            /// ```ts
            /// // log += ` ${k.name()}:${why}@${g.seconds.toFixed(0)}s/y${at.toFixed(0)}/w${g.wrecked}`;
            /// ```
            use std::fmt::Write;
            let at = w.resource::<Scroll>().y;
            let _ = write!(log, " {}:{why:?}@{:.0}s/y{at:.0}/w{}", k.name(), g.seconds, g.wrecked);
        }
        if mode == Mode::Fly {
            kinds = [None; 2];
            let mut now_in = [None; 2];
            for p in w.query::<&Plane>().iter(w).filter(|p| return p.flying()) {
                kinds[if p.lead { 0 } else { 1 }] = Some(p.kind);
                let d = &mut did[p.kind.number()];
                let v = p.air.vel.y;
                for (sum, yes) in [(&mut d.air, true), (&mut d.still, v < t::WINGS_FROM), (&mut d.back, v < -1.0), (&mut d.dry, p.fuel <= 0.0)] {
                    *sum += yes as u32 as f32 / 60.0;
                }
                // Only what is less than a moment ago: after a swap or a visit to a pad it is another tank.
                let k = if p.lead { 0 } else { 1 };
                d.burnt += tanks[k].map_or(0.0, |before| return before - p.fuel).clamp(0.0, 0.5);
                now_in[k] = Some(p.fuel);
            }
            tanks = now_in;
            hangar = w.resource::<Hangar>().0.len();
        } else if mode == Mode::Shop {
            // What was bought since the last step.
            let new = *w.resource::<Upgrades>();
            let o = shop::Offer::Hull;
            if new.hull > ups.hull {
                gear += shop::price_of(&ups, o).unwrap();
            }
            for (offer, n, b) in [(shop::Offer::Bombs, new.bombs, ups.bombs), (shop::Offer::Wings, new.wings, ups.wings), (shop::Offer::Stores, new.stores, ups.stores)] {
                if n > b {
                    gear += shop::price_of(&ups, offer).unwrap();
                }
            }
            for k in KINDS {
                for i in 0..3 {
                    if new.of(k)[i] > ups.of(k)[i] {
                        gear += shop::price_of(&ups, shop::Offer::Arm(k, i as u8)).unwrap();
                    }
                }
            }
            ups = new;
            let list = &w.resource::<Hangar>().0;
            if list.len() > hangar {
                for p in &list[hangar..] {
                    planes += p.kind.craft().price;
                    did[p.kind.number()].bought += 1;
                }
            }
            hangar = list.len();
            if ups != said {
                /// What:
                ///     The same `Write` trait is imported again here
                ///     because this `use` sits in another block of the loop.
                /// Why:
                ///     The `write!` call below appends the upgrade and gold report to `log`,
                ///     and a `use` in one block does not reach another block.
                ///
                /// In TS you'd write (pseudocode):
                /// ```ts
                /// // log += ` [${g.seconds.toFixed(0)}s w${g.wrecked} ... ${gold} left]`;
                /// ```
                use std::fmt::Write;
                let goals = w.resource::<Goals>();
                let _ = write!(log, " [{:.0}s w{} H{}B{}W{}S{} {} left {}]", goals.seconds, goals.wrecked, ups.hull, ups.bombs, ups.wings, ups.stores, KINDS.iter().filter(|k| return ups.has(**k)).map(|&k| format!("{}{:?}", &k.name()[..2], ups.of(k))).collect::<Vec<_>>().join(" "), w.resource::<Wallet>().gold);
                said = ups;
            }
        }
        if matches!(mode, Mode::Won | Mode::Lost) || g.seconds > 900.0 {
            let wallet = *w.resource::<Wallet>();
            return Game { won: mode == Mode::Won, time: g.seconds, lost: g.planes_lost, wrecked: g.wrecked, loads: (gold + wallet.earned).saturating_sub(wallet.gold + planes + gear), planes, gear, left: wallet.gold, last: g.last.map_or(String::new(), |l| format!("{:?}", l.1)), did, harm, earned: wallet.earned, log };
        }
    }
}

/// What:
///     `impl Game` is an inherent implementation block:
///     Rust puts a type's methods inside `impl Type { ... }`,
///     like methods of a TypeScript class.
/// Why:
///     `done` and `score` turn a game's record into one number for comparing squadrons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Game {
///   done(): number;
///   score(): number;
/// }
/// ```
impl Game {
    /// How much a squadron did before its last plane fell:
    /// buildings wrecked,
    /// as a share of what a win takes,
    /// and something on top for a win.
    /// Finer than `score` for planes that fly alone and seldom win.
    pub fn done(&self) -> f32 {
        return self.wrecked as f32 / 18.0 + if self.won { 0.35 + 0.15 * (1.0 - self.time / 300.0).clamp(-1.0, 1.0) } else { 0.0 }
    }
    /// One number for how it went:
    /// 1 for a win and a little more for a quick one that lost few planes,
    /// and less than half for a loss,
    /// by how much was in ruins.
    pub fn score(&self) -> f32 {
        if self.won { return 1.0 + 0.25 * (1.0 - self.time / 300.0).clamp(-1.0, 1.0) - 0.02 * self.lost as f32 } else { return 0.45 * self.wrecked as f32 / 18.0 }
    }
}
/// What:
///     `average` returns the mean of a slice of `f32` numbers.
///     A slice `&[f32]` is a borrowed view of a run of `f32` values,
///     a sibling of the owned growable `Vec<f32>` and of the fixed array `[f32; N]`.
///     An empty slice gives 0 because the length is clamped to at least one.
/// Why:
///     The balance test averages `Game::done` over a list of games,
///     and lists may be empty while a report is being collected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function average(v: number[]): number {
///   return v.reduce((a, b) => a + b, 0) / Math.max(1, v.length);
/// }
/// ```
pub fn average(v: &[f32]) -> f32 {
    return v.iter().sum::<f32>() / v.len().max(1) as f32
}
/// Play these games on all cores:
/// a number to know it by,
/// the squadron,
/// how each kind is flown,
/// and how much later than usual it starts,
/// in steps.
/// With `up` they begin with every upgrade that many steps up.
pub fn many<T: Sync>(land: &Terrain, jobs: &[(T, Squad, [Style; MOST_KINDS], f32)], up: usize) -> Vec<Game> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Game)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |x| return x.get()) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((_, squad, styles, late)) = jobs.get(i) else { break };
                    let g = play(land, squad, &Styles(*styles), *late, up, 0);
                    done.lock().expect("a finished game is only added while the list is held").push((i, g));
                }
            });
        }
    });
    let mut v = done.into_inner().expect("the finished games are only held to add one");
    v.sort_by_key(|x| return x.0);
    return v.into_iter().map(|x| return x.1).collect()
}

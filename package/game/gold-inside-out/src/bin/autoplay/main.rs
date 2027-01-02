//! Plays the stage without a window,
//! as fast as it can,
//! and prints what happened.
//! `autoplay [one] [frugal] [careless] [quiet] [seconds] [tape file]`:
//! `one` buys no other plane,
//! `frugal`
//! buys no gear and no planes,
//! `careless` never dodges,
//! and the keys pressed can be written to a file that the game plays back.
//!
//! The part under `src/bin/autoplay/`:
//! `watched_copies.rs` holds `Copy` and `watch`,
//! which track how one enemy flyer fared while one of your planes was near.

/// What:
///     `mod watched_copies;` declares the part `src/bin/autoplay/watched_copies.rs`.
/// Why:
///     It holds `Copy`,
///     the record of how one enemy flyer fared,
///     and `watch`,
///     which fills that record from the world each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watchedCopies from './autoplay/watched_copies';
/// ```
mod watched_copies;
/// What:
///     `use watched_copies::{Copy, watch};` brings two names from the part `src/bin/autoplay/watched_copies.rs`:
///     `Copy`,
///     the record of one enemy flyer's time near your planes,
///     and `watch`,
///     the function that updates those records from the world each frame.
/// Why:
///     `main` keeps a `Vec<Copy>`,
///     calls `watch` on every step of a `copies` run,
///     and prints each record with its `line` method at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Copy, watch } from './autoplay/watched_copies';
/// ```
use watched_copies::{Copy, watch};

/// What:
///     `use bevy::prelude::*;` brings the names Bevy expects every program to have in reach:
///     `App` (the program holding the world and its systems),
///     `World` (the store of entities and their components),
///     `Entity` (a small handle to one thing in the world),
///     `Commands`,
///     `Res`,
///     `ResMut` and `Query` (how systems spawn and read),
///     the math types `Vec2`,
///     `Vec3` and `Quat`,
///     and the `MinimalPlugins` set.
///     Bevy is the game engine this game is built on;
///     its siblings in Rust would be a hand-written loop over plain structs or another engine such as macroquad.
/// Why:
///     This program runs the game's own Bevy app without a window,
///     so it builds an `App`,
///     reads resources and queries planes and enemies by component type on every step.
///     The glob import keeps those type names short and matches every other game file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Entity, World, Vec2, Vec3, Quat, Query, Res } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::state::app::StatesPlugin;` brings `StatesPlugin`,
///     the Bevy plugin that adds state handling to an `App`.
///     A state is one value from a fixed set that drives which systems run;
///     here the game's `Mode` state is `Title`,
///     `Fly`,
///     `Won` or `Lost`.
/// Why:
///     `MinimalPlugins` leaves state handling out,
///     and the game's rules switch on `Mode`,
///     so this headless app adds `StatesPlugin` without adding a window or renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StatesPlugin } from 'bevy/state';
/// ```
use bevy::state::app::StatesPlugin;
/// What:
///     `use bevy::time::TimeUpdateStrategy;` brings `TimeUpdateStrategy`,
///     the Bevy resource that says how much game time each `app.update()` adds.
///     Its `FixedTimesteps(1)` variant advances exactly one fixed step per update instead of reading the wall clock;
///     its siblings are `RealTime` and `ManualDuration`.
/// Why:
///     Autoplay runs the game as fast as the processor allows and must see the same game on every run,
///     so each step must count as one fixed step whatever the real time took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimeUpdateStrategy } from 'bevy/time';
/// // app.insertResource(TimeUpdateStrategy.FixedTimesteps(1))
/// ```
use bevy::time::TimeUpdateStrategy;
/// What:
///     `use gold_inside_out::game::{bot::*, planes::*, *};` brings the game's rule module from `src/game/mod.rs`
///     and two of its parts:
///     from the game module the resources and messages `Mode`,
///     `Hit`,
///     `Goals`,
///     `Scroll`,
///     `Wallet`,
///     `Upgrades`,
///     `Clock`,
///     `Tally`,
///     `Pilot`,
///     `RulesPlugin`,
///     `one_thread`,
///     `start_in`,
///     the components `Plane` and `Body`,
///     and the submodules `tape`,
///     `foes`,
///     `works`,
///     `sites`,
///     `weapons`,
///     `wing` and `think`;
///     from `src/game/bot.rs` the computer pilot `Bot`,
///     `BotPlugin`,
///     `Spend` and `KINDS`;
///     and from `src/game/planes.rs` the plane kinds and `KINDS`.
/// Why:
///     Autoplay drives the same rules as the windowed game and prints their state,
///     so it needs both the game types and the bot that flies for you.
///     This file and `src/bin/autoplay/main.rs` are the same module,
///     so the part `watched_copies.rs` reaches these names through `use super::*;`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from 'gold-inside-out/game';
/// import * as bot from 'gold-inside-out/game/bot';
/// import * as planes from 'gold-inside-out/game/planes';
/// ```
use gold_inside_out::game::{bot::*, planes::*, *};

/// What:
///     `main` is the program's entry point.
///     It reads the arguments:
///     `one`,
///     `frugal`,
///     `careless`,
///     `quiet`,
///     `calm`,
///     `copies`,
///     `hits`,
///     `last`,
///     `who`,
///     `rivals`,
///     `why`,
///     `trace`,
///     `play` with a tape file,
///     `first=` with a plane kind,
///     `fleet=` with a list of kinds or `?`,
///     `late` with a number,
///     `see=` with a file,
///     and a bare number of seconds.
///     It builds a headless Bevy `App` with `MinimalPlugins`,
///     `StatesPlugin`,
///     `RulesPlugin` and `BotPlugin`,
///     one fixed step per update,
///     and either the replay `tape::Player` or the `Bot`,
///     then sets the state to `Mode::Fly`,
///     optionally starts in a named plane,
///     and calls `app.update()` in a loop until the stage is won or lost or the seconds run out.
///     Each step it prints the events and statistics the arguments ask for,
///     and at the end prints the result and the tape or `see` film when asked.
/// Why:
///     The program plays the stage without a window,
///     as fast as it can and without human input,
///     so balance changes and regressions can be measured in large numbers on a build machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   // read args, build App with MinimalPlugins + states + game rules + bot,
///   // loop app.update() until won/lost/limit, print the summary.
/// }
/// ```
fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |w: &str| return args.iter().any(|a| return a == w);
    let quiet = has("quiet");
    let limit: f32 = args.iter().find_map(|v| return v.parse().ok()).unwrap_or(1500.0);
    let mut out = args.iter().find(|a| return a.ends_with(".tape")).cloned();
    // `autoplay play my.tape` plays a written game again.
    let tape = has("play").then(|| return out.take().and_then(|f| return std::fs::read_to_string(f).ok()).and_then(|t| return tape::Tape::read(&t)).expect("a tape of this version"));
    // `first=tempest` starts with that plane, `fleet=cinder,falcon` buys those two, in that order.
    let named = |w: &str| return args.iter().find_map(|a| return a.strip_prefix(w)).map(|n| return KINDS.into_iter().find(|k| return k.name().eq_ignore_ascii_case(n)).expect("a kind of plane"));
    let mut bot = match args.iter().find_map(|a| return a.strip_prefix("fleet=")) {
        // `fleet=?` buys what `trials kestrel/?` does in the game with the same `late`.
        Some("?") => Bot::with(&gold_inside_out::trial::Squad::read("kestrel/?").unwrap().buys(args.iter().find_map(|a| return a.strip_prefix("late")?.parse().ok()).unwrap_or(0))),
        Some(l) => Bot::with(&l.split(',').map(|n| return gold_inside_out::trial::kind(n).expect("a kind of plane")).collect::<Vec<_>>()),
        None if has("one") => Bot::with(&[]),
        None => Bot::new(),
    };
    bot.dodge = !has("careless");
    // Another game each time: `late3` waits three steps longer before the first take-off.
    bot.late = args.iter().find_map(|a| return a.strip_prefix("late")?.parse::<f32>().ok()).unwrap_or(0.0) / 60.0;
    if has("frugal") {
        bot.spend = Spend::Loads;
    }
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1)).init_resource::<tape::Recorder>();
    match tape {
        Some(t) => app.insert_resource(tape::Player::new(t)),
        None => app.insert_resource(bot),
    };
    one_thread(&mut app);
    app.update();
    app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    if let Some(k) = named("first=") {
        app.update();
        start_in(app.world_mut(), k);
    }
    let t0 = std::time::Instant::now();
    let mut last = 0u32;
    let mut seen = Mode::Title;
    let mut worst = 0.0f32;
    let mut past = std::collections::VecDeque::new();
    let mut ear = app.world().resource::<Messages<Hit>>().get_cursor();
    let mut sources: Vec<(String, u32, f32)> = Vec::new();
    let mut copies: Vec<Copy> = Vec::new();
    let mut high = [0u32; 6];
    // `see=file` writes down where everything is, four times a second.
    let see = args.iter().find_map(|a| return a.strip_prefix("see=")).map(String::from);
    let mut film_data = see.is_some().then(String::new);
    let result: std::io::Result<()> = loop {
        let t1 = std::time::Instant::now();
        app.update();
        let took = t1.elapsed().as_secs_f32();
        worst = worst.max(took);
        if took > 0.012 && !quiet {
            println!("        a step of {:.0} ms", took * 1000.0);
        }
        let w = app.world_mut();
        if has("calm") {
            // Nobody fights back: how quickly does it get through the buildings?
            for e in w.query_filtered::<Entity, With<foes::Foe>>().iter(w).collect::<Vec<_>>() {
                w.despawn(e);
            }
            w.resource_mut::<works::Works>().list.clear();
        }
        let harm: Vec<(Entity, f32)> = ear.read(w.resource::<Messages<Hit>>()).filter_map(|h| if let Hit::Plane { who, amount, .. } = h { return Some((*who, *amount)) } else { return None }).collect();
        if has("copies") && *w.resource::<State<Mode>>().get() == Mode::Fly {
            watch(w, &mut copies, &harm);
            // How high your planes fly, in tens.
            for (p, b) in w.query::<(&Plane, &Body)>().iter(w) {
                high[(b.pos.z / 10.0).clamp(0.0, 5.0) as usize] += p.flying() as u32;
            }
        }
        for (who, amount) in harm {
            // Whose shot it was, by what it does to a hull.
            let by = match amount {
                a if a == gold_inside_out::tuning::CRYSTAL.shot_damage => "crystal",
                a if a == gold_inside_out::tuning::TANK.shot_damage => "tank",
                a if a == gold_inside_out::tuning::PRISM.shot_damage => "prism",
                a if a == gold_inside_out::tuning::SEEKER.shot_damage => "seeker",
                a if a == gold_inside_out::tuning::WRAITH.shot_damage => "wraith, scarab or boat",
                a if a.is_infinite() => "crash",
                a if a < 1.0 => "skid",
                _ => "shell or mine",
            };
            match sources.iter_mut().find(|s| return s.0 == by) {
                Some(s) => (s.1, s.2) = (s.1 + 1, s.2 + amount),
                None => sources.push((by.into(), 1, amount)),
            }
            if has("hits") && w.get::<Plane>(who).is_some_and(|p| return p.lead) {
                println!("{:6.1}s y {:4.0}  hit for {amount:.0} by {by} at {:.0?}", w.resource::<Goals>().seconds, w.resource::<Scroll>().y, w.get::<Body>(who).map(|b| return b.pos));
            }
        }
        if has("last") {
            // What the plane did in its last second, and what was closest to it.
            let lead = w.query::<(&Plane, &Body)>().iter(w).find(|(p, _)| return p.lead && p.flying()).map(|(p, b)| return (b.pos, p.air.vel, p.hull));
            if let Some((at, v, hull)) = lead {
                let near = w.query::<(&foes::Foe, &Body)>().iter(w).map(|(f, b)| return (b.pos.distance(at), f.kind.name(), b.pos - at, f.vel)).min_by(|a, b| return a.0.total_cmp(&b.0));
                past.push_back(format!("   {:.2}s at {at:.0?} v {v:.0?} hull {hull:.0} near {near:.0?}", w.resource::<Goals>().seconds));
                if past.len() > 90 {
                    past.pop_front();
                }
            } else {
                past.drain(..).step_by(8).for_each(|l| println!("{l}"));
            }
        }
        for f in w.resource_mut::<Messages<Fx>>().drain().collect::<Vec<_>>() {
            let g = *w.resource::<Goals>();
            let y = w.resource::<Scroll>().y;
            if quiet && !matches!(f, Fx::Crash { .. }) {
                continue;
            }
            match f {
                Fx::Low { kind, lead, what } => println!("{:6.1}s y {:4.0}  {kind:?} {} {what:?}", g.seconds, y, if lead { "(yours)" } else { "(by itself)" }),
                Fx::Say(s) => println!("{:6.1}s y {:4.0}  \"{s}\"", g.seconds, y),
                Fx::Crash { at, vel } if has("who") => {
                    let mut near: Vec<(f32, String)> = w.query::<(&foes::Foe, &Body)>().iter(w).map(|(foe, b)| return (b.pos.distance(at), format!("{} number {} hull {:.0} at {:.0?} v {:.0?} mark {} burst {} cool {:.1}", foe.kind.name(), foe.number, foe.hull, b.pos - at, foe.vel, foe.mark, foe.burst, foe.cool))).collect();
                    near.sort_by(|a, b| return a.0.total_cmp(&b.0));
                    println!("LOST {:.1}s {:?} at {at:.0?} v {vel:.0?}; {}", g.seconds, g.last, near.iter().take(2).map(|n| return n.1.clone()).collect::<Vec<_>>().join(" / "));
                }
                Fx::Crash { at, vel } => println!("{:6.1}s y {:4.0}  plane lost at {at:.0?} speed {vel:.0?}, ground {:.0}, {:?}, gold {}, {:?}", g.seconds, y, w.resource::<gold_inside_out::world::terrain::Terrain>().surface(at.truncate()), g.last, w.resource::<Wallet>().gold, w.resource::<Upgrades>()),
                Fx::Collapse { site, .. } => println!("{:6.1}s y {:4.0}  {:?} falls, {}/{}", g.seconds, y, w.resource::<gold_inside_out::world::terrain::Terrain>().sites[site].kind, g.wrecked, g.needed),
                Fx::Capture { site } => println!("{:6.1}s y {:4.0}  pad {site} taken", g.seconds, y),
                _ => {}
            }
        }
        let mode = *w.resource::<State<Mode>>().get();
        let g = *w.resource::<Goals>();
        if has("rivals") && mode == Mode::Fly && w.resource::<Clock>().0 % 10 == 0 {
            // When the enemy's copies of your planes strike, and how far from yours.
            let mine: Vec<Vec3> = w.query::<(&Plane, &Body)>().iter(w).filter(|(p, _)| return p.flying()).map(|(_, b)| return b.pos).collect();
            for (f, b) in w.query::<(&foes::Foe, &Body)>().iter(w).filter(|(f, _)| return f.burst > 0 && matches!(f.kind, foes::FoeKind::Rival(_))) {
                let d = mine.iter().map(|p| return b.pos - *p).min_by(|a, other| return a.length().total_cmp(&other.length())).unwrap_or_default();
                println!("{:6.1}s  {} number {} strikes, {d:.0?} from yours, hull {:.0}", g.seconds, f.kind.name(), f.number, f.hull);
            }
        }
        if has("why") && mode == Mode::Fly && w.resource::<Clock>().0 % 20 == 0 {
            // What is in front of the plane, how far off its nose, and whether it fires.
            let guns = w.resource::<Pilot>().guns;
            let lead = w.query::<(&Plane, &Body)>().iter(w).find(|(p, _)| return p.lead && p.flying()).map(|(_, b)| return b.pos);
            if let Some(at) = lead {
                let mut list: Vec<(f32, String)> = Vec::new();
                for (f, b) in w.query::<(&foes::Foe, &Body)>().iter(w) {
                    list.push((b.pos.distance(at), format!("{} {:.0?} off {:.0}{}", f.kind.name(), b.pos - at, (b.pos - at).angle_between(Vec3::Y).to_degrees(), if f.burns.on() { " burns" } else { "" })));
                }
                for (i, s) in w.resource::<gold_inside_out::world::terrain::Terrain>().sites.iter().enumerate() {
                    let l = &w.resource::<gold_inside_out::game::sites::Sites>().list[i];
                    if l.fall.is_none() && l.built >= 1.0 && gold_inside_out::tuning::site_stats(s.kind).goal {
                        let q = s.pos.extend(s.base + s.tall * 0.6);
                        list.push((q.distance(at) - s.r, format!("{:?} {:.0?} off {:.0} hull {:.0}", s.kind, q - at, (q - at).angle_between(Vec3::Y).to_degrees(), l.hull)));
                    }
                }
                list.retain(|x| return x.0 < 75.0);
                list.sort_by(|a, b| return a.0.total_cmp(&b.0));
                println!("{:7.2} {} at {at:.0?} | {}", w.resource::<Goals>().seconds, if guns { "FIRE" } else { "-" }, list.iter().take(5).map(|x| return x.1.clone()).collect::<Vec<_>>().join("; "));
            }
        }
        if let Some(film) = &mut film_data
            && mode == Mode::Fly
            && w.resource::<Clock>().0 % 15 == 0
        {
            /// What:
            ///     `use std::fmt::Write;` brings the `Write` trait from the formatting module into this block.
            ///     That trait adds `write_fmt` to `String`,
            ///     which is what the `write!` macro below calls to append formatted text to a string.
            ///     The sibling a reader might expect is `std::io::Write`,
            ///     which writes bytes to a file or a pipe and is a different trait.
            /// Why:
            ///     The `film` string collects one line per record for the `see=` file,
            ///     and `write!` into a `String` needs `fmt::Write` in scope.
            ///
            /// In TS you'd write (pseudocode):
            /// ```ts
            /// // No import needed: template strings and `+=` do this.
            /// film += `T ${seconds.toFixed(2)} ${scrollY.toFixed(1)} ...\n`;
            /// ```
            use std::fmt::Write;
            let _ = writeln!(film, "T {:.2} {:.1} {} {} {}", g.seconds, w.resource::<Scroll>().y, g.wrecked, w.resource::<Wallet>().gold, w.get_resource::<Bot>().map_or(String::new(), |b| return b.says()));
            let guns = (w.resource::<Pilot>().guns, w.resource::<wing::Wingman>().stick.guns);
            let after = w.resource::<wing::Wingman>().mind.site.map_or(99, |i| return i as u32);
            for (p, b) in w.query::<(&Plane, &Body)>().iter(w) {
                let _ = writeln!(film, "P {} {:.1} {:.1} {:.1} {:.1} {:.1} {:.0} {:.0} {} {} {} {}", if p.lead { "L" } else { "w" }, b.pos.x, b.pos.y, b.pos.z, p.air.vel.x, p.air.vel.y, p.hull, p.fuel, p.ammo, p.bombs, if p.lead { guns.0 } else { guns.1 } as u8, if p.lead { 0 } else { after });
            }
            let y0 = w.resource::<Scroll>().y;
            for (f, b) in w.query::<(&foes::Foe, &Body)>().iter(w).filter(|(_, b)| return (-90.0..220.0).contains(&(b.pos.y - y0))) {
                let _ = writeln!(film, "F {} {} {:.1} {:.1} {:.1} {:.1} {:.1} {:.0} {:.2} {}", f.kind.name().replace(' ', "_"), b.id, b.pos.x, b.pos.y, b.pos.z, f.vel.x, f.vel.y, f.hull, f.yaw, (f.cool <= 0.0) as u8);
            }
            for (s, b) in w.query::<(&weapons::Shot, &Body)>().iter(w) {
                let _ = writeln!(film, "S {} {:.1} {:.1} {:.1}", s.foe as u8, b.pos.x, b.pos.y, b.pos.z);
            }
            for (i, s) in w.resource::<sites::Sites>().list.iter().enumerate() {
                let q = w.resource::<gold_inside_out::world::terrain::Terrain>().sites[i];
                if (-90.0..220.0).contains(&(q.pos.y - y0)) && s.built > 0.0 {
                    let _ = writeln!(film, "B {i} {:?} {:.0} {:.0} {:.0} {:.0} {} {}", q.kind, q.pos.x, q.pos.y, q.r, s.hull, s.fall.is_some() as u8, s.mine as u8 + s.used as u8);
                }
            }
        }
        if has("trace") && mode == Mode::Fly && w.resource::<Clock>().0 % 20 == 0 {
            let k = *w.resource::<Pilot>();
            let list: Vec<(Plane, Vec3)> = w.query::<(&Plane, &Body)>().iter(w).map(|(p, b)| return (p.clone(), b.pos)).collect();
            for (p, at) in list {
                let next = w.resource::<gold_inside_out::world::terrain::Terrain>().sites.iter().filter(|s| return s.pos.y > at.y).min_by(|a, b| return a.pos.y.total_cmp(&b.pos.y)).map(|s| return (s.kind, s.pos - at.truncate()));
                let ground = w.resource::<gold_inside_out::world::terrain::Terrain>().surface(at.truncate());
                println!("{:7.2} {} at {at:5.0} v {:5.0} hold {:3.0} w {:.2} ground {ground:2.0} hull {:3.0} fuel {:3.0} | {} | {next:.0?}", g.seconds, if p.lead { "L" } else { "w" }, p.air.vel, p.air.hold, p.weight(), p.hull, p.fuel, if p.lead { format!("{:+.1} {:+.1} {:+.0} {}{}", k.steer, k.climb, k.throttle, if k.guns { "g" } else { "-" }, if k.bombs { "b" } else { "-" }) } else { String::new() });
            }
        }
        if mode != seen {
            seen = mode;
            if quiet {
                continue;
            }
            let planes: Vec<String> = w.query::<&Plane>().iter(w).map(|p| format!("{:?} {:?} hull {:.0} fuel {:.0} shots {} bombs {}", p.kind, p.status, p.hull, p.fuel, p.ammo, p.bombs)).collect();
            println!("{:6.1}s y {:4.0}  now {mode:?}, gold {}, upgrades {:?}, planes {planes:?}", g.seconds, w.resource::<Scroll>().y, w.resource::<Wallet>().gold, w.resource::<Upgrades>());
        }
        if matches!(mode, Mode::Won | Mode::Lost) || g.seconds > limit {
            println!("Gold left {}. Upgrades {:?}. Last loss {:?}.", w.resource::<Wallet>().gold, w.resource::<Upgrades>(), g.last);
            println!("{} after {:.0} s of play, {} planes lost, {} machines wrecked, {} of {} buildings, {} gold earned. Ran in {:.1?}.", if mode == Mode::Won { "WON" } else { "NOT WON" }, g.seconds, g.planes_lost, g.foes, g.wrecked, g.total, w.resource::<Wallet>().earned, t0.elapsed());
            let s = &w.resource::<gold_inside_out::world::terrain::Terrain>().scars;
            println!("{} craters, {} trees burnt. Longest step {:.1} ms.", s.craters.len(), s.burnt, worst * 1000.0);
            let y = *w.resource::<Tally>();
            println!("Enemy shots {}, stopped by land {:.0}%, hit a plane {:.0}%. {} flyers lasted {:.1} s each.", y.foe_shots, y.foe_blocked as f32 / y.foe_shots.max(1) as f32 * 100.0, y.foe_hits as f32 / y.foe_shots.max(1) as f32 * 100.0, y.flyers, y.flyer_seconds / y.flyers.max(1) as f32);
            println!("Harm by {}.", sources.iter().map(|source| format!("{} {} times {:.0}", source.0, source.1, source.2)).collect::<Vec<_>>().join(", "));
            for (name, tally) in [("Flown", y.lead), ("By itself", y.wing)] {
                println!("{name}: {:.0} s in the air, {} shots, {} hits, {} bombs, {} bomb hits, {} machines, {} buildings, {:.0} damage taken.", tally.air, tally.shots, tally.hits, tally.bombs, tally.bomb_hits, tally.machines, tally.buildings, tally.hurt);
            }
            if has("copies") {
                let all = high.iter().sum::<u32>().max(1) as f32;
                println!("HIGH {}", high.iter().map(|h| format!("{:.0}%", *h as f32 / all * 100.0)).collect::<Vec<_>>().join(" "));
            }
            for c in &copies {
                println!("{}", c.line());
            }
            if let (Some(f), Some(text)) = (&see, &film_data) {
                std::fs::write(f, text)?;
            }
            let state = tape::digest(w);
            println!("{} steps, state {state:016x}.", w.resource::<Clock>().0);
            if let Some(f) = &out {
                std::fs::write(f, w.resource::<tape::Recorder>().0.write())?;
            }
            break Ok(());
        }
        if !quiet && g.seconds as u32 / 30 != last {
            last = g.seconds as u32 / 30;
            let y = w.resource::<Scroll>().y;
            println!("{:6.1}s y {y:4.0}", g.seconds);
        }
    };
    return result
}

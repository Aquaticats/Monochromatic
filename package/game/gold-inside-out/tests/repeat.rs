//! The same keys always give the same game,
//! at any frame rate.
use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use gold_inside_out::game::bot::{Bot, BotPlugin};
use gold_inside_out::game::tape::{Player, Recorder, Tape, digest};
use gold_inside_out::game::*;
use gold_inside_out::world::terrain::Terrain;
use std::time::Duration;
mod common;
use common::land;

/// The state after every step,
/// taken inside the step itself.
#[derive(Resource, Default)]
struct Trace(Vec<u64>);
fn trace(world: &mut World) {
    // Not again for a step that did nothing because the flight had just ended.
    if world.resource::<Clock>().0 as usize == world.resource::<Trace>().0.len() {
        return;
    }
    let d = digest(world);
    world.resource_mut::<Trace>().0.push(d);
}

fn app(step: TimeUpdateStrategy) -> App {
    let mut app = App::new();
    app.insert_resource(land()).add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin)).insert_resource(step).init_resource::<Trace>();
    app.add_systems(FixedUpdate, trace.after(Step::Last).run_if(in_state(Mode::Fly)));
    one_thread(&mut app);
    return app
}
fn start(app: &mut App) {
    app.update();
    app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
}
fn heights(app: &App) -> u64 {
    return app.world().resource::<Terrain>().h.iter().fold(7u64, |m, h| return (m ^ *h as u64).wrapping_mul(0x100_0000_01b3))
}

/// Let the autopilot play with two planes for a while and write down its keys.
fn record(steps: usize) -> (Tape, Vec<u64>, u64) {
    let mut app = app(TimeUpdateStrategy::FixedTimesteps(1));
    app.insert_resource(Bot::new()).init_resource::<Recorder>();
    start(&mut app);
    // The steps end with the game, won or lost.
    while app.world().resource::<Trace>().0.len() < steps && !matches!(app.world().resource::<State<Mode>>().get(), Mode::Won | Mode::Lost) {
        app.update();
    }
    let h = heights(&app);
    let w = app.world_mut();
    return (w.resource::<Recorder>().0.clone(), std::mem::take(&mut w.resource_mut::<Trace>().0), h)
}

/// Play a tape with frames of these lengths,
/// in milliseconds,
/// over and over.
fn play(tape: &Tape, steps: usize, frames: &[f32], pause: bool) -> (Vec<u64>, u64) {
    let mut app = app(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.insert_resource(Player::new(tape.clone()));
    start(&mut app);
    let mut n = 0;
    while app.world().resource::<Trace>().0.len() < steps {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(frames[n % frames.len()] / 1000.0)));
        // Now and then the player pauses.
        if pause && n % 211 == 210 && *app.world().resource::<State<Mode>>().get() == Mode::Fly && !app.world().resource::<Halt>().0 {
            app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Paused);
            for _ in 0..5 {
                app.update();
            }
            app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
        }
        app.update();
        n += 1;
        // The steps end with the game.
        if matches!(app.world().resource::<State<Mode>>().get(), Mode::Won | Mode::Lost) {
            break;
        }
        assert!(n < steps * 40, "stuck in {:?} at step {}", app.world().resource::<State<Mode>>().get(), app.world().resource::<Clock>().0);
    }
    let h = heights(&app);
    // A frame can hold several steps, so the last one may go a little further.
    let v = std::mem::take(&mut app.world_mut().resource_mut::<Trace>().0);
    return (v, h)
}

#[test]
fn the_same_keys_give_the_same_game_at_any_frame_rate() {
    // Two and a half minutes with fights, bombs, a landing, shopping and a second plane.
    let steps = 60 * 160;
    let (tape, truth, land) = record(steps);
    let recorded_steps = truth.len();
    assert!(!tape.orders.is_empty(), "the tape should hold a landing");
    // Text and back loses nothing.
    assert_eq!(Tape::read(&tape.write()).as_ref(), Some(&tape));
    let rates: [(&str, &[f32], bool); 4] = [("144 a second", &[1000.0 / 144.0], false), ("60 a second", &[1000.0 / 60.0], true), ("22 a second", &[1000.0 / 22.0], false), ("uneven", &[4.0, 31.0, 16.0, 70.0, 9.0, 16.7, 120.0, 2.0], true)];
    std::thread::scope(|s| {
        for (name, frames, pause) in rates {
            let (recorded_tape, recorded_truth) = (&tape, &truth);
            s.spawn(move || {
                let (got, h) = play(recorded_tape, recorded_steps, frames, pause);
                assert!(got.len() + 2 >= recorded_steps, "{name}: over after {} steps, not {recorded_steps}", got.len());
                let wrong = (0..recorded_steps.min(got.len())).find(|&i| return got[i] != recorded_truth[i]);
                assert_eq!(wrong, None, "{name}: the games part at this step");
                if got.len() == recorded_steps {
                    assert_eq!(h, land, "{name}: the land differs");
                }
            });
        }
    });
}

#[test]
fn a_second_game_is_like_the_first() {
    // Whatever happened before, a new run starts from the same state.
    let mut app = app(TimeUpdateStrategy::FixedTimesteps(1));
    app.insert_resource(Bot::with(&[]));
    start(&mut app);
    for _ in 0..1500 {
        app.update();
    }
    let first = app.world().resource::<Trace>().0.clone();
    new_run(app.world_mut());
    app.world_mut().resource_mut::<Trace>().0.clear();
    app.insert_resource(Bot::with(&[]));
    for _ in 0..1500 {
        app.update();
    }
    let second = std::mem::take(&mut app.world_mut().resource_mut::<Trace>().0);
    let n = first.len().min(second.len());
    assert!(n > 1400);
    assert_eq!((0..n).find(|&i| return first[i] != second[i]), None);
}

#[test]
fn no_two_rules_race_each_other() {
    // If two systems could run in either order and touch the same thing, the result could depend
    // on how busy the computer is. This makes that an error.
    let mut app = app(TimeUpdateStrategy::FixedTimesteps(1));
    app.insert_resource(Bot::with(&[])).init_resource::<Recorder>();
    app.edit_schedule(FixedUpdate, |s| {
        s.set_build_settings(ScheduleBuildSettings { ambiguity_detection: LogLevel::Error, ..default() });
    });
    start(&mut app);
    app.update();
}

#[test]
fn the_rules_use_no_chance_and_no_maths_that_differs_between_computers() -> std::io::Result<()> {
    // The system's own sin and exp may round differently elsewhere, so the rules call the ones
    // that come with the program (src/maths.rs). Nothing may use the clock, chance or the
    // order of things in memory either.
    let banned = [".sin()", ".cos()", ".tan()", ".atan()", ".atan2(", ".asin()", ".acos()", ".exp()", ".powf(", ".powi(", ".ln()", ".sin_cos()", ".tanh()", ".hypot(", ".cbrt()", "HashMap", "HashSet", "Instant", "SystemTime", "rand::", ".index()", ".index_u32()"];
    let mut bad = Vec::new();
    // Every folder below the rules and the land is read, so a file that becomes a folder is not missed.
    let mut folders = vec![std::path::PathBuf::from("src/game"), std::path::PathBuf::from("src/world")];
    while let Some(dir) = folders.pop() {
        for entry in std::fs::read_dir(dir)? {
            let file = entry?.path();
            if file.is_dir() {
                folders.push(file);
                continue;
            }
            let is_sidecar = file.file_name().is_some_and(|name| return name.to_string_lossy().ends_with("_tests.rs"));
            if is_sidecar {
                // A sidecar file holds only tests, which may use those functions.
                continue;
            }
            let text = std::fs::read_to_string(&file)?;
            // Its own tests may.
            for (n, line) in text.lines().take_while(|l| return !l.starts_with("#[cfg(test)]")).enumerate() {
                let code = line.split("//").next().unwrap();
                for b in banned {
                    if code.contains(b) {
                        bad.push(format!("{}:{}: {b}", file.display(), n + 1));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
    return Ok(())
}

/// Let the computer play to the end.
/// Gives how it ended,
/// the state after every step,
/// and the tape.
fn whole_game(bot: Bot) -> (Mode, Goals, u32, Vec<u64>, Tape) {
    let mut app = app(TimeUpdateStrategy::FixedTimesteps(1));
    app.insert_resource(bot).init_resource::<Recorder>();
    start(&mut app);
    let mut mode = Mode::Title;
    for _ in 0..60 * 60 * 12 {
        app.update();
        mode = *app.world().resource::<State<Mode>>().get();
        if matches!(mode, Mode::Won | Mode::Lost) {
            break;
        }
    }
    let w = app.world_mut();
    return (mode, *w.resource::<Goals>(), w.resource::<Wallet>().gold, std::mem::take(&mut w.resource_mut::<Trace>().0), w.resource::<Recorder>().0.clone())
}

#[test]
fn the_computer_wins_a_new_game_by_itself_and_the_same_way_each_time() {
    let ((mode, goals, gold, one, tape), (_, _, _, two, _)) = std::thread::scope(|s| {
        let a = s.spawn(|| return whole_game(Bot::new()));
        let b = s.spawn(|| return whole_game(Bot::new()));
        return (a.join().expect("a whole game never panics"), b.join().expect("a whole game never panics"))
    });
    println!("{mode:?} after {:.0} s, {} planes lost, {gold} gold left", goals.seconds, goals.planes_lost);
    assert_eq!(mode, Mode::Won);
    assert_eq!(one.len(), two.len());
    assert_eq!((0..one.len()).find(|&i| return one[i] != two[i]), None);
    // Its keys alone give the same game, without the computer thinking again.
    let (again, _) = play(&tape, one.len(), &[1000.0 / 60.0], false);
    assert_eq!((0..one.len()).find(|&i| return one[i] != again[i]), None);
}

/// It takes off a little later each time,
/// and every game goes its own way from there.
/// Losing planes is
/// part of it,
/// losing now and then too,
/// but most new games it wins.
#[test]
fn the_computer_wins_most_new_games() {
    let won: Vec<bool> = std::thread::scope(|s| {
        let games: Vec<_> = (0..8)
            .map(|i| {
                return s.spawn(move || {
                    let mut bot = Bot::new();
                    bot.late = (i * 7) as f32 / 60.0;
                    let (mode, goals, gold, ..) = whole_game(bot);
                    println!("{i}: {mode:?} after {:.0} s, {} buildings, {} planes lost, {gold} gold left", goals.seconds, goals.wrecked, goals.planes_lost);
                    assert!(matches!(mode, Mode::Won | Mode::Lost), "game {i} never ended: {mode:?}");
                    return mode == Mode::Won
                })
            })
            .collect();
        return games.into_iter().map(|g| return g.join().expect("a whole game never panics")).collect()
    });
    assert!(won.iter().filter(|w| return **w).count() >= 6, "{won:?}");
}

#[test]
fn handing_the_stick_over_in_the_middle_of_a_flight_breaks_nothing() {
    // Two minutes in which the computer takes over and gives back every few seconds. What the player
    // does meanwhile is a fixed pattern. The keys that come out must give the same game again.
    let mut app = app(TimeUpdateStrategy::FixedTimesteps(1));
    app.init_resource::<Recorder>();
    start(&mut app);
    let mut n = 0u32;
    while app.world().resource::<Trace>().0.len() < 60 * 120 && !matches!(app.world().resource::<State<Mode>>().get(), Mode::Won | Mode::Lost) {
        let auto = (n / 230) % 3 != 1;
        if auto && !app.world().contains_resource::<Bot>() {
            app.insert_resource(Bot::new());
        } else if !auto && *app.world().resource::<State<Mode>>().get() == Mode::Fly {
            app.world_mut().remove_resource::<Bot>();
            *app.world_mut().resource_mut::<Pilot>() = Pilot { steer: ((n / 40) % 3) as f32 - 1.0, climb: if n % 80 < 50 { 0.5 } else { -0.2 }, throttle: 0.0, guns: true, bombs: n % 100 < 3, swap: n % 300 == 0, aim: (n % 70 < 50).then(|| return Vec2::new((n % 90) as f32 * 0.7 - 31.0, (n % 50) as f32 * 0.3 - 9.0)), prime: None };
        }
        app.update();
        n += 1;
        assert!(n < 60 * 600);
    }
    let w = app.world_mut();
    let truth = std::mem::take(&mut w.resource_mut::<Trace>().0);
    let tape = w.resource::<Recorder>().0.clone();
    assert!(truth.len() > 60 * 40, "{}", truth.len());
    let (got, _) = play(&tape, truth.len(), &[1000.0 / 60.0, 1000.0 / 40.0], true);
    assert_eq!((0..truth.len()).find(|&i| return got[i] != truth[i]), None);
}

/// The next game begins on whole land again,
/// and at once:
/// nobody waits for the valley to grow.
#[test]
fn the_valley_heals_between_games() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin));
    app.update();
    let w = app.world_mut();
    let was = w.resource::<Terrain>().clone();
    let mut land = w.resource_mut::<Terrain>();
    let site = land.sites.iter().position(|s| return s.kind == gold_inside_out::world::buildings::Kind::Spire).unwrap();
    land.start_fall(site);
    land.set_fall(site, 1.0);
    land.blast(Vec2::new(20.0, 400.0), 6.0, 3.0, 12.0);
    assert!(!land.fresh() && land.h != was.h);
    let t = std::time::Instant::now();
    gold_inside_out::game::new_run(w);
    let took = t.elapsed().as_secs_f32();
    let now = w.resource::<Terrain>();
    assert!(now.fresh() && now.h == was.h && now.col == was.col && now.ao == was.ao && now.ids == was.ids);
    assert!(took < 0.5, "{took} s");
}

//! Plays the stage without a window,
//! one step of the rules and one frame of map work at a time,
//! and tells how long the longest of them took.
//! `hitches [seconds] [late steps] [threads that keep the computer busy] [pace] [real]`:
//! with `pace` each frame begins at its beat of a 60 Hz screen,
//! as in the game,
//! and what counts is how long after the beat it is done.
//! `real` asks for real time,
//! `long` then works for too long on purpose.
//!
//! What:
//!     A measuring program that runs the game's rules and map work without a window
//!     and prints how long each frame took.
//!     The numbers are milliseconds of processor time for the rules and for the map work of one frame,
//!     with the average,
//!     the one-in-a-hundred and one-in-a-thousand marks,
//!     the longest and how many went over five milliseconds.
//!     Options make it wait for a 60 Hz beat,
//!     load the computer with busy threads,
//!     and ask for real time.
//! Why:
//!     A frame that comes too late makes the game stutter,
//!     and this program shows which part takes the time and how late the frames get on a busy computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node hitches.ts [seconds=60] [late=0] [busy=0] [pace] [real] [long]
//! // runs the game rules step by step and reports frame timings
//! ```

/// What:
///     `bevy` is the game engine and app framework this game is built on,
///     built as an entity-component-system.
///     `bevy::prelude::*` brings the most used engine names:
///     `App`,
///     `MinimalPlugins` (the small set of plugins with no window),
///     `State` and `NextState` (the current screen and the request to change it) and `Res`.
/// Why:
///     The measuring app has no window and runs the rules on their own,
///     so it builds an `App` from the minimal plugins and sets the `Mode` state by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, MinimalPlugins, State, NextState, Res } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `StatesPlugin` is the Bevy plugin that adds the state machinery:
///     the `State<Mode>` resource and the `NextState<Mode>` request.
/// Why:
///     `MinimalPlugins` has no state support,
///     and the rules change `Mode` when a game starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StatesPlugin } from 'bevy/state';
/// ```
use bevy::state::app::StatesPlugin;
/// What:
///     `TimeUpdateStrategy` says how the app's clock advances on each update.
///     `TimeUpdateStrategy::FixedTimesteps(1)` makes every `app.update()` count as exactly one step of the fixed clock,
///     however long the computer really took.
/// Why:
///     The rules must take the same steps in every run,
///     so a measuring run gives the same game as the game itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimeUpdateStrategy } from 'bevy/time';
/// app.insertResource(TimeUpdateStrategy.fixedTimesteps(1));
/// ```
use bevy::time::TimeUpdateStrategy;
/// What:
///     `gold_inside_out::frames::below` returns the value that a given share of a list of numbers stays below.
///     `below(list, 0.99)` is the one-in-a-hundred frame time and `below(list, 0.999)` the one-in-a-thousand one.
/// Why:
///     The summary prints those two marks beside the average and the longest frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { below } from '../frames';
/// ```
use gold_inside_out::frames::below;
/// What:
///     `gold_inside_out::game` is the folder of the game's rules.
///     Its `bot` module brings `Bot`,
///     the computer player that buys,
///     loads and flies your planes,
///     and `BotPlugin`,
///     which adds the systems that let it play.
///     The `*` brings `Mode` (the screen the game is on),
///     and `RulesPlugin` (the plugin that adds the rules and the terrain).
/// Why:
///     The program lets the computer fly a flight and measures the rules' own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bot, BotPlugin, Mode, RulesPlugin } from '../game';
/// ```
use gold_inside_out::game::{bot::*, *};
/// What:
///     `std::time::Instant` is the standard library's clock that only moves forward.
///     Its sibling `SystemTime` is wall clock time that can jump when the clock is set.
/// Why:
///     `main` measures frame times and the 900 ms spins with `Instant::now()` and `.elapsed()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const t = performance.now();
/// ```
use std::time::Instant;

/// What:
///     `main` is where the program starts.
///     It reads optional numbers for the seconds to run,
///     the late steps of the computer and how many busy threads to start,
///     and flags `pace`,
///     `real` and `long`.
///     It builds an app of the rules with the computer flying,
///     runs it for that many 60-per-second steps without a window,
///     and prints the rules' and the map work's frame times.
/// Why:
///     This is the whole measuring program:
///     no window,
///     no picture,
///     and the same rules the game runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const app = new App([MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin]);
///   // ... run `seconds * 60` updates and collect the time of each frame ...
///   printStats('rules', rules);
///   printStats('map', map);
/// }
/// ```
fn main() {
    let n = |i: usize, or: f32| return std::env::args().nth(i).and_then(|v| return v.parse().ok()).unwrap_or(or);
    let (seconds, late, busy) = (n(1, 60.0), n(2, 0.0), n(3, 0.0) as u32);
    for _ in 0..busy {
        std::thread::spawn(|| { let mut x = 1u64; loop { x = std::hint::black_box(x.wrapping_mul(3)); } });
    }
    let mut bot = Bot::new();
    bot.late = late / 60.0;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1)).insert_resource(bot);
    gold_inside_out::render::stream::plug_for_tests(&mut app);
    one_thread(&mut app);
    app.update();
    app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    let (mut rules, mut map) = (Vec::new(), Vec::new());
    let has = |w: &str| return std::env::args().any(|a| return a == w);
    let pace = has("pace");
    if has("real") {
        /// What:
        ///     `gold_inside_out::realtime` is the game's own module,
        ///     which asks Linux's RealtimeKit for real time for the threads that draw.
        ///     The `*` brings the functions `i_am` (which thread is speaking),
        ///     `ask_now` (ask for real time),
        ///     `say` (what the service answered) and `hold`,
        ///     and the `Who` enum that names the game's thread or the drawing thread.
        /// Why:
        ///     With `real` the program asks for real time and prints what the service said,
        ///     and with `long` it works too long on purpose to see real time given back.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// import { iAm, askNow, say, Who } from '../realtime';
        /// ```
        use gold_inside_out::realtime::*;
        i_am(Who::Game);
        ask_now();
        std::thread::sleep(std::time::Duration::from_secs(1));
        println!("{}", say());
        if has("long") {
            // Work without a pause for longer than real time allows: the game must live, and get it again.
            for round in 0..3 {
                let t = Instant::now();
                while t.elapsed().as_millis() < 900 {
                    std::hint::spin_loop();
                }
                println!("round {round}: alive, {}", say());
                std::thread::sleep(std::time::Duration::from_secs(if round == 0 { 1 } else { 7 }));
            }
        }
    }
    let mut beat = Instant::now();
    for _ in 0..(seconds * 60.0) as u32 {
        let mut t = Instant::now();
        if pace {
            // A frame that took too long moves the rest.
            beat = (beat + std::time::Duration::from_micros(16_667)).max(t);
            std::thread::sleep(beat - t);
            t = beat;
        }
        app.update();
        let all = t.elapsed().as_secs_f32() * 1000.0;
        let m = gold_inside_out::frames::spent(gold_inside_out::frames::Part::Land);
        if *app.world().resource::<State<Mode>>().get() == Mode::Fly {
            rules.push(all - m);
            map.push(m);
        }
    }
    for (name, v) in [("rules", &mut rules), ("map", &mut map)] {
        let sum: f32 = v.iter().sum();
        println!("{name}: {} frames, {:.2} ms on average, {:.2} one in a hundred, {:.2} one in a thousand, longest {:.2}, over 5 ms: {}", v.len(), sum / v.len() as f32, below(v, 0.99), below(v, 0.999), v.iter().fold(0.0f32, |a, b| return a.max(*b)), v.iter().filter(|x| return **x > 5.0).count());
    }
}

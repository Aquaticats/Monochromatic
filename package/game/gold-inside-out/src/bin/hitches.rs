//! Plays the stage without a window,
//! one step of the rules and one frame of map work at a time,
//! and tells how
//! long the longest of them took.
//! `hitches [seconds] [late steps] [threads that keep the computer busy] [pace] [real]`:
//! with `pace` each frame begins at its beat of a 60 Hz screen,
//! as in the game,
//! and what counts is how long after
//! the beat it is done.
//! `real` asks for real time,
//! `long` then works for too long on purpose.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use gold_inside_out::frames::below;
use gold_inside_out::game::{bot::*, *};
use std::time::Instant;

fn main() {
    let n = |i: usize, or: f32| std::env::args().nth(i).and_then(|v| v.parse().ok()).unwrap_or(or);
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
    let has = |w: &str| std::env::args().any(|a| a == w);
    let pace = has("pace");
    if has("real") {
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
        println!("{name}: {} frames, {:.2} ms on average, {:.2} one in a hundred, {:.2} one in a thousand, longest {:.2}, over 5 ms: {}", v.len(), sum / v.len() as f32, below(v, 0.99), below(v, 0.999), v.iter().fold(0.0f32, |a, b| a.max(*b)), v.iter().filter(|x| **x > 5.0).count());
    }
}

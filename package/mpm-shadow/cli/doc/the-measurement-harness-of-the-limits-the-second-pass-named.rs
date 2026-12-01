//! What:
//! The measurements this round takes for the limits L-9 of the second pass of
//! `0.2.7-alpha.31` names, in one file with nothing outside the standard library.
//! Why:
//! The repository's rule is that a shipped limit cites a workload measurement or
//! an owner decision beside it, and three of the figures L-9 names are measurable
//! here: the length a pause of a given size really takes, what one ask of the
//! system about a program costs, and how long a program this crate starts takes
//! to get to the point where it can answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [verb, rounds] = process.argv.slice(2); console.log(measures[verb](Number(rounds)));
//! ```

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What:
/// The median, the smallest and the largest of a set of durations, all as
/// microseconds.
/// Why:
/// Every figure this file reports is one of those three, and a round figure with
/// no spread beside it cannot be judged against the machine it was taken on.
fn summarise(mut samples: Vec<Duration>) -> (u128, u128, u128) {
    samples.sort();
    let smallest: u128 = samples.first().copied().unwrap_or_default().as_micros();
    let largest: u128 = samples.last().copied().unwrap_or_default().as_micros();
    let middle: u128 = samples[samples.len() / 2].as_micros();
    return (middle, smallest, largest);
}

/// What:
/// How long `std::thread::sleep` really takes for each of the four pause sizes
/// this crate ships, taken `rounds` times each.
/// Why:
/// `sleep` promises at least the time it is asked for, so a limit written in
/// pauses is a limit that really spends longer than its arithmetic says.
fn pause_overshoot(rounds: usize) {
    for asked_ms in [1u64, 2, 10, 500] {
        let asked: Duration = Duration::from_millis(asked_ms);
        let mut samples: Vec<Duration> = Vec::new();
        for _round in 0..rounds {
            let started: Instant = Instant::now();
            std::thread::sleep(asked);
            samples.push(started.elapsed());
        }
        let (median, smallest, largest) = summarise(samples);
        println!(
            "pause {} ms asked: median {}.{:03} ms, smallest {}.{:03} ms, largest {}.{:03} ms",
            asked_ms,
            median / 1000,
            median % 1000,
            smallest / 1000,
            smallest % 1000,
            largest / 1000,
            largest % 1000
        );
    }
}

/// What:
/// What one ask of the system about a running program costs,
/// taken `rounds` times.
/// Why:
/// It is the figure the grain's CPU per second is derived from, and the record's
/// 0.4045 microseconds is from 2026-11-30 on this same machine.
fn cost_of_an_ask(rounds: usize) {
    let mut child: std::process::Child = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the program to ask about");
    let started: Instant = Instant::now();
    for _round in 0..rounds {
        let _answered: Option<std::process::ExitStatus> = child.try_wait().expect("ask");
    }
    let took: Duration = started.elapsed();
    let _ = child.kill();
    let _ = child.wait();
    let nanoseconds_an_ask: u128 = took.as_nanos() / rounds as u128;
    println!(
        "{} asks took {}.{:03} ms, which is {}.{:03} microseconds an ask",
        rounds,
        took.as_millis(),
        took.as_micros() % 1000,
        nanoseconds_an_ask / 1000,
        nanoseconds_an_ask % 1000
    );
}

/// What:
/// How long it takes a program this crate starts to get to the point where it
/// can answer at all, taken `rounds` times for each program.
/// Why:
/// The check's 10 s deadline is the check's own 5 s wait for the drive plus "the
/// time to start Node", and whether that figure is 10 ms or 100 ms is what says
/// whether the deadline leaves the check room.
fn program_start(rounds: usize) {
    let programs: [(&str, Vec<&str>); 2] = [
        ("sh", vec!["-c", "exec true"]),
        ("node", vec!["--eval", ""]),
    ];
    for (program, arguments) in programs {
        let mut samples: Vec<Duration> = Vec::new();
        for _round in 0..rounds {
            let started: Instant = Instant::now();
            let status: std::process::ExitStatus = Command::new(program)
                .args(&arguments)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("start the program");
            assert!(status.success(), "{program} did not answer");
            samples.push(started.elapsed());
        }
        let (median, smallest, largest) = summarise(samples);
        println!(
            "{program} start and answer: median {}.{:03} ms, smallest {}.{:03} ms, largest {}.{:03} ms",
            median / 1000,
            median % 1000,
            smallest / 1000,
            smallest % 1000,
            largest / 1000,
            largest % 1000
        );
    }
}

/// What:
/// The verb and its round count, read from the command line.
/// Why:
/// Each measurement is run on its own so one of them cannot distort another.
fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let verb: &str = arguments.get(1).map(String::as_str).unwrap_or("");
    let rounds: usize = arguments
        .get(2)
        .and_then(|text| text.parse().ok())
        .unwrap_or(200);
    match verb {
        "pause-overshoot" => pause_overshoot(rounds),
        "cost-of-an-ask" => cost_of_an_ask(rounds),
        "program-start" => program_start(rounds),
        other => println!("no such verb: {other}"),
    }
}

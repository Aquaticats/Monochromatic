//! What:
//! The measurements the round of 2026-11-30 took for the limits L-9 of the second pass of `0.2.7-alpha.31` names,
//! in one file with nothing outside the standard library.
//! Why:
//! A shipped limit cites a workload measurement or an owner decision beside it (`AGENTS.md`,
//! rule `LQM`),
//! and three of the figures L-9 names can be measured here:
//! the length a pause of a given size really takes,
//! what one ask of the system about a running program costs,
//! and how long a program this crate starts takes to answer at all.
//! It is not part of the crate,
//! nothing in the crate depends on it,
//! and no build reads it:
//! it is here so the figures in `the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md` can be taken again on another machine.
//!
//! Run it as:
//!
//! ```sh
//! mkdir --parents "${HOME}/temp/agent/the-limits-the-second-pass-named"
//! rustc --edition=2024 -O -o "${HOME}/temp/agent/the-limits-the-second-pass-named/the_limits" \
//!   package/chromapm/cli/doc/the-measurement-harness-of-the-limits-the-second-pass-named.rs
//! "${HOME}/temp/agent/the-limits-the-second-pass-named/the_limits" pause-overshoot 100
//! "${HOME}/temp/agent/the-limits-the-second-pass-named/the_limits" cost-of-an-ask 2000
//! "${HOME}/temp/agent/the-limits-the-second-pass-named/the_limits" program-start 40
//! ```
//!
//! Run each one in a capped scope,
//! as this repository's rules ask:
//!
//! ```sh
//! systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
//!   --property=RuntimeMaxSec=10min --property=MemoryMax=1G --property=CPUQuota=100% \
//!   --property=TasksMax=256 --property=IOWeight=1 -- \
//!   "${HOME}/temp/agent/the-limits-the-second-pass-named/the_limits" pause-overshoot 100
//! ```
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [verb, rounds] = process.argv.slice(2); console.log(measures[verb](Number(rounds)));
//! ```

/// Imports the program types this file starts and asks about:
/// the started child and the two standard streams it is held to.
use std::process::{
    Command,
    Stdio,
};
/// Imports the two spans of time this file measures with:
/// a length,
/// and the moment a length is read from.
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The median,
/// the smallest and the largest of a set of durations,
/// all as microseconds.
/// Why:
/// Every figure this file reports is one of those three,
/// and a median with no spread beside it cannot be judged against the machine it was taken on.
/// Siblings a reader might expect for the numbers:
/// a `u64` of milliseconds,
/// which cannot hold a microsecond,
/// and an `f64` of seconds,
/// which loses the digits a single ask turns on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function summarise(samples: Duration[]): [number, number, number]
/// ```
fn summarise(mut samples: Vec<Duration>) -> (u128, u128, u128) {
    // What:
    // the samples in order,
    // so the middle one is the median and the ends are the smallest and the largest.
    // Why:
    // The spread is the whole point of reporting three figures and not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // samples.sort((a, b) => a - b);
    // ```
    samples.sort();
    // What:
    // the smallest and the largest of the samples,
    // and the middle one,
    // each read in microseconds.
    // Why:
    // A pause of a millisecond is 1000 microseconds,
    // so microseconds is the unit that keeps every figure this file reports a whole number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const smallest = samples[0]; const largest = samples.at(-1); const middle = samples[Math.floor(len / 2)];
    // ```
    let smallest: u128 = samples.first().copied().unwrap_or_default().as_micros();
    let largest: u128 = samples.last().copied().unwrap_or_default().as_micros();
    let middle: u128 = samples[samples.len() / 2].as_micros();
    // What:
    // the three figures,
    // as the tuple the caller prints.
    // Why:
    // One value carries all three so a caller cannot print a median and forget the
    // spread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [middle, smallest, largest];
    // ```
    return (middle, smallest, largest);
}

/// What:
/// How long `std::thread::sleep` really takes for each of the four pause sizes this crate ships,
/// taken `rounds` times each.
/// Why:
/// `sleep` promises at least the time it is asked for,
/// so a limit written in pauses really spends longer than its arithmetic says,
/// and a figure that added the asked pauses together would understate the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pauseOvershoot(rounds: number): void
/// ```
fn pause_overshoot(rounds: usize) {
    // What:
    // the four pauses this crate ships:
    // the busy-start cause's one and two milliseconds,
    // the check's poll of ten,
    // and the process-limit cause's longest of five hundred.
    // Why:
    // Each of them stands beside a limit whose sentence has to say what the pause
    // really costs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const askedMs of [1, 2, 10, 500])
    // ```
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
/// asked `rounds` times in one stretch.
/// Why:
/// It is the figure the grain's CPU per second is derived from,
/// and the record's earlier sample was 0.4045 microseconds on this same machine,
/// so a second sample is what says how much that figure moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function costOfAnAsk(rounds: number): void
/// ```
fn cost_of_an_ask(rounds: usize) {
    // What:
    // a program that stays for half a minute,
    // so every ask finds it still running.
    // Why:
    // The cost of an ask about a program that has ended is one answer and no more,
    // and the loop the grain bounds asks about one that is still there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('sleep', ['30'], { stdio: 'ignore' });
    // ```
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
/// How long it takes a program this crate starts to get to the point where it can answer at all,
/// taken `rounds` times for each of two programs.
/// Why:
/// The check's ten-second deadline is the check's own five seconds for the drive plus the time to start Node,
/// and a measured Node start is what says whether that second half is a rounding error or most of the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programStart(rounds: number): void
/// ```
fn program_start(rounds: usize) {
    // What:
    // the two programs to start:
    // the shell this file's other measurements use,
    // and the Node the installed check is written in.
    // Why:
    // The shell is the floor a start costs on this machine,
    // and Node is the program the deadline's second half is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = [['sh', ['-c', 'exec true']], ['node', ['--eval', '']]];
    // ```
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
/// The verb naming one measurement,
/// with its round count and nothing else.
/// Why:
/// Each measurement runs on its own,
/// so one of them cannot load the machine while another is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void
/// ```
fn main() {
    // What:
    // the arguments this file was started with,
    // read as a list of texts.
    // Why:
    // The first argument names the measurement and the second its round count,
    // and a missing count falls back to a figure each verb can finish in a minute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(1);
    // ```
    let arguments: Vec<String> = std::env::args().collect();
    let verb: &str = arguments.get(1).map(String::as_str).unwrap_or("");
    let rounds: usize = arguments
        .get(2)
        .and_then(|text| text.parse().ok())
        .unwrap_or(200);
    // What:
    // the measurement the verb names,
    // or a line saying no verb was given.
    // Why:
    // A harness whose verb is misspelled must say so rather than measure the wrong
    // thing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (verb === 'pause-overshoot') pauseOvershoot(rounds); else if (...) ...;
    // ```
    match verb {
        "pause-overshoot" => pause_overshoot(rounds),
        "cost-of-an-ask" => cost_of_an_ask(rounds),
        "program-start" => program_start(rounds),
        other => println!("no such verb: {other}"),
    }
}

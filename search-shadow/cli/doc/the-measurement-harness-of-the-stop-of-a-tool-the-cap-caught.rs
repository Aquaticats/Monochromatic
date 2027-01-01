//! What:
//! The harness that took the figures beside `STOP_KILL_BOUND` in `src/output_cap/stopping_the_tool.rs` is this file:
//! how long the real tools this crate shadows (`rg`,
//! `grep` and `find`) take to be reported ended after the `SIGKILL` the cap sends them,
//! timed in the two shapes the code has had:
//! the blocking `wait` it shipped before the round of 2026-12-01,
//! and the bounded ask it ships now.
//! Why:
//! A record that quotes a figure has to name the command that measured it,
//! so this file is that command:
//! `rustc -O` builds it and one argument picks the measurement.
//! It is not part of the crate,
//! nothing in the crate depends on it,
//! and no build reads it:
//! it is here so the figures in
//! `the-bounds-on-the-stop-of-a-tool-the-cap-caught.md` can be taken again on another machine.
//!
//! Run it as:
//!
//! ```sh
//! # the tree the three tools are measured on: 12,000 files of twenty short lines each
//! mkdir --parents "${HOME}/temp/agent/search-shadow-stop-measurement/tree" 
//! yes 'the needle sits here, in a line of an ordinary small file' | head -n 240000 \
//!   | split -l 20 -d -a 5 - "${HOME}/temp/agent/search-shadow-stop-measurement/tree/file-"
//!
//! mkdir --parents "${HOME}/temp/agent/search-shadow-stop-measurement/bin"
//! rustc -O -o "${HOME}/temp/agent/search-shadow-stop-measurement/bin/the_stops" \
//!   package/search-shadow/cli/doc/the-measurement-harness-of-the-stop-of-a-tool-the-cap-caught.rs
//! "${HOME}/temp/agent/search-shadow-stop-measurement/bin/the_stops" stop 150 10 \
//!   -- the-real-rg /usr/bin/rg -n --no-heading needle "${HOME}/temp/agent/search-shadow-stop-measurement/tree" \
//!   -- the-real-grep /usr/bin/grep -rn needle "${HOME}/temp/agent/search-shadow-stop-measurement/tree" \
//!   -- the-real-find /usr/bin/find "${HOME}/temp/agent/search-shadow-stop-measurement/tree" -type f \
//!   -- the-stand-in /usr/bin/sleep 30
//! ```
//!
//! Each arm is a name,
//! the program it starts,
//! and that program's own arguments;
//! `--` separates one arm from the next.
//! Every arm is started the way the cap starts a tool:
//! nothing on standard input,
//! standard output on a pipe this harness holds and never reads,
//! standard error on another.
//! Run it in a capped scope,
//! as this repository's rules ask:
//!
//! ```sh
//! systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
//!   --property=RuntimeMaxSec=20min --property=MemoryMax=2G --property=CPUQuota=150% \
//!   --property=TasksMax=256 --property=IOWeight=1 -- \
//!   "${HOME}/temp/agent/search-shadow-stop-measurement/bin/the_stops" stop 150 10 -- ...
//! ```
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_stops.ts
//! const [verb, rounds, pauseMs, ...rest] = process.argv.slice(2);
//! const arms = split(rest, '--').map(([name, program, ...args]) => ({ name, program, args }));
//! for (const round of range(rounds)) for (const arm of rotate(arms, round)) { timeTheBlockingWait(start(arm)); timeTheBoundedAsk(start(arm)); }
//! ```

/// Imports `Child` (a started program this harness holds),
/// `Command` (the builder that starts it),
/// `ExitStatus` (how it ended) and `Stdio` (what its streams attach to).
/// Why:
/// The measurement starts real programs and ends them,
/// which is what the code under measurement does,
/// so it needs the same four types that code uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};

/// Imports `Duration` (a length of time) and `Instant` (a point on the monotonic clock).
/// Why:
/// Every figure here is a length of time between two readings of one clock,
/// and the monotonic clock is the one that cannot be set back under the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = process.hrtime.bigint();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// How long this harness keeps asking the system whether a program it stopped has gone,
/// which is the figure `THE_BOUND_ON_A_WAIT_FOR_A_STOPPED_TOOL` has in the crate.
/// Why:
/// The shipped loop is what the record's second figure is about,
/// and a harness that asked with a bound of its own would measure a figure the crate never runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOUND_MS = 300;
/// ```
const BOUND: Duration = Duration::from_millis(300);

/// What:
/// How long the shipped loop pauses between two asks,
/// which is `STOP_POLL` in the crate.
/// Why:
/// The pause is the lag between a program ending and the loop seeing it,
/// so a figure taken at another pause would not be the figure a person waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRAIN_MS = 10;
/// ```
const GRAIN: Duration = Duration::from_millis(10);

/// What:
/// One thing this harness starts:
/// the name its figures are printed under,
/// the program,
/// and that program's own arguments.
/// Why:
/// The record names the three real tools and one stand-in apart,
/// and each of them is started with its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arm = { name: string; program: string; args: string[] };
/// ```
struct Arm {
    /// The name this arm's figures are printed under.
    name: String,
    /// The program this arm starts.
    program: String,
    /// The words handed to that program.
    arguments: Vec<String>,
}

/// What:
/// The figures of one arm in one shape:
/// every time that shape took,
/// how many rounds were not a stop at all,
/// how many spent the bound,
/// and how many programs the kernel reported in an uninterruptible wait.
/// Why:
/// A round whose program had already ended measures nothing about a stop and must be counted apart,
/// and the state the kernel reports is what says whether an ordinary stop of this machine was measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Figures = { times: Duration[]; notAStop: number; spentTheBound: number; inAnUninterruptibleWait: number };
/// ```
fn figures() -> Figures {
    // What:     `Figures { ... }` builds one empty record; `Vec::new()` is an empty growable list and
    // `Vec::with_capacity(...)` would only guess the room in advance.
    // Why:      Every round adds to it, and a record per arm and shape is what the report needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const figures: Figures = { times: [], notAStop: 0, spentTheBound: 0, inAnUninterruptibleWait: 0 };
    // ```
    return Figures {
        times: Vec::new(),
        not_a_stop: 0,
        spent_the_bound: 0,
        in_an_uninterruptible_wait: 0,
    };
}

/// What:
/// The record `figures()` builds,
/// as a type of its own.
/// Why:
/// The two shapes of one arm are printed apart,
/// so each needs its own record,
/// and a struct names the fields a reader of the code asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Figures { times: Duration[]; notAStop: number; spentTheBound: number; inAnUninterruptibleWait: number }
/// ```
struct Figures {
    /// Every time this shape took,
    /// in the order the rounds ran.
    times: Vec<Duration>,
    /// How many rounds found the program already ended,
    /// which is not a stop.
    not_a_stop: u32,
    /// How many rounds gave up at the bound instead of seeing the program gone.
    spent_the_bound: u32,
    /// How many rounds found the program in a wait only the kernel can end.
    in_an_uninterruptible_wait: u32,
}

/// What:
/// `fn main()` reads the verb,
/// the number of rounds,
/// the pause before each stop,
/// and the arms,
/// runs every arm in every round,
/// and prints one block of figures per arm and shape.
/// Why:
/// One binary and one verb keep the figures comparable:
/// the same clock,
/// the same parser,
/// and the same order of arms in every round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   const [verb, rounds, pause] = process.argv.slice(2);
///   if (verb !== 'stop') { console.error(`unknown verb ${verb}`); process.exit(2); }
///   measureStops(Number(rounds), Number(pause), theArms());
/// }
/// ```
fn main() {
    // What:     `std::env::args().skip(1).collect()` takes this program's own words without the program's name,
    // and `Vec<String>` is the owned list they land in.
    // Why:      The verb and its numbers are read from the command line, so the same binary takes every measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let words: Vec<String> = std::env::args().skip(1).collect();
    // What:     `words.first()` is the verb or nothing, and the `match` below answers a command line that names no verb.
    // Why:      A harness run with no verb must say what it wanted rather than measure something nobody asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = words[0];
    // ```
    let Some(verb): Option<&String> = words.first() else {
        eprintln!("usage: the_stops stop <rounds> <pause-ms> -- <name> <program> [args...] [-- ...]");
        std::process::exit(2);
    };
    // What:     `verb != "stop"` is the one verb this harness has, and the refusal below names it.
    // Why:      A typo would otherwise run a round count of zero and print nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (verb !== 'stop') { console.error(`unknown verb ${verb}`); process.exit(2); }
    // ```
    if verb != "stop" {
        eprintln!("unknown verb {verb}: this harness has `stop`");
        std::process::exit(2);
    }
    // What:     `words[1].parse::<u32>()` reads the round count, and `.expect(...)` stops the run with that sentence when
    // the word is not a number; `u32` is the unsigned width (not `usize`, a memory size, nor `u64`, a byte count).
    // Why:      A round count is a small positive number, and a command line that gives none is a mistake worth naming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rounds = Number(words[1]); if (!Number.isInteger(rounds)) { console.error('the round count is a number'); process.exit(2); }
    // ```
    let rounds: u32 = words[1].parse::<u32>().expect("the round count is a number");
    // What:     `words[2].parse::<u64>()` reads the pause in milliseconds; `u64` is the width
    // `Duration::from_millis` takes.
    // Why:      The pause is how long the program is given to settle behind its own `exec` before it is stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pause = Number(words[2]);
    // ```
    let pause: u64 = words[2].parse::<u64>().expect("the pause in milliseconds is a number");
    // What:     `the_arms(&words[3..])` turns the rest of the command line into one record per arm,
    // and `&words[3..]` is a borrowed slice of it from the fourth word on.
    // Why:      The arms are the whole of what differs between one measurement and the next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms = theArms(words.slice(3));
    // ```
    let arms: Vec<Arm> = the_arms(&words[3..]);
    // What:     `Vec::with_capacity(arms.len())` makes one empty record per arm and shape, in the order the arms were given.
    // Why:      Every round adds to the same two records per arm, and the room is known before the first round starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blocking = arms.map(() => emptyFigures()); const bounded = arms.map(() => emptyFigures());
    // ```
    let mut blocking: Vec<Figures> = Vec::with_capacity(arms.len());
    let mut bounded: Vec<Figures> = Vec::with_capacity(arms.len());
    for _ in &arms {
        blocking.push(figures());
        bounded.push(figures());
    }
    // What:     `0..rounds` is the round counter, and the arms are started in a rotating order so that no arm is always
    // the first one after the pause between rounds.
    // Why:      This machine is loaded by other sessions,
    // so an arm started always in the same position would carry the same share of that load,
    // and rotating the order is what keeps the arms comparable (`AGENTS.md` rule `NQH`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let round = 0; round < rounds; round++) { const order = rotate(arms, round); for (const arm of order) { ... } }
    // ```
    for round in 0..rounds {
        for step in 0..arms.len() {
            // What:     `(round as usize + step) % arms.len()` picks this round's place in the rotation, and
            // `&arms[index]` lends that arm to the two starts below.
            // Why:      Each arm is started first in one round out of three, so the pause between rounds is shared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = (round + step) % arms.length; const arm = arms[index];
            // ```
            let index: usize = (round as usize + step) % arms.len();
            let arm: &Arm = &arms[index];
            // What:     `time_the_blocking_wait(arm, pause)` starts the arm, stops it and times the blocking `wait` the
            // crate shipped before this round;
            // `(duration, state)` is what it answers.
            // Why:      The record's first shape is the one a reader of the old code knew, and a bound is only meaningful
            // beside it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const before = timeTheBlockingWait(arm, pause);
            // ```
            let before: (Option<Duration>, Option<char>) = time_the_blocking_wait(arm, pause);
            match before {
                (Some(took), state) => {
                    blocking[index].times.push(took);
                    if state == Some('D') {
                        blocking[index].in_an_uninterruptible_wait += 1;
                    }
                }
                // What:         `(None, _)` is a round whose program had already ended before the stop, which measures
                // nothing about a stop.
                // Why:          A zero-length wait would pull every figure down and hide the ones that are stops.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // (None, _) => { blocking[index].notAStop += 1; }
                // ```
                (None, _) => blocking[index].not_a_stop += 1,
            }
            // What:     `time_the_bounded_ask(arm, pause)` starts the same arm again and times the shipped bounded loop.
            // Why:      The second shape is the one the crate runs now, and its figure is what the bound must sit above.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const after = timeTheBoundedAsk(arm, pause);
            // ```
            let after: (Option<Duration>, bool, Option<char>) = time_the_bounded_ask(arm, pause);
            // What:     `(Some(took), spent, state)` is a round that was a stop; `spent` says whether the loop gave up at
            // the bound instead of seeing the program gone, which the figures count apart.
            // Why:          A round that spent the bound is not a figure of a stop and must not be averaged with one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (took !== undefined) { pushed(...); if (spent) figures.spentTheBound += 1; }
            // ```
            match after {
                (Some(took), spent, state) => {
                    bounded[index].times.push(took);
                    if spent {
                        bounded[index].spent_the_bound += 1;
                    }
                    if state == Some('D') {
                        bounded[index].in_an_uninterruptible_wait += 1;
                    }
                }
                (None, _, _) => bounded[index].not_a_stop += 1,
            }
            // What:     `std::thread::sleep(Duration::from_millis(pause))` waits the same pause between one arm and the
            // next, so the machine is not asked to start programs back to back.
            // Why:      A tight series of starts would measure this harness's own queueing as much as the kernel's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(pause);
            // ```
            std::thread::sleep(Duration::from_millis(pause));
        }
    }
    for (index, arm) in arms.iter().enumerate() {
        print_the_figures(arm.name.as_str(), "the-end", &blocking[index]);
        print_the_figures(arm.name.as_str(), "the-bounded-ask", &bounded[index]);
    }
}

/// What:
/// `fn the_arms(words: &[String]) -> Vec<Arm>` splits the words after the pause on `--` and reads each group as one arm.
/// Why:
/// The record names four arms in one run,
/// and the separator is what keeps one program's arguments from swallowing the next arm's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theArms(words: string[]): Arm[] { const groups = []; let current = []; for (const word of words) { if (word === '--') { if (current.length) groups.push(current); current = []; } else current.push(word); } if (current.length) groups.push(current); return groups.map(([name, program, ...args]) => ({ name, program, args })); }
/// ```
fn the_arms(words: &[String]) -> Vec<Arm> {
    // What:     `Vec::new()` is an empty growable list of arms.
    // Why:      The groups are appended as the separator is met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms: Arm[] = [];
    // ```
    let mut arms: Vec<Arm> = Vec::new();
    // What:     `Vec::<String>::new()` is the group being read now, and `current` is its name.
    // Why:      A group is finished only when the next `--` is met or the words end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current: string[] = [];
    // ```
    let mut current: Vec<String> = Vec::new();
    // What:     `word == "--"` is the separator, spelled as a slice comparison so the whole word has to match.
    // Why:      A program's own argument may start with `-` and must not be read as the separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word === '--') { ... } else { current.push(word); }
    // ```
    for word in words {
        if word == "--" {
            // What:         `current.len() >= 2` is "there is a name and a program here"; `std::mem::take(&mut current)`
            // moves the group out and leaves an empty list in its place.
            // Why:          A group of one word names no program, so it is a command line to refuse rather than to guess at.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current.length >= 2) { const [name, program, ...args] = current; arms.push({ name, program, args }); } current = [];
            // ```
            if current.len() >= 2 {
                let group: Vec<String> = std::mem::take(&mut current);
                // What:             `first()` and `remove(0)` take the name and the program, and what is left is the
                // program's own arguments.
                // Why:              The arm is printed under a name a reader can quote, and started by its program's path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const name = group[0]; const program = group[1]; const args = group.slice(2);
                // ```
                let name: String = group[0].clone();
                let program: String = group[1].clone();
                let arguments: Vec<String> = group[2..].to_vec();
                arms.push(Arm {
                    name,
                    program,
                    arguments,
                });
            } else {
                // What:             An empty or single-word group is dropped, which happens for the `--` a command line
                // sometimes ends with.
                // Why:              Nothing is measured from a group that names no program, and the arms given are still
                // the ones to run.
                current.clear();
            }
        } else {
            current.push(word.clone());
        }
    }
    // What:     The tail of the words is the last group, read the same way.
    // Why:      A command line does not have to end with the separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current.length >= 2) { const [name, program, ...args] = current; arms.push({ name, program, args }); }
    // ```
    if current.len() >= 2 {
        let name: String = current[0].clone();
        let program: String = current[1].clone();
        let arguments: Vec<String> = current[2..].to_vec();
        arms.push(Arm {
            name,
            program,
            arguments,
        });
    }
    // What:     `assert!(!arms.is_empty(), ...)` stops the run when no arm was given, so no figures are printed for
    // nothing.
    // Why:      A run with no arms would print an empty report and exit 0, which reads like a measurement that found no
    // stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arms.length === 0) throw new Error('no arm was named');
    // ```
    assert!(!arms.is_empty(), "a command line names at least one arm, as `-- <name> <program> [args...]`");
    return arms;
}

/// What:
/// `fn start(arm: &Arm) -> Child` starts one arm's program the way the cap starts a tool:
/// nothing on standard input,
/// standard output on a pipe this harness holds and never reads,
/// standard error on another pipe.
/// Why:
/// The state the tool is in when the cap stops it is exactly this one,
/// so a measurement that read the pipe would measure a different program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(arm: Arm): Child { return spawn(arm.program, arm.args, { stdio: ['ignore', 'pipe', 'pipe'] }); }
/// ```
fn start(arm: &Arm) -> Child {
    // What:     `Command::new(&arm.program)` builds a start of that program, and `.args(&arm.arguments)` hands it the
    // arm's own words; `Stdio::null()`, `Stdio::piped()` say what each of its streams attaches to.
    // Why:      This is the shape `run_capped` gives the tool (`output_cap.rs`), apart from the pipe being read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawn(arm.program, arm.arguments, { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    return Command::new(&arm.program)
        .args(&arm.arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the arm's program");
}

/// What:
/// `fn the_state_the_kernel_reports(process: u32) -> Option<char>` reads field 3 of `/proc/<pid>/stat`,
/// the letter the kernel gives for what the program is doing:
/// `R` running,
/// `S` a wait a signal ends,
/// `D` a wait it does not,
/// `Z` already ended.
/// Why:
/// The state is what tells a stop of this machine apart from the state the bound exists for,
/// and it has to be read before the stop,
/// because a stopped program cannot be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStateTheKernelReports(pid: number): string | undefined { const text = readFileSync(`/proc/${pid}/stat`, 'utf8'); const afterComm = text.slice(text.lastIndexOf(')') + 2); return afterComm.split(' ')[0]; }
/// ```
fn the_state_the_kernel_reports(process: u32) -> Option<char> {
    // What:     `std::fs::read_to_string(...)` reads the whole file, and `.ok()?` answers `None` when it cannot be read
    // (a program that ended between the ask and the read).
    // Why:      An unreadable file is a program that is gone, which is not a failure of the measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryReadFile(`/proc/${pid}/stat`); if (text === undefined) return undefined;
    // ```
    let text: String = std::fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    // What:     `rfind(')')` finds the end of the program's name (which may hold spaces and brackets), and the state is
    // the first word after it.
    // Why:      Splitting the whole line would read a name holding a space as the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endOfName = text.lastIndexOf(')');
    // ```
    let end_of_the_name: usize = text.rfind(')')?;
    // What:     `text[end_of_the_name + 1..]` is where the name has ended, `.trim()` drops the space after it, and
    // `.chars().next()` takes the state letter.
    // Why:      The state is one letter, and `char` is the type of one character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(endOfName + 1).trim()[0];
    // ```
    return text[end_of_the_name + 1..].trim().chars().next();
}

/// What:
/// `fn time_the_blocking_wait(arm: &Arm, pause: u64) -> (Option<Duration>, Option<char>)` starts the arm,
/// lets it settle behind its own `exec`,
/// sends `SIGKILL`,
/// and times the blocking `wait` the crate shipped before this round.
/// Why:
/// This is the old code's wait with no bound:
/// for a program that dies on the signal it returns at once,
/// and for one the kernel is holding it returns when the kernel lets go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeTheBlockingWait(arm: Arm, pause: number): [number | undefined, string | undefined] { const child = start(arm); sleep(pause); const state = theStateTheKernelReports(child.pid); if (state === 'Z') { child.kill(); child.wait(); return [undefined, state]; } child.kill(); const started = now(); child.wait(); return [now() - started, state]; }
/// ```
fn time_the_blocking_wait(
    arm: &Arm,
    pause: u64,
) -> (Option<Duration>, Option<char>) {
    // What:     `start(arm)` is the same start the cap makes, and `mut` is needed because ending the program changes the
    // handle.
    // Why:      Both shapes have to start the program the same way, or their figures are of different programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = start(arm);
    // ```
    let mut child: Child = start(arm);
    // What:     `Duration::from_millis(pause)` gives the program time to reach its own `exec`, so the process number is
    // the tool's and not a shell's.
    // Why:      A stop sent before the `exec` measures a shell that is about to become the tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sleep(pause);
    // ```
    std::thread::sleep(Duration::from_millis(pause));
    // What:     `the_state_the_kernel_reports(child.id())` reads the state before the stop; `child.id()` is the process
    // number this start gave back, which is the number the stop is sent to.
    // Why:      A program that already ended is not a stop, and the state says so before any time is taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = theStateTheKernelReports(child.id());
    // ```
    let state: Option<char> = the_state_the_kernel_reports(child.id());
    // What:     `state == Some('Z')` is the already-ended case: the program is collected and the round answers `None`.
    // Why:      Timing a `wait` for a program that has ended would measure the reap of a zombie, not a stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === 'Z') { child.kill(); child.wait(); return [undefined, state]; }
    // ```
    if state == Some('Z') {
        let _ = child.kill();
        let _: ExitStatus = child.wait().expect("collect the program that had already ended");
        return (None, state);
    }
    // What:     `child.kill()` sends `SIGKILL`, and the result is dropped because a program that ended between the read
    // and this line answers a refusal that is not a failure of the measurement.
    // Why:      `SIGKILL` is the signal the cap sends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill('SIGKILL');
    // ```
    let _ = child.kill();
    // What:     `Instant::now()` stamps the moment the stop was sent, and the second reading after the wait gives the
    // length the wait took.
    // Why:      `Instant` is the monotonic clock, which no other program can set back under the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = Instant.now();
    // ```
    let stopped: Instant = Instant::now();
    // What:     `child.wait()` blocks until the system reports the program ended, which is the unbounded wait this round
    // replaced.
    // Why:      Its figure is what the record compares the bound against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _: ExitStatus = child.wait().expect("collect the program the stop ended");
    return (Some(stopped.elapsed()), state);
}

/// What:
/// `fn time_the_bounded_ask(arm: &Arm, pause: u64) -> (Option<Duration>, bool, Option<char>)` starts the arm,
/// sends `SIGKILL`,
/// and times the shipped bounded loop,
/// answering the time it took,
/// whether it gave up at the bound,
/// and the state the kernel reported before the stop.
/// Why:
/// The loop is the code this round ships,
/// and a round that gave up at the bound says the bound was too small for this machine,
/// which the figures have to show apart from the ones that saw the program gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeTheBoundedAsk(arm: Arm, pause: number): [number | undefined, boolean, string | undefined] { const child = start(arm); sleep(pause); const state = theStateTheKernelReports(child.id()); if (state === 'Z') { child.kill(); child.wait(); return [undefined, false, state]; } child.kill(); const started = now(); while (true) { if (now() - started >= BOUND) { child.kill(); child.wait(); return [now() - started, true, state]; } if (child.tryWait() !== undefined) return [now() - started, false, state]; sleep(GRAIN); } }
/// ```
fn time_the_bounded_ask(
    arm: &Arm,
    pause: u64,
) -> (Option<Duration>, bool, Option<char>) {
    let mut child: Child = start(arm);
    std::thread::sleep(Duration::from_millis(pause));
    let state: Option<char> = the_state_the_kernel_reports(child.id());
    if state == Some('Z') {
        let _ = child.kill();
        let _: ExitStatus = child.wait().expect("collect the program that had already ended");
        return (None, false, state);
    }
    let _ = child.kill();
    let stopped: Instant = Instant::now();
    // What:     This loop is the shipped one: the bound is read before the ask, so a clock that has already spent it
    // answers at once;
    // `child.try_wait()` asks without waiting; `std::thread::sleep(GRAIN)` is the pause between two asks.
    // Why:      Keeping the same order as `stopping_the_tool::stop_within` is what makes this figure the one a person
    // waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { if (stopped.elapsed() >= BOUND) break; if (child.tryWait() !== undefined) return [stopped.elapsed(), false, state]; sleep(GRAIN); }
    // ```
    loop {
        if stopped.elapsed() >= BOUND {
            // What:         The bound was spent without the system reporting the program gone, so the round answers
            // `true` for that and the program is stopped and collected here rather than left for ever.
            // Why:          The harness must leave no program behind, and the figure of a round that spent the bound is
            // not a figure of a stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill(); child.wait(); return [stopped.elapsed(), true, state];
            // ```
            let _ = child.kill();
            let _: ExitStatus = child.wait().expect("collect the program after the bound was spent");
            return (Some(stopped.elapsed()), true, state);
        }
        // What:     `child.try_wait()` answers `Ok(Some(status))` when the program has gone and `Ok(None)` when it has
        // not, and `.ok().flatten()` turns the first into `Some` and the second and any refusal into `None`.
        // Why:      The ask is the bounded loop's whole measurement, so it is made exactly once per pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (child.tryWait() !== undefined) return [stopped.elapsed(), false, state];
        // ```
        if child.try_wait().ok().flatten().is_some() {
            return (Some(stopped.elapsed()), false, state);
        }
        std::thread::sleep(GRAIN);
    }
}

/// What:
/// `fn print_the_figures(arm: &str, shape: &str, figures: &Figures)` prints one line block for one arm in one shape:
/// how many stops were timed,
/// the median,
/// the ninetieth and ninety-ninth percentiles,
/// the longest,
/// and the rounds counted apart.
/// Why:
/// The record quotes a count,
/// a median and the longest,
/// and the round-counted-apart figures are what says whether the numbers above them are stops at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheFigures(arm: string, shape: string, figures: Figures): void { const sorted = [...figures.times].sort((a, b) => a - b); const at = (f: number) => sorted[Math.floor(sorted.length * f)]; console.log(`${arm} ${shape}: ${sorted.length} stops, ${at(0.5)} median, ...`); }
/// ```
fn print_the_figures(
    arm: &str,
    shape: &str,
    figures: &Figures,
) {
    // What:     `figures.times.clone()` copies the list, and `.sort()` orders it from the shortest time to the longest.
    // Why:      The figures are percentiles of the list, and the record's list stays in the order the rounds ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = [...figures.times].sort((a, b) => a - b);
    // ```
    let mut sorted: Vec<Duration> = figures.times.clone();
    sorted.sort();
    // What:     `sorted.len()` is the count of stops this shape saw, and an empty list prints the two counters alone.
    // Why:      A shape that saw no stop has no median to print, and saying so is better than printing zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${arm} ${shape}: ${sorted.length} stops, ${figures.notAStop} rounds were not a stop, ${figures.inAnUninterruptibleWait} were in an uninterruptible wait`);
    // ```
    println!(
        "{arm} {shape}: {} stops, {} rounds were not a stop, {} were in an uninterruptible wait, {} spent the bound",
        sorted.len(),
        figures.not_a_stop,
        figures.in_an_uninterruptible_wait,
        figures.spent_the_bound,
    );
    if sorted.is_empty() {
        return;
    }
    // What:     `the_rank(&sorted, n, d)` picks the sample at `n/d` of the way through the list; the four figures are the
    // median (1/2), the ninetieth (9/10), the ninety-ninth (99/100) and the longest (last).
    // Why:      The record states these four so a reader can see how far the bound lies above the ordinary case and above
    // the worst one measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`  median ${ms(theRank(sorted, 1, 2))} ms, p90 ${ms(theRank(sorted, 9, 10))} ms, p99 ${ms(theRank(sorted, 99, 100))} ms, longest ${ms(sorted[sorted.length - 1])} ms`);
    // ```
    println!(
        "  median {:.4} ms, p90 {:.4} ms, p99 {:.4} ms, longest {:.4} ms",
        the_rank(&sorted, 1, 2).as_secs_f64() * 1000.0,
        the_rank(&sorted, 9, 10).as_secs_f64() * 1000.0,
        the_rank(&sorted, 99, 100).as_secs_f64() * 1000.0,
        sorted[sorted.len() - 1].as_secs_f64() * 1000.0,
    );
}

/// What:
/// `fn the_rank(sorted: &[Duration], numerator: usize, denominator: usize) -> Duration` answers the sample sitting at
/// that fraction of the way through the list.
/// Why:
/// A percentile of a finite list is `floor(len * fraction)` counted from one,
/// and stating the arithmetic once keeps the four figures of one line from disagreeing about where they came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRank(sorted: Duration[], n: number, d: number): Duration { return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * n / d))]; }
/// ```
fn the_rank(
    sorted: &[Duration],
    numerator: usize,
    denominator: usize,
) -> Duration {
    // What:     `sorted.len() * numerator / denominator` is the index the fraction lands on, and `min(len - 1, ...)`
    // keeps it inside the list for the 99th percentile of a short one.
    // Why:      An index past the end panics, and a list of one sample must answer that sample for every figure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = Math.min(sorted.length - 1, Math.floor(sorted.length * numerator / denominator));
    // ```
    let index: usize = (sorted.len() * numerator / denominator).min(sorted.len() - 1);
    // What:     `sorted[index]` is the sample at that index, copied out because `Duration` is a plain value.
    // Why:      The caller prints it, so the length of time itself is the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sorted[index];
    // ```
    return sorted[index];
}

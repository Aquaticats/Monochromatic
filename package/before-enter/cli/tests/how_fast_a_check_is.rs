//! What:
//! How much processor time one check of a typed line takes,
//! as a multiple of what a program that does nothing takes.
//! Why:
//! A shell starts this program at every Enter,
//! and the person waits for it.
//! Processor time is compared and not time on the clock:
//! a check takes a few milliseconds,
//! and on a busy computer the wait for a free processor can be longer than that,
//! which pushes a ratio by the clock towards one and hides a slowdown.
//! On 2026-12-24 this computer started `before-enter` and `true` by turns,
//! and by the clock the fastest of five starts of each read from 0.24 to 5.1 times apart.
//!
//! What:
//! `#![cfg(target_os = "linux")]` builds this file only for Linux.
//! Why:
//! The processor time of an ended program is read from `/proc`,
//! which Linux has.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'linux') process.exit(0);
//! ```
#![cfg(target_os = "linux")]

/// What:
/// `mod common;` pulls in the helpers that the tests of this program share,
/// from the folder `common` beside this file.
/// Why:
/// It makes a home folder of the test's own with rule files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as common from './common/mod.ts';
/// ```
mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Why:
/// It reads the owner's rule files and this process's own statistics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import an open file.
/// What:
/// `File` is a file that is open and closes by itself when it goes out of use.
/// Why:
/// Each program that is started reads the typed line from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// Import a borrowed path.
/// What:
/// `Path` is a file path that is only lent;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The helpers only look at the folders they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it without a shell.
/// Why:
/// Both sides of the comparison are programs that are started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the number of a running program.
/// What:
/// `rustix` is a library that calls the Linux system from Rust without unsafe code of one's own,
/// and `Pid` is the number Linux gives a program while it runs.
/// Why:
/// `waitid` is told by it which program to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `child.pid`, built in.
/// ```
use rustix::process::Pid;

/// Import which program a wait is about.
/// What:
/// `WaitId` names one program,
/// a group of programs or any of them.
/// Why:
/// This file waits for one program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitId = { pid: number };
/// ```
use rustix::process::WaitId;

/// Import the switches of a wait.
/// What:
/// `WaitIdOptions` says what is waited for and what happens to the program then.
/// Why:
/// The ended program must stay listed until its processor time is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no such wait; it takes the exit status itself.
/// ```
use rustix::process::WaitIdOptions;

/// Import the wait that can leave the ended program listed.
/// What:
/// `waitid` is the Linux call of that name.
/// The wait of the standard library cannot be told to leave the program there.
/// Why:
/// It is how the processor time of one ended program is read in nanoseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into the runtime, not reachable from TypeScript.
/// ```
use rustix::process::waitid;

/// Import where the streams of a started program go.
/// What:
/// `Stdio` says what a program reads from and writes to:
/// a file,
/// a pipe or nothing.
/// Why:
/// The typed line comes from a file,
/// and what is printed is thrown away while the programs are timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio` option of `spawnSync`.
/// ```
use std::process::Stdio;

/// What:
/// The line that is checked:
/// three commands of which a rule of the owner rewrites the last.
/// `&str` is a borrowed piece of text,
/// here built into the program;
/// its sibling `String` owns text that can change.
/// Why:
/// It takes the whole way a line can take:
/// reading the rules,
/// reading the line and rewriting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE_UNDER_TIME = 'git add --all && git commit -m "wip" && claude --yolo\n';
/// ```
const LINE_UNDER_TIME: &str = "git add --all && git commit -m \"wip\" && claude --yolo\n";

/// What:
/// Turns of each program before the first verdict.
/// `u32` is a whole number that is never negative,
/// with 32 bits;
/// its siblings are `i32`,
/// `u64` and `usize`.
/// Why:
/// The least of thirty turns is near what a start costs with nothing in the way,
/// and a count of turns is small and never negative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 30;
/// ```
const TURNS: u32 = 30;

/// What:
/// Turns of each program before a failing verdict.
/// Why:
/// A check over its bound takes more turns,
/// so one bad moment of the computer costs time and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS_AT_MOST = 90;
/// ```
const TURNS_AT_MOST: u32 = 90;

/// What:
/// Most processor time a check may take,
/// as a multiple of what `true` takes.
/// `f64` is the number with a fraction,
/// the same kind of number TS has;
/// its sibling `f32` is less exact.
/// Why:
/// One and a half times the highest ratio measured on unchanged code,
/// rounded up to a half.
/// Measured 2026-12-24 (Linux workstation,
/// load average 55 to 95 on 30 threads):
/// 2.65 to 5.37 over seventeen runs,
/// fifteen of this test alone and two with the whole test suite beside it.
/// Measured 2026-12-25 (rented Beam machine,
/// the program before it posted notifications itself):
/// 7.69 to 8.21 over four runs,
/// which is the highest and sets the bound.
/// With the notification crate linked in,
/// the same machine gave 8.30 to 8.54 in turns with those runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DOING_NOTHING = 12.5;
/// ```
const MOST_TIMES_DOING_NOTHING: f64 = 12.5;

/// What:
/// Starts one program with the typed line on its input,
/// waits for it to end,
/// and answers the nanoseconds of processor time it used.
/// `&Path` lends a path without handing it over.
/// `&[&str]` lends a list of pieces of text of any length.
/// `u64` is a whole number with 64 bits;
/// its sibling `u32` holds too little for nanoseconds.
/// Why:
/// The check and `true` are started exactly alike.
/// The time is read after the program ended and before this process takes its exit status,
/// while Linux still has its count,
/// which is in nanoseconds.
/// The program runs on one thread;
/// the time of further threads would be missing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfATurn(program: string, args: string[], home: string): number
/// ```
fn processor_time_of_a_turn(
    program: &str,
    arguments: &[&str],
    home: &Path,
) -> u64 {
    // What:     `File::open(...)` opens the file for reading; `.expect("...")` takes it out of
    //           the `Result` or ends the test with that message. `home.join("line")` is the path
    //           of `line` inside `home`.
    // Why:      Each start reads the line from its beginning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = openSync(join(home, 'line'), 'r');
    // ```
    let line: File = File::open(home.join("line")).expect("open the typed line");
    // What:     `Command::new(program).args(arguments)` describes the program and its words.
    //           `.env(name, value)` sets one variable. `Stdio::from(line)` hands the open file
    //           over as the program's input, and `Stdio::null()` throws output away.
    //           `.spawn()` starts it and answers a handle to the running program.
    //           `mut` lets the handle change, which waiting for it does.
    // Why:      The same folders for both sides, so neither reads this account's rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, arguments, { stdio: [line, 'ignore', 'ignore'], env });
    // ```
    let mut child = Command::new(program)
        .args(arguments)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env_remove("BEFORE_ENTER")
        .stdin(Stdio::from(line))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a program");
    // What:     `waitid` waits until the program has ended. `WaitId::Pid(...)` says which one,
    //           by its process number. `EXITED | NOWAIT` are two switches joined with `|`:
    //           wait for its end, and leave it there for a later wait.
    // Why:      Its count of processor time is read while the ended program is still listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await endedButNotYetReaped(child.pid);
    // ```
    waitid(
        WaitId::Pid(Pid::from_child(&child)),
        WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
    )
    .expect("wait for the program to end");
    // What:     `format!` builds a text with the number in it. `fs::read_to_string` answers the
    //           file's text, as a `String` that owns it.
    // Why:      The first number of `schedstat` is the nanoseconds the program ran on a processor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts = readFileSync(`/proc/${child.pid}/schedstat`, 'utf8');
    // ```
    let counts: String = fs::read_to_string(format!("/proc/{}/schedstat", child.id()))
        .expect("read the processor time of the program");
    // What:     `.wait()` takes the exit status and removes the ended program.
    //           `assert!` ends the test with the message when the condition is false.
    // Why:      A program that fails at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(status === 0);
    // ```
    let ended = child.wait().expect("take the exit status");
    assert!(ended.success(), "{program} ended with {ended}");
    // What:     `split_whitespace().next()` is the first word, or `None`; `and_then` turns a word
    //           into a number with `parse`, whose failure `.ok()` makes `None` too.
    //           `return` hands the number to the caller.
    // Why:      A text that does not start with a number is not the file this reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(counts.split(' ')[0]);
    // ```
    return counts
        .split_whitespace()
        .next()
        .and_then(|first: &str| {
            return first.parse::<u64>().ok();
        })
        .expect("the counts start with a number");
}

/// What:
/// Takes turns of the check and of `true` until there are `turns` of each,
/// keeping the least time of each side in the two numbers it is handed.
/// `&mut u64` lends a number so that it can be changed.
/// Why:
/// What a busy computer adds to a turn is only ever time,
/// so the least turn is the nearest to what the program itself costs.
/// Which of the two goes first alternates,
/// so neither always runs in the wake of the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTurns(from: number, turns: number, home: string, least: { check: number; nothing: number }): void
/// ```
fn take_turns(
    from: u32,
    turns: u32,
    home: &Path,
    check_least: &mut u64,
    nothing_least: &mut u64,
) {
    // What:     `env!("CARGO_BIN_EXE_before-enter")` is the path of the built program, which
    //           cargo puts into this test while building it.
    // Why:      The test times the program that was built with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = new URL('../target/release/before-enter', import.meta.url).pathname;
    // ```
    let program: &str = env!("CARGO_BIN_EXE_before-enter");
    // What:     `&["check", "--shell=bash"]` lends a list of two words.
    // Why:      It is what the shell hook runs, without the question on the terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const check = ['check', '--shell=bash'];
    // ```
    let check: &[&str] = &["check", "--shell=bash"];
    // What:     `from..turns` counts from `from` up to but without `turns`.
    // Why:      A second call goes on where the first stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let turn = from; turn < turns; turn += 1) { ... }
    // ```
    for turn in from..turns {
        // What:     `%` is the remainder; an even turn starts with `true`.
        //           `*check_least` reaches the number behind the `&mut`, and `.min(x)` answers
        //           the smaller of the two.
        // Why:      The two sides take the first place by turns, and only the least time is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // least.check = Math.min(least.check, processorTimeOfATurn(program, check, home));
        // ```
        if turn % 2 == 0 {
            *nothing_least =
                (*nothing_least).min(processor_time_of_a_turn("/usr/bin/true", &[], home));
            *check_least = (*check_least).min(processor_time_of_a_turn(program, check, home));
        } else {
            *check_least = (*check_least).min(processor_time_of_a_turn(program, check, home));
            *nothing_least =
                (*nothing_least).min(processor_time_of_a_turn("/usr/bin/true", &[], home));
        }
    }
}

/// What:
/// `#[test]` registers the function as a test case.
/// The test fails when a check of a line with the owner's rules takes more than the bound.
/// Why:
/// A slower check is a slower Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a check costs little beside a program that does nothing', () => { ... });
/// ```
#[test]
fn a_check_costs_little_beside_a_program_that_does_nothing() {
    // What:     `common::scratch()` makes an empty folder that is removed when `home` goes
    //           out of use. `::` picks `scratch` out of `common`.
    // Why:      The home of this test holds the rules, the typed line and nothing of the account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using home = common.scratch();
    // ```
    let home = common::scratch();
    // What:     `home.path().join(...)` is a path inside the folder, as a `PathBuf` that owns it.
    //           `create_dir_all` makes it and every folder above it.
    // Why:      This is where the program looks for rule files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules = join(home.path, 'config/monochromatic-dev/before-enter');
    // mkdirSync(rules, { recursive: true });
    // ```
    let rules = home.path().join("config/monochromatic-dev/before-enter");
    fs::create_dir_all(&rules).expect("make the rule folder");
    // What:     `fs::read_dir` walks the entries of a folder, each a `Result`.
    //           `concat!` and `env!` join the crate's folder and the rest of the path while building.
    // Why:      The owner's own rule files are what the check reads at every Enter here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of readdirSync(fixtures)) copyFileSync(join(fixtures, name), join(rules, name));
    // ```
    for entry in fs::read_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/owner-rules"
    ))
    .expect("list the owner's rule files")
    {
        // What:     `.expect` takes the entry out of its `Result`; `.path()` and
        //           `.file_name()` are its full path and its name.
        // Why:      Each file is copied under its own name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // copyFileSync(entry.path, join(rules, entry.name));
        // ```
        let file = entry.expect("read a rule file's entry");
        fs::copy(file.path(), rules.join(file.file_name())).expect("copy a rule file");
    }
    // What:     `fs::write` puts the text into the file.
    // Why:      The programs read the typed line from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(home.path, 'line'), LINE_UNDER_TIME);
    // ```
    fs::write(home.path().join("line"), LINE_UNDER_TIME).expect("write the typed line");
    // What:     `common::run_cli_in_home` runs the program once and keeps what it printed.
    //           `&[...]` lends lists; `common::stdout_text` reads the output as text.
    // Why:      A check that read no rule would be quick and would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(runCli(['check', '--shell=bash'], line, home).stdout.includes('--dangerously-skip-permissions'));
    // ```
    let once = common::run_cli_in_home(
        &["check", "--shell=bash"],
        LINE_UNDER_TIME,
        home.path(),
        &[],
    );
    assert!(
        common::stdout_text(&once).contains("--dangerously-skip-permissions"),
        "the owner's rules did not rewrite the line: {once:?}"
    );
    // What:     `mut` marks a variable that changes. `u64::MAX` is the largest number a `u64` holds.
    // Why:      Any first turn is less than it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let checkLeast = Number.POSITIVE_INFINITY;
    // let nothingLeast = Number.POSITIVE_INFINITY;
    // ```
    let mut check_least: u64 = u64::MAX;
    let mut nothing_least: u64 = u64::MAX;
    // What:     `&mut check_least` lends the number so the function can lower it.
    // Why:      The first verdict is over these turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // takeTurns(0, TURNS, home, least);
    // ```
    take_turns(0, TURNS, home.path(), &mut check_least, &mut nothing_least);
    // What:     `as f64` turns a whole number into one with a fraction.
    //           `max(1)` keeps the divisor from being nought.
    // Why:      The ratio of the two is what the bound is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ratio = checkLeast / Math.max(nothingLeast, 1);
    // ```
    let mut ratio: f64 = check_least as f64 / nothing_least.max(1) as f64;
    if ratio > MOST_TIMES_DOING_NOTHING {
        take_turns(
            TURNS,
            TURNS_AT_MOST,
            home.path(),
            &mut check_least,
            &mut nothing_least,
        );
        ratio = check_least as f64 / nothing_least.max(1) as f64;
    }
    // What:     `println!` prints a line; `{ratio:.2}` puts the number there with two decimals.
    // Why:      Every run leaves its ratio in the log, so a bound can be set again from those lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`a check took ${ratio.toFixed(2)} times what true took`);
    // ```
    println!(
        "speed: a check took {ratio:.2} times the processor time of true, at most {MOST_TIMES_DOING_NOTHING} allowed: \
         {check_least} and {nothing_least} nanoseconds"
    );
    assert!(
        ratio <= MOST_TIMES_DOING_NOTHING,
        "a check took {ratio:.2} times the processor time of true, at most {MOST_TIMES_DOING_NOTHING} allowed"
    );
}

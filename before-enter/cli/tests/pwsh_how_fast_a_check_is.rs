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

use monochromatic_empty_home as _;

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

/// Import the comparison of two programs.
/// What:
/// `compare_two_programs` lets a subject and a control take turns,
/// the control twice in each round,
/// and judges how many times the one took the other.
/// It is from the repository's own crate for comparing programs by turns,
/// `package/speed-comparison-in-turns/core-rust`.
/// Why:
/// The check is the subject and `true` the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;

/// Import how many rounds are taken.
/// What:
/// `Rounds` says how many rounds warm up,
/// how many count before the first verdict and how many at most.
/// Why:
/// The counts are this test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rounds } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;

/// Import which program takes a turn.
/// What:
/// `Side` is the subject or the control.
/// Why:
/// A turn is asked for by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Side } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;

/// Import what takes a turn.
/// What:
/// `TimeASide` is the interface of anything that runs the program of a side once and answers its time.
/// Why:
/// This file knows how to start the two programs and read their processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimeASide } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;

/// Import what a subject is held to.
/// What:
/// `Bounds` holds the figure compared,
/// the bound and how far the control may differ from itself.
/// Why:
/// The limits of a check are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;

/// Import the figure of a side.
/// What:
/// `Figure` says which turn stands for an arm:
/// the fastest or the middle one.
/// Why:
/// The fastest turn is the nearest to what the program itself costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;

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

/// Import a span of time.
/// What:
/// `Duration` is an amount of time,
/// from nanoseconds up.
/// Why:
/// A turn answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of nanoseconds.
/// ```
use std::time::Duration;

/// Import an owned path.
/// What:
/// `PathBuf` is a file path that owns its text;
/// its sibling `Path` is only lent.
/// Why:
/// The two programs keep the home folder for all their turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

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
/// `usize` is a whole number that is never negative,
/// sized for counting;
/// its siblings are `u32` and `u64`.
/// Why:
/// The least of thirty turns is near what a start costs with nothing in the way,
/// and the comparison counts its rounds in this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 30;
/// ```
const TURNS: usize = 30;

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
const TURNS_AT_MOST: usize = 90;

/// What:
/// How far the two arms of `true` may differ before a run says nothing about the check.
/// Why:
/// The fastest of thirty turns or more is compared,
/// which a busy moment barely moves.
/// Measured 2026-12-25 (rented Google Cloud machine,
/// 8 processors,
/// with nothing else to do):
/// the two arms differed by 0 to 6 percent over eight runs.
/// A quarter is four times the most of those,
/// and half of what the bound of a check leaves above the highest reading it was set from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_TRUE = 1.25;
/// ```
const MOST_SPREAD_OF_TRUE: f64 = 1.25;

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
/// The two programs that take turns,
/// and the home both run in.
/// Why:
/// A turn of either side needs that home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACheckAndTrue = { home: string };
/// ```
struct ACheckAndTrue {
    /// The folder with the rule files and the typed line.
    home: PathBuf,
}

/// What:
/// `impl TimeASide for ACheckAndTrue` gives the value the method the comparison asks for.
/// Why:
/// The subject is the check and the control is `true`,
/// started exactly alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ACheckAndTrue implements TimeASide { time(side: Side): number }
/// ```
impl TimeASide for ACheckAndTrue {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `env!("CARGO_BIN_EXE_before-enter")` is the path of the built program, which
        //           cargo puts into this test while building it. `&["check", "--shell=pwsh"]` lends a
        //           list of two words; `&[]` lends an empty one. `(a, b)` is a pair.
        // Why:      The test times the program that was built with it, as the shell hook runs it,
        //           without the question on the terminal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [program, args] = side === 'subject' ? [builtProgram, ['check', '--shell=pwsh']] : ['/usr/bin/true', []];
        // ```
        let (program, arguments): (&str, &[&str]) = if side == Side::Subject {
            (
                env!("CARGO_BIN_EXE_before-enter"),
                &["check", "--shell=pwsh"],
            )
        } else {
            ("/usr/bin/true", &[])
        };
        // What:     `Duration::from_nanos` makes a span of that many nanoseconds. `&self.home` lends the path.
        // Why:      The comparison takes spans of time; this one is processor time and not time on the clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return processorTimeOfATurn(program, args, this.home);
        // ```
        return Duration::from_nanos(processor_time_of_a_turn(program, arguments, &self.home));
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
    // assert(runCli(['check', '--shell=pwsh'], line, home).stdout.includes('--dangerously-skip-permissions'));
    // ```
    let once = common::run_cli_in_home(
        &["check", "--shell=pwsh"],
        LINE_UNDER_TIME,
        home.path(),
        &[],
    );
    assert!(
        common::stdout_text(&once).contains("--dangerously-skip-permissions"),
        "the owner's rules did not rewrite the line: {once:?}"
    );
    // What:     `ACheckAndTrue { ... }` makes the value; `.to_path_buf()` copies the lent path into an owned one.
    //           `mut` lets the comparison change it.
    // Why:      The comparison asks it for turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = new ACheckAndTrue(home.path);
    // ```
    let mut programs: ACheckAndTrue = ACheckAndTrue {
        home: home.path().to_path_buf(),
    };
    // What:     `&mut programs` lends the value so that it can be changed. `Rounds { ... }` and
    //           `Bounds { ... }` make records; `.expect_within` prints every number and stops the test
    //           unless the check is within its bound.
    // Why:      The verdict, and in every run's log the numbers it was made from, so a bound can be set
    //           again from those lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(programs, rounds, bounds).expectWithin('a PowerShell check against true, processor time');
    // ```
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 0,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DOING_NOTHING,
            most_control_spread: MOST_SPREAD_OF_TRUE,
        },
    )
    .expect_within("speed: a PowerShell check against true, processor time");
}

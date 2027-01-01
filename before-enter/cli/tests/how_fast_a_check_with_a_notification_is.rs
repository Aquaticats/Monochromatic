//! What:
//! How long the shell waits for a check whose rule asks for a notification,
//! with the desktop answering,
//! silent and missing,
//! beside the same check of a rule that only prints,
//! by turns.
//! Why:
//! A person waits at the prompt:
//! posting may add the start of one process and never a wait for the desktop.
//!
//! When the variable `BEFORE_ENTER_COMPARE_WITH` holds the path of another build of this program,
//! that build takes turns too and its times are printed,
//! which is how two versions are compared on one machine.
//!
//! What:
//! `#![cfg(target_os = "linux")]` builds this file only for Linux.
//! Why:
//! The desktop is played on a private D-Bus.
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

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Why:
/// It writes the typed line that each run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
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
/// The helpers only look at the folders and programs they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow;
/// its sibling `Path` is only lent.
/// Why:
/// The paths of the programs under time are kept in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it without a shell.
/// Why:
/// Every timed turn is one start of the program under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import where a started program reads from.
/// What:
/// `Stdio` says what a program reads from and writes to:
/// a file,
/// a pipe or nothing.
/// Why:
/// The typed line comes from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio` option of `spawnSync`.
/// ```
use std::process::Stdio;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in.
/// Why:
/// What is measured and what is allowed are lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// ```
use std::time::Duration;

/// Import the stopwatch.
/// What:
/// `Instant` is a moment on a clock that only runs forward;
/// its sibling `SystemTime` is the time of day.
/// Why:
/// The person waits by the clock,
/// so the clock is what is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// Import the longest one step on the bus may take.
/// What:
/// A length of time that the notification crate gives every single exchange over D-Bus.
/// Why:
/// The bound of this test is a small part of it,
/// so a check that waited for a silent desktop fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DBUS_STEP_BOUND } from '@monochromatic-dev/desktop-notification';
/// ```
use monochromatic_desktop_notification::linux::dbus_step_bound::DBUS_STEP_BOUND;

/// Import the record of the calls.
/// What:
/// `Calls` is the list of the notifications the stand-in was sent.
/// Why:
/// Its length says when a notification has arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Calls = Call[];
/// ```
use monochromatic_desktop_notification::linux::recording_server::Calls;

/// Import the private message bus.
/// What:
/// `PrivateBus` is a `dbus-daemon` of the test's own that ends with the test.
/// Why:
/// No test may reach the desktop of whoever runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivateBus } from '@monochromatic-dev/desktop-notification/testing';
/// ```
use monochromatic_desktop_notification::linux::recording_server::PrivateBus;

/// A rule that only prints.
const PRINTS_ONLY: &str =
    r#"{"rules":[{"name":"notifier","when":"^echo(?:\\s|$)","warn":"look up"}]}"#;

/// The same rule asking for a notification too.
const NOTIFIES: &str =
    r#"{"rules":[{"name":"notifier","when":"^echo(?:\\s|$)","warn":"look up","notify":true}]}"#;

/// Turns of each program and rule with each desktop.
const TURNS: usize = 30;

/// What:
/// Starts one check,
/// waits until it has ended and closed both its outputs,
/// which is what the shell's hook waits for,
/// and gives how long that took.
/// Why:
/// This is the time a person waits at the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeOneCheck(program: string, home: string, address: string): number
/// ```
fn time_one_check(
    program: &Path,
    home: &Path,
    address: &str,
) -> Duration {
    // What:     `File::open` opens the typed line; `.expect` takes it out of the `Result`.
    // Why:      Each start reads the line from its beginning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = openSync(join(home, 'line'), 'r');
    // ```
    let line: File = File::open(home.join("line")).expect("open the typed line");
    // What:     `Command::new(program)` describes the program, `.env` sets one variable,
    //           and `.output()` starts it, collects both outputs and waits.
    // Why:      A process that kept one of the outputs open would be waited for here, as in a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnSync(program, ['check', '--shell=bash'], { env, input });
    // ```
    let started: Instant = Instant::now();
    let output = Command::new(program)
        .args(["check", "--shell=bash"])
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("DBUS_SESSION_BUS_ADDRESS", address)
        .env_remove("BEFORE_ENTER")
        .stdin(Stdio::from(line))
        .output()
        .expect("run the check");
    let waited: Duration = started.elapsed();
    // `assert!` ends the test with the message when the condition is false.
    assert!(
        common::stdout_text(&output).contains("look up"),
        "the check did not warn: {output:?}"
    );
    return waited;
}

/// How many notifications the stand-in has been sent;
/// none where there is no stand-in.
fn arrived(calls: Option<&Calls>) -> usize {
    return calls.map_or(0, |list| {
        return list.lock().expect("the recorded calls").len();
    });
}

/// What:
/// The least and the middle of some times,
/// in milliseconds,
/// worded for the log.
/// `&mut [Duration]` lends the items of a list so that they can be sorted where they are;
/// its sibling `Vec<Duration>` owns them.
/// Why:
/// The least is the cost with nothing in the way,
/// and the middle what a person usually meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worded = (times: number[]) => `least ${Math.min(...times)} ms, middle ${median(times)} ms`;
/// ```
fn worded(times: &mut [Duration]) -> String {
    times.sort();
    return format!(
        "least {:.2} ms, middle {:.2} ms",
        times[0].as_secs_f64() * 1000.0,
        times[times.len() / 2].as_secs_f64() * 1000.0
    );
}

/// What:
/// `#[test]` registers the function as a test case.
/// The test fails when a notifying check makes the shell wait noticeably longer than a printing one.
/// Why:
/// A slower check is a slower Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('asking for a notification does not make the shell wait for the desktop', () => { ... });
/// ```
#[test]
fn asking_for_a_notification_does_not_make_the_shell_wait_for_the_desktop() {
    // This build, and the other one when the variable names it.
    let mut builds: Vec<(&str, PathBuf)> = vec![(
        "this build",
        PathBuf::from(env!("CARGO_BIN_EXE_before-enter")),
    )];
    if let Some(other) = std::env::var_os("BEFORE_ENTER_COMPARE_WITH") {
        builds.push(("other build", PathBuf::from(other)));
    }
    // What:     One home for each of the two rules, each with the typed line in a file.
    //           `map` makes one from each text of rules.
    // Why:      The two sides differ in the rule and in nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homes = [PRINTS_ONLY, NOTIFIES].map(homeWithRules);
    // ```
    let homes = [PRINTS_ONLY, NOTIFIES].map(|rules| {
        let (home, _folder) = common::home_with_rules(&[("r.jsonc", rules)]);
        fs::write(home.path().join("line"), "echo hi\n").expect("write the typed line");
        return home;
    });
    for desktop in ["answering", "silent", "missing"] {
        // The bus lives until the end of this turn of the loop, which ends what still waits on it.
        let bus: PrivateBus = PrivateBus::start();
        let service = match desktop {
            "answering" => Some(bus.serve_notifications(Duration::ZERO)),
            "silent" => Some(bus.serve_notifications(DBUS_STEP_BOUND.saturating_mul(20))),
            _ => None,
        };
        let address: String = if service.is_some() {
            bus.address.clone()
        } else {
            format!("unix:path={}", homes[0].path().join("no-bus").display())
        };
        // One list of times for each build and rule, and one for when the notification arrived.
        let subjects: usize = builds.len() * homes.len();
        let mut waits: Vec<Vec<Duration>> = vec![Vec::new(); subjects];
        let mut arrivals: Vec<Vec<Duration>> = vec![Vec::new(); subjects];
        for turn in 0..TURNS {
            for place in 0..subjects {
                // Who goes first moves on by one each turn, so nobody always follows the same one.
                let subject: usize = (turn + place) % subjects;
                let (_, program) = &builds[subject / homes.len()];
                let rule: usize = subject % homes.len();
                let calls: Option<&Calls> = service.as_ref().map(|(_, calls)| return calls);
                let before: usize = arrived(calls);
                let started: Instant = Instant::now();
                waits[subject].push(time_one_check(program, homes[rule].path(), &address));
                // Only a desktop that answers records every notification as it comes.
                if desktop == "answering" && rule == 1 {
                    while arrived(calls) == before && started.elapsed() < DBUS_STEP_BOUND {
                        std::thread::sleep(Duration::from_micros(100));
                    }
                    assert!(arrived(calls) > before, "no notification arrived");
                    arrivals[subject].push(started.elapsed());
                }
            }
        }
        for (number, (build, _)) in builds.iter().enumerate() {
            for (rule, label) in ["prints only", "notifies"].iter().enumerate() {
                let subject: usize = number * homes.len() + rule;
                println!(
                    "speed: {desktop} desktop, {build}, a rule that {label}: the shell waited {}",
                    worded(&mut waits[subject])
                );
                if !arrivals[subject].is_empty() {
                    println!(
                        "speed: {desktop} desktop, {build}: the notification had arrived {} after the start",
                        worded(&mut arrivals[subject])
                    );
                }
            }
        }
        // The lists are sorted by now, so the first of each is its least.
        let added: Duration = waits[1][0].saturating_sub(waits[0][0]);
        assert!(
            added < DBUS_STEP_BOUND / 10,
            "with a {desktop} desktop a notification made the shell wait {added:?} longer"
        );
    }
}

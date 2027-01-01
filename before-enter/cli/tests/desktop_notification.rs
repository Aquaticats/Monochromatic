//! What:
//! A rule with `notify` posts to the desktop's notification service on a channel of its own,
//! the shell is answered without waiting for the desktop,
//! and the reason a notification could not be shown is written down.
//! Why:
//! A person waits at the prompt while this program runs,
//! and a desktop can be slow,
//! silent or missing.
//!
//! What:
//! `#![cfg(target_os = "linux")]` builds this file only for Linux.
//! Why:
//! The notification service is reached over D-Bus,
//! which these tests play on a private bus.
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
/// It makes a home folder of the test's own with rule files in it,
/// and runs the program there.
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
/// The tests read the files the program wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import a borrowed path.
/// What:
/// `Path` is a file path that is only lent;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The helpers only look at the home folder of a test.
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
/// The paths of the program's files are put together here and kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it without a shell.
/// Why:
/// One test makes a pipe file with the program `mkfifo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// Why:
/// The tests look at the answer the shell's hook would read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in,
/// so seconds cannot be taken for milliseconds.
/// Why:
/// The waits of these tests are lengths of time.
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
/// The tests time how long the shell waits.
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
/// A check that waited for a silent desktop would take at least this long,
/// so the bounds of these tests are measured against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DBUS_STEP_BOUND } from '@monochromatic-dev/desktop-notification';
/// ```
use monochromatic_desktop_notification::linux::dbus_step_bound::DBUS_STEP_BOUND;

/// Import the expiry that leaves the time to the server.
/// What:
/// The number a `Notify` call carries when the server decides how long the notification shows.
/// Why:
/// The warning is shown for as long as the desktop shows notifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPIRY_SERVER_DEFAULT = -1;
/// ```
use monochromatic_desktop_notification::linux::EXPIRY_SERVER_DEFAULT;

/// Import what the recording service saw.
/// What:
/// `Arrived` is one thing that reached the stand-in for Plasma:
/// a question,
/// a signal or a notification.
/// Why:
/// One test asks whether the channel was there before the notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrived = { kind: 'notify'; watchedFileWasThere: boolean } | { kind: 'other' };
/// ```
use monochromatic_desktop_notification::linux::recording_server::Arrived;

/// Import how the recording service misbehaves.
/// What:
/// `Behavior` says how long the stand-in waits before it answers and how many calls it refuses.
/// Why:
/// One test needs a desktop that refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Behavior = { delayMs: number; refuseFirst: number };
/// ```
use monochromatic_desktop_notification::linux::recording_server::Behavior;

/// Import the record of the calls.
/// What:
/// `Calls` is the list of the notifications the stand-in was sent,
/// shared between its thread and the test.
/// Why:
/// The tests read what the program posted.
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

/// A rule that warns about `echo` and asks for a notification.
const NOTIFY_RULE: &str =
    r#"{"rules":[{"name":"notifier","when":"^echo(?:\\s|$)","warn":"look up","notify":true}]}"#;

/// Two rules with a notification each:
/// one for the line a test explains and one for the line it checks.
const TWO_RULES: &str = r#"{"rules":[
    {"name":"explained","when":"^printf(?:\\s|$)","warn":"only explained","notify":true},
    {"name":"notifier","when":"^echo(?:\\s|$)","warn":"look up","notify":true},
    {"name":"second","when":"^echo(?:\\s|$)","warn":"and here","notify":true}
]}"#;

/// The answer the hook reads for `echo hi` under the rule of `NOTIFY_RULE`.
const ANSWER: &str = "run 1\nbefore-enter: rule \"notifier\": look up\necho hi\n";

/// The longest a test waits for the process that posts.
/// The crate bounds each step on the bus and a post takes fewer steps than this,
/// so only a fault reaches it.
const LONGEST_WAIT_OF_A_TEST: Duration = DBUS_STEP_BOUND.saturating_mul(6);

/// Longer than every wait of a test,
/// for a desktop that stays silent.
const SILENCE: Duration = LONGEST_WAIT_OF_A_TEST.saturating_mul(2);

/// What:
/// Checks `echo hi` in `home` with the desktop at `address`.
/// `&str` is a borrowed text.
/// Why:
/// Every test starts the program the way a hook does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function check(home: string, address: string): SpawnSyncReturns<Buffer>
/// ```
fn check_on(
    home: &Path,
    address: &str,
) -> Output {
    return common::run_cli_in_home(
        &["check", "--shell=bash"],
        "echo hi",
        home,
        &[("DBUS_SESSION_BUS_ADDRESS", address)],
    );
}

/// What:
/// Looks again and again until `look` finds something,
/// and gives it.
/// `<T>` is the type of what is found,
/// chosen by the caller.
/// `impl Fn() -> Option<T>` is "a function that gives the thing or nothing".
/// Why:
/// The notification is posted by a process of its own,
/// which may still be running when the check has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function untilFound<T>(look: () => T | undefined): Promise<T>
/// ```
fn until_found<T>(look: impl Fn() -> Option<T>) -> T {
    let started: Instant = Instant::now();
    while started.elapsed() < LONGEST_WAIT_OF_A_TEST {
        // What:     `if let Some(found)` runs the block when `look` found something.
        // Why:      The first finding is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = look(); if (found !== undefined) return found;
        // ```
        if let Some(found) = look() {
            return found;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // `panic!` ends the test as failed with this message.
    panic!("nothing was found within {LONGEST_WAIT_OF_A_TEST:?}");
}

/// What:
/// The titles of the notifications the stand-in has been sent,
/// in an order that does not depend on
/// which of two processes was first.
/// Why:
/// Two warnings of one line are posted side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const titles = calls.map((call) => call.summary).sort();
/// ```
fn titles(calls: &Calls) -> Vec<String> {
    // `.lock()` waits for the list the service's thread writes; `.iter().map(..).collect()` is TS's `.map`.
    let mut made: Vec<String> = calls
        .lock()
        .expect("the recorded calls")
        .iter()
        .map(|call| return call.summary.clone())
        .collect();
    made.sort();
    return made;
}

/// Where the program writes why the last notification could not be shown.
fn failure_log(home: &Path) -> PathBuf {
    return home.join("state/monochromatic-dev/before-enter/last-notification-failure.log");
}

/// The reason the program wrote down,
/// once the whole line of it is there.
fn written_reason(home: &Path) -> String {
    return until_found(|| {
        // `.ok()` turns "cannot be read yet" into nothing; `.filter` keeps only a finished line.
        return fs::read_to_string(failure_log(home))
            .ok()
            .filter(|text| return text.ends_with('\n'));
    });
}

/// The words,
/// the channel and the urgency of a warning,
/// and a pop-up that stays on.
#[test]
fn a_rule_with_notify_posts_on_the_shell_line_check_channel() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", NOTIFY_RULE)]);
    let bus: PrivateBus = PrivateBus::start();
    let channel_file: PathBuf = home
        .path()
        .join("data/knotifications6/monochromatic-shell-line-check.notifyrc");
    // The stand-in says it is Plasma, so the channel is created, and looks for its file at each notification.
    let (_service, calls, arrivals) = bus.serve_as_plasma(channel_file.clone());
    let output: Output = check_on(home.path(), &bus.address);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), ANSWER);
    let call = until_found(|| return calls.lock().expect("the recorded calls").first().cloned());
    assert_eq!(call.app_name, "before-enter");
    assert_eq!(call.summary, "before-enter: notifier");
    assert_eq!(call.body, "before-enter: rule \"notifier\": look up");
    assert_eq!(
        call.channel.as_deref(),
        Some("monochromatic-shell-line-check")
    );
    // `Some(1)` is the urgency byte of a normal notification.
    assert_eq!(call.urgency, Some(1));
    assert_eq!(call.expire_timeout, EXPIRY_SERVER_DEFAULT);
    assert!(call.actions.is_empty(), "{:?}", call.actions);
    let written: String = fs::read_to_string(&channel_file).expect("the channel's file");
    assert!(written.contains("Name=Shell line check\n"), "{written}");
    // It pops up as it did: nothing switches the channel's pop-up off.
    assert!(!home.path().join("config/plasmanotifyrc").exists());
    let seen = arrivals.lock().expect("the arrivals").clone();
    assert!(
        seen.contains(&Arrived::Notify {
            watched_file_was_there: true
        }),
        "{seen:?}"
    );
}

/// `explain` is for trying a rule,
/// and two rules that match one line warn twice.
#[test]
fn check_posts_each_warning_and_explain_posts_none() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", TWO_RULES)]);
    let bus: PrivateBus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let explained: Output = common::run_cli_in_home(
        &["explain", "--shell=bash"],
        "printf hi",
        home.path(),
        &[("DBUS_SESSION_BUS_ADDRESS", &bus.address)],
    );
    assert_eq!(explained.status.code(), Some(0));
    assert_eq!(check_on(home.path(), &bus.address).status.code(), Some(0));
    until_found(|| return (titles(&calls).len() >= 2).then_some(()));
    assert_eq!(
        titles(&calls),
        ["before-enter: notifier", "before-enter: second"]
    );
}

/// A desktop that never answers must not hold the prompt,
/// and the process that posts must end.
#[test]
fn a_silent_desktop_does_not_hold_the_shell_and_the_reason_is_written() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", NOTIFY_RULE)]);
    let bus: PrivateBus = PrivateBus::start();
    let (_service, _calls) = bus.serve_notifications(SILENCE);
    let started: Instant = Instant::now();
    let output: Output = check_on(home.path(), &bus.address);
    let answered_after: Duration = started.elapsed();
    assert_eq!(common::stdout_text(&output), ANSWER);
    assert!(common::stderr_text(&output).is_empty());
    assert!(
        answered_after < DBUS_STEP_BOUND,
        "the shell waited {answered_after:?} for a silent desktop"
    );
    let reason: String = written_reason(home.path());
    assert!(reason.contains("before-enter: notifier"), "{reason}");
    assert!(reason.contains("no answer in time"), "{reason}");
    // The process that posts did wait for the desktop, one step on the bus.
    assert!(
        started.elapsed() >= DBUS_STEP_BOUND,
        "{:?}",
        started.elapsed()
    );
}

/// A shell on a machine without a desktop goes on as before.
#[test]
fn a_missing_desktop_changes_nothing_but_writes_the_reason() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", NOTIFY_RULE)]);
    let address: String = format!("unix:path={}", home.path().join("no-bus").display());
    let output: Output = check_on(home.path(), &address);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), ANSWER);
    assert!(common::stderr_text(&output).is_empty());
    let reason: String = written_reason(home.path());
    assert!(reason.contains("no notification service"), "{reason}");
}

/// A server can say no.
#[test]
fn a_refused_notification_writes_the_reason() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", NOTIFY_RULE)]);
    let bus: PrivateBus = PrivateBus::start();
    let (_service, _calls) = bus.serve_notifications_with(Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    });
    let output: Output = check_on(home.path(), &bus.address);
    assert_eq!(common::stdout_text(&output), ANSWER);
    let reason: String = written_reason(home.path());
    assert!(reason.contains("refused on purpose"), "{reason}");
}

/// The crate bounds each step on the bus,
/// and the process as a whole has a bound for everything else:
/// here a channel file that is a pipe nobody writes into,
/// so that reading it never ends.
#[test]
fn a_post_that_hangs_outside_the_bus_is_ended() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", NOTIFY_RULE)]);
    let channels: PathBuf = home.path().join("data/knotifications6");
    fs::create_dir_all(&channels).expect("make the channel folder");
    let made = Command::new("mkfifo")
        .arg(channels.join("monochromatic-shell-line-check.notifyrc"))
        .status()
        .expect("run mkfifo");
    assert!(made.success(), "mkfifo ended with {made}");
    let bus: PrivateBus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let started: Instant = Instant::now();
    let output: Output = check_on(home.path(), &bus.address);
    assert_eq!(common::stdout_text(&output), ANSWER);
    assert!(
        started.elapsed() < DBUS_STEP_BOUND,
        "{:?}",
        started.elapsed()
    );
    let reason: String = written_reason(home.path());
    assert!(reason.contains("did not end within"), "{reason}");
    assert!(
        started.elapsed() >= DBUS_STEP_BOUND,
        "{:?}",
        started.elapsed()
    );
    assert!(titles(&calls).is_empty());
}

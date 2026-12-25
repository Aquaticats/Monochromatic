//! What:
//! Starts the built `secret` program the way a person does.
//! Why:
//! The other tests call the library,
//! and none of them would notice a program that does not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('starting the command', () => {});
//! ```

/// What:
/// Starting another program and what it left behind.
/// Why:
/// The program under test is a separate process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// The service without systemd around it.
/// It cannot work,
/// and it says so.
const STARTED_BY_HAND: [&str; 9] = [
    "service",
    "--files",
    "/",
    "--home",
    "/",
    "--person",
    "1",
    "--group-of-the-command",
    "1",
];

/// What:
/// Starts the program and waits for its end.
/// Why:
/// Every test does that first.
fn secret(arguments: &[&str]) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_secret"))
        .args(arguments)
        .output()
        .expect("the program starts");
}

/// Without a command it shows what there is,
/// and its exit code is no success.
#[test]
fn without_a_command_it_shows_the_help() {
    let output: Output = secret(&[]);
    assert_eq!(output.status.code(), Some(2));
    let words: String = String::from_utf8_lossy(&output.stderr).into_owned();
    for command in ["shell", "run", "set", "rules", "install"] {
        assert!(words.contains(command), "{words}");
    }
}

/// The version is shown where output belongs.
#[test]
fn the_version_is_shown() {
    let output: Output = secret(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("secret {}", env!("CARGO_PKG_VERSION"))
    );
}

/// A command that cannot work here says why on one line.
/// The service is only ever started by systemd.
#[test]
fn a_failure_is_told_in_words() {
    let output: Output = secret(&STARTED_BY_HAND);
    assert_eq!(output.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        words.starts_with("secret: ") && words.contains("systemd"),
        "{words}"
    );
    assert_eq!(words.lines().count(), 1);
}

/// A reader that goes away early,
/// as `head` does,
/// is no crash of the command.
/// The exit code of a crash is another one.
#[test]
fn a_reader_that_goes_away_is_no_crash() {
    let (reader, writer) = std::io::pipe().expect("a pipe can be made");
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_secret"))
        .args(STARTED_BY_HAND)
        .stderr(writer)
        .status()
        .expect("the program starts");
    assert_eq!(status.code(), Some(1));
}

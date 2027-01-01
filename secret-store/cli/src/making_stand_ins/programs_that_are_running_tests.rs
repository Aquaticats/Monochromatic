//! What:
//! Telling whether a program still runs.
//! Why:
//! A stand-in must stop counting when its shell is closed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('programs that are running', () => {});
//! ```

/// What:
/// Starting another program.
/// Why:
/// The tests need one that they can end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// What:
/// Waiting for a program without collecting it.
/// Why:
/// A program that has ended and was not collected yet still has its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js always collects its children.
/// ```
use rustix::process::{
    Pid,
    WaitId,
    WaitIdOptions,
    waitid,
};

/// What:
/// The type under test,
/// and the place of the start among the fields.
/// Why:
/// One test puts a text together by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram, STARTED } from './programs_that_are_running.ts';
/// ```
use super::{
    RunningProgram,
    STARTED,
};

/// What:
/// Starts a program that waits for its input,
/// which never comes.
/// Why:
/// It runs until the test ends it.
fn waiting_program() -> Child {
    return Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("cat can be started");
}

/// What:
/// The text of Linux for a program with this name and state.
/// Why:
/// Real programs with such names would be harder to start.
fn stat_text(
    name: &str,
    state: &str,
    started: &str,
) -> String {
    let between: String = "0 ".repeat(STARTED - 1);
    return format!("7 ({name}) {state} {between}{started} 0 0\n");
}

/// This program finds itself,
/// and it still runs.
#[test]
fn a_running_program_is_found() {
    let program = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("is there");
    assert_eq!(program.process, std::process::id());
    assert!(program.still_runs().expect("can look"));
}

/// A program that has ended is gone,
/// both before and after its parent collected it.
#[test]
fn an_ended_program_is_gone() {
    let mut child: Child = waiting_program();
    let program = RunningProgram::look_up(child.id())
        .expect("can look")
        .expect("is there");
    assert!(program.still_runs().expect("can look"));
    child.kill().expect("can be ended");
    let number: Pid = Pid::from_child(&child);
    waitid(
        WaitId::Pid(number),
        WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
    )
    .expect("can wait");
    assert!(!program.still_runs().expect("can look"));
    child.wait().expect("can be collected");
    assert!(!program.still_runs().expect("can look"));
}

/// Another program with the same number is not the same program.
#[test]
fn the_number_alone_is_not_enough() {
    let program = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("is there");
    let earlier = RunningProgram {
        process: program.process,
        started: program.started - 1,
    };
    assert!(!earlier.still_runs().expect("can look"));
}

/// A program can give itself a name that looks like the fields behind it.
#[test]
fn a_name_cannot_pretend_to_be_fields() {
    let zeros: String = "0 ".repeat(STARTED - 1);
    let name: String = format!("x) Z {zeros}1");
    let program = RunningProgram::from_stat(7, &stat_text(&name, "S", "42")).expect("is readable");
    assert_eq!(
        program,
        Some(RunningProgram {
            process: 7,
            started: 42
        })
    );
}

/// A text in another form is an error and not an ended program.
#[test]
fn an_unexpected_text_is_an_error() {
    for text in [
        "",
        "7 (cat",
        "7 (cat) S 1 2",
        &stat_text("cat", "S", "soon"),
    ] {
        RunningProgram::from_stat(7, text).expect_err("is not readable");
    }
}

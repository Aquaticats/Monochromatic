//! What a person is told when the manager keeps the older copy of a unit,
//! and when it will read the file that was written.

/// What:
///     `use crate::manager_commands::{RunProgram, answer_of};` imports the caller's way of running a program
///     and the reader of its answer.
/// Why:
///     The login manager is asked with both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOf, type RunProgram } from './manager_commands.ts';
/// ```
use crate::manager_commands::{
    RunProgram,
    answer_of,
};

/// The record of what a reload of this workstation's user manager did on 2026-11-12:
/// every sentence that offers a person the reload cites it.
pub const RELOAD_RECORD_PATH: &str =
    "doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md";

/// What:
///     What the login manager said about whether this account lingers.
///     An `enum` is one of the listed kinds;
///     `#[derive(..)]` writes the code that copies,
///     compares and prints one.
/// Why:
///     A lingering account's manager survives logout and reads unit files only at a boot or reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LingeringAnswer = 'yes' | 'no' | 'unreadable';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LingeringAnswer {
    /// The login manager answered `Linger=yes`.
    Yes,
    /// The login manager answered `Linger=no`.
    No,
    /// The login manager refused the question or answered neither word.
    Unreadable,
}

/// What:
///     `account_of_the_manager` names the account whose `loginctl` question is asked:
///     `USER` when it is set,
///     and the numeric effective user id otherwise.
/// Why:
///     `loginctl show-user` takes an account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const account = process.env.USER || String(process.geteuid());
/// ```
fn account_of_the_manager() -> String {
    // What: `if let Ok(user) = .. && ..` runs the block only when the variable is there, naming its value,
    // and the value also passes the test.
    // Why: a session without `USER` still has a user id.
    if let Ok(user) = std::env::var("USER")
        && !user.is_empty()
    {
        return user;
    }
    return rustix::process::geteuid().as_raw().to_string();
}

/// What:
///     `the_lingering_answer_of` asks the login manager whether the account lingers.
/// Why:
///     A sentence that says when a written file counts must not guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLingeringAnswerOf(run: RunProgram): LingeringAnswer
/// ```
pub fn the_lingering_answer_of(run: RunProgram) -> LingeringAnswer {
    let account: String = account_of_the_manager();
    // What: `&account` lends the owned text as borrowed text.
    // Why: the call only reads it.
    let answered: Result<String, String> = answer_of(
        run,
        "loginctl",
        &[
            "show-user",
            &account,
            "--no-ask-password",
            "--property=Linger",
        ],
    );
    // What: `let Ok(stdout) = answered else { .. }` takes the text out, or runs the block that must leave.
    // Why: a refusal says nothing about this account.
    let Ok(stdout) = answered else {
        return LingeringAnswer::Unreadable;
    };
    let one: &str = stdout.trim();
    if one == "Linger=yes" {
        return LingeringAnswer::Yes;
    }
    if one == "Linger=no" {
        return LingeringAnswer::No;
    }
    return LingeringAnswer::Unreadable;
}

/// What:
///     `when_the_manager_next_reads_its_unit_files` gives the words that say when a written unit file counts.
///     `&'static str` is borrowed text that lives as long as the program,
///     where `String` would be a new copy.
/// Why:
///     A lingering account's manager survives logout,
///     so only a boot reads the files again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whenTheManagerNextReadsItsUnitFiles(lingering: LingeringAnswer): string
/// ```
pub fn when_the_manager_next_reads_its_unit_files(lingering: LingeringAnswer) -> &'static str {
    if lingering == LingeringAnswer::Yes {
        return "the next boot";
    }
    if lingering == LingeringAnswer::No {
        return "the next login after every session of this account has ended, or the next boot";
    }
    return "the next boot, or the next login after every session of this account has ended if this account does not linger (this machine would not say whether it does)";
}

/// What:
///     The parts of the sentence that differ between programs.
///     `<'a>` says the borrowed texts live at least as long as this value.
/// Why:
///     What runs after a refused install is each program's own:
///     a service that goes on,
///     a timer that was started again,
///     or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatRuns = { now: string; consequence: string; written: string };
/// ```
pub struct WhatRuns<'a> {
    /// What runs now and on which words,
    /// up to the held lines.
    pub now: &'a str,
    /// What follows from that.
    pub consequence: &'a str,
    /// What the install wrote,
    /// with its verb:
    /// `the file this install wrote is read`.
    pub written: &'a str,
}

/// What:
///     `the_older_words_sentence` is the one sentence a person reads when the manager kept the older copy.
///     `&[String]` borrows the list of held lines.
/// Why:
///     It says which words those are,
///     when the written file counts,
///     and that a reload is the person's own step,
///     with the recorded failure beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOlderWordsSentence(runs: WhatRuns, held: string[], lingering: LingeringAnswer): string
/// ```
pub fn the_older_words_sentence(
    runs: &WhatRuns<'_>,
    held_lines: &[String],
    lingering: LingeringAnswer,
) -> String {
    // What: `format!` builds the text; `join` puts the lines together with a bar between.
    // Why: the whole sentence is one line a person can act on.
    return format!(
        "{} ({}), so {} and {} when the manager next reads its unit files, which is {}, or after a reload a person runs with `systemctl --user daemon-reload`. On this workstation a reload of that manager once took 139770 ms, the manager's own reload operation timed out, and the graphical session ended with every application in it ({}), so the reload is a step you take, never one this command runs.",
        runs.now,
        held_lines.join(" | "),
        runs.consequence,
        runs.written,
        when_the_manager_next_reads_its_unit_files(lingering),
        RELOAD_RECORD_PATH,
    );
}

/// The tests of the lingering words and the sentence.
#[cfg(test)]
#[path = "older_words_tests.rs"]
mod older_words_tests;

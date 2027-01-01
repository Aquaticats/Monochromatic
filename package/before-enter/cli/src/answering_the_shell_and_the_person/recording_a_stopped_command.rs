//! What:
//! Writes down when a command of a program was stopped,
//! which program ran it and which rule stopped it.
//! Why:
//! Many programs throw the error output of a command away,
//! and then this is the only place that says why it did not run.
//! The command itself is left out,
//! because it can hold a password.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function recordAStoppedCommand(shellProcess: number | undefined, messages: readonly string[]): void;
//! ```

/// What:
/// The functions for files.
/// Why:
/// The record is a file,
/// and Linux shows its processes as files.
use std::fs;

/// What:
/// The methods for writing.
/// Why:
/// A line is added to the end of the record.
use std::io::Write;

/// What:
/// A program to start.
/// Why:
/// The time in the record is the one of the person's clock,
/// and the system's own program knows their time zone.
use std::process::Command;

/// What:
/// The folder for what has to be remembered between two runs.
/// Why:
/// The record stands beside the other files of this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderForRememberedThings } from './folder_for_remembered_things.ts';
/// ```
use crate::answering_the_shell_and_the_person::folder_for_remembered_things::folder_for_remembered_things;

/// What:
/// The name of the record.
/// Why:
/// The README tells a person to look there.
const RECORD: &str = "stopped-commands.log";

/// What:
/// How the message of a rule begins.
/// Why:
/// Only these messages say which rule it was.
const MESSAGE_OF_A_RULE: &str = "before-enter: rule \"";

/// What:
/// Adds one line to the record.
/// Why:
/// A record that cannot be written changes nothing for the command,
/// which is stopped in any case,
/// so a failure is passed over.
pub fn record_a_stopped_command(
    shell_process: Option<u32>,
    messages: &[String],
) {
    let Some(folder) = folder_for_remembered_things() else {
        return;
    };
    let rules: String = messages
        .iter()
        .filter(|message| return message.starts_with(MESSAGE_OF_A_RULE))
        .filter_map(|message| return message.strip_prefix("before-enter: "))
        // A message can have several lines, and the record has one for each command.
        .map(|message| return format!("; {}", message.replace('\n', " ")))
        .collect();
    let line: String = format!("{} {}{rules}\n", time_now(), starter_of(shell_process));
    let _ = fs::create_dir_all(&folder).and_then(|()| {
        return fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join(RECORD))?
            .write_all(line.as_bytes());
    });
}

/// What:
/// The time with the offset of the person's time zone.
/// Why:
/// This runs only when a command was stopped,
/// so starting one more program delays nothing that somebody waits for.
fn time_now() -> String {
    return Command::new("date")
        .arg("+%Y-%m-%dT%H:%M:%S%z")
        .output()
        .ok()
        .filter(|done| return done.status.success())
        .and_then(|done| return String::from_utf8(done.stdout).ok())
        .map_or_else(
            || return String::from("at an unknown time"),
            |text| return text.trim_end().to_string(),
        );
}

/// What:
/// Names the program that started the shell.
/// Why:
/// A badly written program is found by this.
fn starter_of(shell_process: Option<u32>) -> String {
    let Some(process) = shell_process.and_then(starter_process) else {
        return String::from("an unknown program");
    };
    let name: String = fs::read_to_string(format!("/proc/{process}/comm"))
        .map_or_else(
            |_| return String::from("a program that is gone"),
            |text| return text.trim_end().to_string(),
        );
    return format!("{name} (process {process})");
}

/// What:
/// The process number of the program that started a process.
/// Linux writes it into `stat` as the second word behind the name,
/// which stands in parentheses and can hold anything.
/// Why:
/// The shell is still running while it waits for this check.
fn starter_process(process: u32) -> Option<u32> {
    let text: String = fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    let (_, behind_name) = text.rsplit_once(')')?;
    return behind_name.split_whitespace().nth(1)?.parse().ok();
}

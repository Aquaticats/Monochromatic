//! Holds one file of a drive open and lets go when the drive is about to be taken away.
//! Used to try the crate by hand:
//! `cargo run --example holding_a_file -- <file> [<answer seconds>] [silent|release]`.

/// Import the watch and what it says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchVolume, type Notice } from 'drive-unmount-notice';
/// ```
use monochromatic_drive_unmount_notice::{
    Notice,
    watch_volume,
};
/// Import lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;

/// Print one line to the terminal and push it out at once,
/// so a script reading along sees it.
/// What:
///     `writeln!` writes a line to a stream;
/// `std::io::Write` brings `flush` with it.
/// Why:
///     Standard output into a file is otherwise held back.
fn say(line: &str) {
    /// Import writing to a stream.
    /// What:
    ///     `Write as _` brings the trait's methods in without its name.
    /// Why:
    ///     `writeln!` and `flush` need them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.stdout.write(line);
    /// ```
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{line}")
        .and_then(|()| return out.flush())
        .is_err()
    {
        std::process::exit(1);
    }
}

/// What:
///     `main` is where a program starts.
///     `std::io::Result<()>` lets `?` end it with an error.
/// Why:
///     A file that cannot be opened ends the trial.
fn main() -> std::io::Result<()> {
    // What: `args().skip(1)` is the list of arguments after the program's name; `collect` makes an array.
    // Why: file, seconds, and whether to stay silent.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = arguments.first() else {
        say("usage: holding_a_file <file> [<answer seconds>] [silent]");
        return Ok(());
    };
    let seconds: u64 = arguments
        .get(1)
        .and_then(|text| return text.parse().ok())
        .unwrap_or(30);
    let silent = arguments.iter().any(|argument| return argument == "silent");
    // What: `Some(File::open(..)?)` holds the open file; setting it to `None` closes it.
    // Why: this is the handle that makes an unmount answer "busy".
    let mut held = Some(std::fs::File::open(path)?);
    let watch = watch_volume(std::path::Path::new(path), Duration::from_secs(seconds));
    // What: `any` is TypeScript's `some`. Setting the holder to `None` closes the file.
    // Why: "release" shows whether the watch alone keeps a system from taking the drive.
    if arguments
        .iter()
        .any(|argument| return argument == "release")
    {
        held = None;
    }
    say("watching, holding the file");
    while let Some(notice) = watch.next_notice() {
        say(&format!("notice: {notice:?}"));
        match notice {
            Notice::UnmountRequested {
                answer,
                ..
            } => {
                if silent {
                    // What: `forget` keeps the value alive forever without using it.
                    // Why: play a program that never answers.
                    std::mem::forget(answer);
                } else {
                    held = None;
                    say("closed the file");
                    answer.closed();
                }
            }
            Notice::RemovalCancelled {
                ..
            }
            | Notice::Mounted {
                ..
            } => {
                held = std::fs::File::open(path).ok();
                say(&format!("holding the file again: {}", held.is_some()));
            }
            Notice::Removed {
                ..
            } => held = None,
            Notice::LetGoWithoutAnswer {
                ..
            }
            | Notice::CannotTell {
                ..
            } => {}
        }
    }
    drop(held);
    return Ok(());
}

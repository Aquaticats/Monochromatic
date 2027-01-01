//! What:
//! The message of a cargo-shadow that was started by another cargo-shadow's own start of the real `cargo`.
//! Why:
//! A program on PATH named `cargo` that leads back to cargo-shadow (a script or launcher that has no `.launch` record beside it)
//! would make cargo-shadow start itself again without end.
//! The second start stops at once,
//! before doing any work,
//! with exit status 2,
//! and tells a reader who knows nothing about cargo-shadow what happened and what to type,
//! step by step (owner decision of 2026-11-04:
//! option A,
//! "make the help message descriptive enough that even a monkey can understand and execute it").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function arrivalMessage(input: ArrivalInput): string
//! ```

/// What:
/// `use std::env;` imports the process-environment module for one function,
/// `split_paths`,
/// which splits a path list at this platform's own separator.
/// Why:
/// The list arrives as operating-system text and an entry need not be valid text,
/// so the list is split by the standard library's reader rather than at a `:` this file spells (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delimiter } from 'node:path';
/// ```
use std::env;
/// What:
/// `use std::ffi::OsStr;` imports the borrowed form of operating-system text:
/// a value whose bytes need not be valid UTF-8.
/// Its siblings are `OsString` (the owned form) and `String` (valid text only).
/// Why:
/// The list this message shows is taken in that shape,
/// never converted to `String` at the boundary,
/// because the conversion is what hid a list holding bytes that are not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is UTF-16 text, and the byte form is a Buffer.
/// ```
use std::ffi::OsStr;
/// Reads the metadata,
/// canonical path and link target of each `cargo` found on `PATH`.
use std::fs;
/// The device and inode numbers that recognize this very executable,
/// and the permission bits that say a file can be run.
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
/// The `cargo` candidates:
/// borrowed from the guard record,
/// and owned when joined from a `PATH` entry.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use crate::constants::PATH_VARIABLE;` imports the name of the environment variable that holds the list of folders a program is
/// looked for in.
/// Why:
/// The message says that this variable is not set,
/// and it names the variable from the one place the crate spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PATH_VARIABLE } from 'crate/constants';
/// ```
use crate::constants::PATH_VARIABLE;
/// The record of the earlier cargo-shadow and how it started this one,
/// which decide the wording of the message.
use crate::guard::{
    Guard,
    GuardKind,
};
/// The suffix of the `.launch` record that marks a real cargo,
/// and this process's device and inode,
/// to tell a `PATH` entry that leads back here.
use crate::real_binary::{
    LAUNCH_RECORD_SUFFIX,
    running_image_identity,
};
/// What:
/// `use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;`
/// imports the shared spelling of a word inside a printed shell command.
/// Why:
/// Every command in the message is copied into a shell,
/// and the shared quoter spells it for all four shells and pwsh alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shell_quote } from '@monochromatic-dev/monochromatic-quoting-a-word-for-every-shell/ts';
/// ```
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;

/// The exit status of a cargo-shadow that was started by cargo-shadow itself.
pub const ARRIVAL_EXIT_CODE: i32 = 2;

/// One `cargo` found on PATH,
/// in PATH order,
/// and what it is.
struct Found {
    /// The path as PATH spells it.
    spelled: PathBuf,
    /// What the message says about it.
    note: &'static str,
    /// Whether it is a program that may be the real cargo.
    candidate: bool,
}

/// Whether a path variable entry is not empty.
fn is_not_empty(entry: &std::path::Path) -> bool {
    return !entry.as_os_str().is_empty();
}

/// Whether a launch record sits beside a file (the file name plus the record suffix).
fn has_launch_record(path: &Path) -> bool {
    let mut record: std::ffi::OsString = path.as_os_str().to_os_string();
    record.push(LAUNCH_RECORD_SUFFIX);
    return Path::new(&record).is_file();
}

/// The first file that is a candidate for the real cargo,
/// if any.
fn first_candidate(files: &[Found]) -> Option<&Found> {
    for one in files {
        if one.candidate {
            return Some(one);
        }
    }
    return None;
}

/// What:
/// `fn cargo_files(path_variable: impl AsRef<OsStr>, chosen: Option<&Path>) -> Vec<Found>` is the `cargo` files of a `PATH`,
/// in order,
/// each classified.
/// The list may arrive as `&OsStr`,
/// `&OsString`,
/// `&str` or `&String`,
/// which is what the bound promises.
/// Why:
/// The message lists what the search saw,
/// so it has to read the same list the search read,
/// bytes and all:
/// an entry that is not valid text is an entry like any other (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoFiles(pathVariable: Buffer, chosen: string | undefined): Found[] {
/// ```
fn cargo_files(
    path_variable: impl AsRef<OsStr>,
    chosen: Option<&Path>,
) -> Vec<Found> {
    let image: Option<(u64, u64)> = running_image_identity();
    let mut found: Vec<Found> = Vec::new();
    // What:
    // `env::split_paths(path_variable.as_ref())` splits the list at this platform's own separator and answers one owned
    // `PathBuf` per entry, each entry's bytes untouched.
    // Why: The message must list the same folders the search walked, in the same order (issue 6802).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of pathVariable.toString('utf8').split(delimiter)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What: `is_not_empty(&directory)` passes over the empty entries, which the lookup skips on purpose too.
        // Why: An empty entry is the folder the cargo command stands in, and the search never looks there.
        if !is_not_empty(&directory) {
            continue;
        }
        let file: PathBuf = directory.join("cargo");
        let Ok(metadata) = fs::metadata(&file) else {
            continue;
        };
        if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
            continue;
        }
        let resolved: Option<PathBuf> = fs::canonicalize(&file).ok();
        let is_us: bool = image == Some((metadata.dev(), metadata.ino()));
        let is_chosen: bool = match chosen {
            Some(picked) => resolved.as_deref() == Some(picked),
            None => false,
        };
        let recorded: bool = match resolved.as_ref() {
            Some(path) => has_launch_record(path),
            None => false,
        };
        let (note, candidate) = if is_us {
            ("this is cargo-shadow itself", false)
        } else if is_chosen {
            // What:     `fs::File::open(&file).is_err()` asks the question the lookup itself asks of a candidate,
            // on the very file the lookup chose, and the two notes differ in nothing else.
            // Why:      This message carries the path the lookup chose, so it is the one place where the words may say
            // that cargo-shadow chose this file, could not read it, and so could not see that it is a shadow
            // (issue 6767: an execute-only copy is no verdict, so the lookup chose it and the copy stopped here).
            // The shared one line every shadow prints cannot say that, because a wrapper script reaches the same stop
            // with no search having chosen anything.
            if fs::File::open(&file).is_err() {
                (
                    "cargo-shadow chose this file as the real cargo and could not read it, so it could not see that it is a shadow, and it started cargo-shadow again",
                    false,
                )
            } else {
                (
                    "cargo-shadow chose this file as the real cargo, and it started cargo-shadow again",
                    false,
                )
            }
        } else if recorded {
            (
                "a launcher with a `.launch` record, which cargo-shadow skips on its own",
                false,
            )
        } else {
            (
                "not cargo-shadow as far as can be seen without running it",
                true,
            )
        };
        found.push(Found {
            spelled: file,
            note,
            candidate,
        });
    }
    return found;
}

/// What:
/// `fn launch_record_text(own_executable: &Path) -> String` is the whole text of the `.launch` record that names this program.
/// Why:
/// The printed command must write a record that parses whatever the path holds (quotation marks,
/// backslashes,
/// control characters),
/// so the JSON is built by the serializer,
/// never by filling a template (round 21,
/// sixth pass,
/// group 14).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const launchRecordText = (ownExecutable: string): string => JSON.stringify({ toolId: 'cargo-shadow', lockFile: '/dev/null', real: ownExecutable, scope: 'repo' });
/// ```
fn launch_record_text(own_executable: &Path) -> String {
    let mut fields = serde_json::Map::new();
    for (name, value) in [
        ("toolId", "cargo-shadow"),
        ("lockFile", "/dev/null"),
        ("real", &own_executable.to_string_lossy()),
        ("scope", "repo"),
    ] {
        fields.insert(
            name.to_string(),
            serde_json::Value::String(value.to_string()),
        );
    }
    return serde_json::Value::Object(fields).to_string();
}

/// What:
/// `pub fn arrival_message(guard: &Guard, own_executable: &Path, path_variable: Option<&OsStr>) -> String` is the whole text printed
/// when this cargo-shadow was started by another one.
/// `Option<&OsStr>` is a value-or-nothing whose value is operating-system text:
/// `Some(list)` when the variable is set,
/// whatever bytes it holds,
/// and `None` when it is not set at all.
/// Why:
/// It states in one sentence what happened,
/// shows the chain with full paths,
/// the `PATH` this program saw,
/// why it stops,
/// and numbered steps with commands that work as printed,
/// then how to check the fix.
/// The list is taken as operating-system text so the files it shows are the files the search saw,
/// whatever bytes its entries hold,
/// and a variable that is not set is said to be absent rather than shown as an empty list (issue 6802).
/// A list whose bytes are not valid text is spelled with a replacement character where this line prints the list itself;
/// the files listed below it are read from the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function arrivalMessage(guard: Guard, ownExecutable: string, pathVariable: Buffer | undefined): string
/// ```
pub fn arrival_message(
    guard: &Guard,
    own_executable: &Path,
    path_variable: Option<&OsStr>,
) -> String {
    let chosen: Option<&Path> = guard.skipped.last().map(PathBuf::as_path);
    let chosen_text: String = match chosen {
        Some(path) => path.display().to_string(),
        None => "(a file that is not known any more)".to_string(),
    };
    let starter: String = match guard.kind {
        GuardKind::Exec => format!(
            "an earlier cargo-shadow (process {}) replaced itself with that file",
            guard.pid
        ),
        GuardKind::Spawn => {
            let program: String = match fs::read_link(format!("/proc/{}/exe", guard.pid)) {
                Ok(path) => path.display().to_string(),
                Err(_) => "a program that has ended".to_string(),
            };
            format!(
                "an earlier cargo-shadow (process {}, the program {program}) started that file as a child",
                guard.pid
            )
        }
    };
    // What:
    // `path_variable.unwrap_or_default()` takes the list out of `Some` and substitutes an empty `&OsStr` in the absent case;
    // `cargo_files` then finds no entry at all.
    // Why: The files below are read from the list's bytes,
    // and an absent variable is no list rather than one empty entry.
    let files: Vec<Found> = cargo_files(path_variable.unwrap_or_default(), chosen);
    let listing: String = if path_variable.is_none() {
        format!(
            "    (this program's {PATH_VARIABLE} is not set, so there was no list of folders to search)\n"
        )
    } else if files.is_empty() {
        "    (no file named `cargo` was found on that PATH)\n".to_string()
    } else {
        let mut lines: String = String::new();
        for (index, one) in files.iter().enumerate() {
            lines.push_str(&format!(
                "    {}. {}  ({})\n",
                index + 1,
                one.spelled.display(),
                one.note
            ));
        }
        lines
    };
    let steps_for_the_path: String = match first_candidate(&files) {
        Some(real) => {
            let directory: &OsStr = match real.spelled.parent() {
                Some(parent) => parent.as_os_str(),
                None => OsStr::new(""),
            };
            format!(
                "  Fix A, put the real cargo first (this changes only the terminal you type it in):\n\
                 \x20   1. Type this line exactly and press Enter:\n\
                 \x20        export PATH={}:\"$PATH\"\n\
                 \x20   2. Check that it worked: type `cargo --version` and press Enter. A version line such as `cargo 1.x.y` means it works.\n",
                shell_quote(directory.as_encoded_bytes())
            )
        }
        None => "  Fix A, put the real cargo first: no other `cargo` was found on that PATH. Install Rust (https://rustup.rs) so that a real\n    `cargo` exists, then follow Fix A again.\n".to_string(),
    };
    let steps_for_the_record: String = match chosen {
        Some(path) => {
            let mut record_name: std::ffi::OsString = path.as_os_str().to_os_string();
            record_name.push(LAUNCH_RECORD_SUFFIX);
            let record_text: String = launch_record_text(own_executable);
            format!(
                "  Fix B, tell cargo-shadow that the file it chose is a launcher of cargo-shadow (the permanent fix, done once):\n\
                 \x20   1. Type this line exactly and press Enter (it writes the file {record}):\n\
                 \x20        printf %s {record_text} > {record_quoted}\n\
                 \x20   2. Check that it worked: type `cargo --version` and press Enter.\n",
                record = record_name.to_string_lossy(),
                record_text = shell_quote(record_text.as_bytes()),
                record_quoted = shell_quote(record_name.as_encoded_bytes()),
            )
        }
        None => String::new(),
    };
    // What: `seen_list` is the paragraph that shows the list itself: the value as lossy text when the variable is set,
    // and a
    // sentence saying it is absent when it is not.
    // Why: A reader must be able to tell "no list at all" from "a list in which no `cargo` was found",
    // and the two sentences are
    // the only place that says which one happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seenList = pathVariable === undefined ? `This program's PATH is not set, ...` : `The PATH this program saw ...: ${pathVariable.toString('utf8')}`;
    // ```
    let seen_list: String = match path_variable {
        Some(value) => format!(
            "The PATH this program saw (the list of folders searched for `cargo`, in order):\n \x20 {}\n",
            value.to_string_lossy()
        ),
        None => format!(
            "This program's {PATH_VARIABLE} is not set, so there was no list of folders to search for `cargo`.\n"
        ),
    };
    return format!(
        "cargo-shadow: stopped at once, before doing anything, because cargo-shadow was started by cargo-shadow.\n\
         \n\
         What happened, in one sentence: the program named `cargo` that was run started cargo-shadow, cargo-shadow looked for the real\n\
         cargo and chose {chosen_text}, and that file started cargo-shadow again instead of cargo.\n\
         \n\
         The chain, from the first program to this one:\n\
         \x20 1. a program named `cargo` (what you typed, or a script that ran it) started cargo-shadow;\n\
         \x20 2. {starter};\n\
         \x20 3. that file is the one that started this cargo-shadow, the program {own}.\n\
         \n\
         {seen_list}\
         \n\
         The files named `cargo` on that PATH, in the order they are searched:\n\
         {listing}\
         \n\
         Why it stops: if it went on, cargo-shadow would start itself again and again and never run cargo.\n\
         \n\
         What to do (either fix works; copy the lines into the terminal where you saw this):\n\
         {steps_for_the_path}\
         {steps_for_the_record}\
         \n\
         Exit status 2 means this stop.\n",
        own = own_executable.display(),
    );
}

/// What:
/// `mod arrival_tests;` declares the controls of the arrival message in `src/arrival_tests.rs`.
/// Why:
/// The tests stay beside the module they test and out of the shipped binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // arrival_tests.test.ts, run by the test runner only
/// ```
#[cfg(test)]
#[path = "arrival_tests.rs"]
mod arrival_tests;

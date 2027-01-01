//! Controls for the words the arrival message prints.

/// What:
/// `use std::fs;` imports the file-system calls that make the fixture program.
/// Why:
/// The message lists the files named `cargo` on the PATH it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, mkdirSync, chmodSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports `set_mode`,
/// which makes the fixture program executable.
/// Why:
/// The lookup lists only files with an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The fixture folder and the program beside it are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::process::Command;` imports the builder of a child program.
/// Why:
/// The second control runs a real `sh` over the quoted words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The child shell runs under this package's bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use crate::arrival::arrival_message;` imports the message builder under test.
/// Why:
/// Both controls read the commands that message prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { arrivalMessage } from './arrival';
/// ```
use crate::arrival::arrival_message;
/// What:
/// `use crate::bounded_run::{Bound, output_within};` imports the runner that ends a child at a deadline,
/// and the deadline it takes.
/// Why:
/// The shell control must not wait without end when a spelling is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, type Bound } from './bounded_run';
/// ```
use crate::bounded_run::{
    Bound,
    output_within,
};
/// What:
/// `use crate::guard::{Guard, GuardKind};` imports the record of the earlier cargo-shadow.
/// Why:
/// `arrival_message` takes the guard that describes how this start happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Guard, GuardKind } from './guard';
/// ```
use crate::guard::{
    Guard,
    GuardKind,
};
/// What:
/// `use crate::test_scratch::scratch;` imports this package's disposable fixture folder.
/// Why:
/// The fixture must not sit in shared or real state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test_scratch';
/// ```
use crate::test_scratch::scratch;
/// What:
/// `use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;` imports the shared quoter.
/// Why:
/// The word the shell reads must be the one cargo-shadow prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shell_quote } from '@monochromatic-dev/monochromatic-quoting-a-word-for-every-shell/ts';
/// ```
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;

/// What:
/// `the_printed_export_line_quotes_a_path_an_apostrophe_makes_different` checks the Fix A line.
/// Why:
/// The line is copied into a shell,
/// and the shared quoter spells an apostrophe without a closing quote by double quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('quotes the PATH folder for every shell', () => { ... });
/// ```
#[test]
fn the_printed_export_line_quotes_a_path_an_apostrophe_makes_different() {
    // What: the disposable folder holding the fixture PATH entry.
    // Why: the folder name below is the only path the message quotes.
    let root = scratch();
    // What: the PATH folder whose name holds an apostrophe and a space.
    // Why: a POSIX-only quoter and the shared quoter spell this word differently.
    let bin: PathBuf = root.path().join("it's bin");
    fs::create_dir_all(&bin).expect("the PATH folder");
    // What: a stand-in `cargo` in that folder, executable so the lookup keeps it.
    // Why: the message prints the folder of the first candidate it finds.
    let cargo: PathBuf = bin.join("cargo");
    fs::write(&cargo, "#!/bin/sh\n").expect("the stand-in cargo");
    let mut permissions = fs::metadata(&cargo)
        .expect("the stand-in's metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&cargo, permissions).expect("the executable mode");
    // What: a guard whose chosen file is absent from PATH, so the stand-in stays a candidate.
    // Why: Fix A is printed only when another candidate exists.
    let guard = Guard {
        kind: GuardKind::Spawn,
        pid: std::process::id(),
        hops: 1,
        skipped: vec![root.path().join("chosen cargo")],
    };
    // What: the message for that PATH and a harmless executable path.
    // Why: the assertion reads the Fix A line out of it.
    let said: String = arrival_message(
        &guard,
        Path::new("/usr/bin/cargo-shadow"),
        Some(bin.as_os_str()),
    );
    // What: the printed export line, trimmed of its indentation.
    // Why: that is the line a person pastes.
    let export: &str = said
        .lines()
        .map(str::trim)
        .find(|line| return line.starts_with("export PATH="))
        .expect("an export line");
    // What: the shared spelling of the PATH folder inside that line.
    // Why: the shared quoter uses double quotes here where an apostrophe closes a single-quoted word.
    let expected: String = format!("export PATH=\"{}\":\"$PATH\"", bin.display());
    assert_eq!(export, expected, "{said}");
}

/// What:
/// `sh_reads_the_shared_spelling_of_every_hostile_word_unchanged` runs a real `sh` over the shared quoter's words.
/// Why:
/// The words cargo-shadow prints into a script line are read by `sh` too,
/// so the shared spelling must keep every hostile byte as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('sh reads every hostile word as the same bytes', () => { ... });
/// ```
#[test]
fn sh_reads_the_shared_spelling_of_every_hostile_word_unchanged() {
    // What: the hostile words a path or a command word can hold.
    // Why: a shell reads these kinds differently without quoting: quotes, line breaks, backslashes,
    //       substitutions, a leading dash, an empty word and bytes that are not UTF-8.
    let values: [&[u8]; 11] = [
        b"it's \"quoted\"",
        b"line one\nline two",
        b"back\\slash and \\'",
        b"$(touch cargo-shadow-should-not-run)",
        b"`touch cargo-shadow-should-not-run`",
        b"-rf",
        b"",
        b"a\tb\r\x1b[0m",
        b"work-\xff-\xfe",
        b"--%",
        b"a,b",
    ];
    // What: the deadline one `sh` call has.
    // Why: a wrong spelling that makes `sh` wait for input must end the control instead of hanging it.
    let bound: Bound = Bound {
        limit: Duration::from_secs(20),
        what: "sh reading a quoted word".to_string(),
        rerun: "sh -c printf".to_string(),
    };
    for value in values {
        // What: the one shell word the shared quoter makes from this value.
        // Why: the control runs the shell over that word exactly as a person would paste it.
        let quoted: String = shell_quote(value);
        // What: the shell line that writes the word a program would receive and then a NUL byte.
        // Why: the bytes before the NUL are what `sh` handed the program.
        let script: String = format!("printf '%s\\0' {quoted}");
        // What: the shell's output for that line.
        // Why: a failed status names the spelling that `sh` refused.
        let output = output_within(
            Command::new("/bin/sh").arg("-c").arg(script.as_str()),
            None,
            &bound,
        )
        .expect("sh ends within the bound");
        assert!(
            output.status.success(),
            "sh refused {quoted}: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        // What: the value's own bytes followed by the NUL byte the shell line writes.
        // Why: equality with the shell's standard output shows it read one word with no byte changed.
        let mut expected: Vec<u8> = value.to_vec();
        expected.push(0);
        assert_eq!(
            output.stdout, expected,
            "sh read {quoted} as {:?}",
            output.stdout
        );
    }
}

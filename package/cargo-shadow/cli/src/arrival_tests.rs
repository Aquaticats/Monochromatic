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
    let mut permissions = fs::metadata(&cargo).expect("the stand-in's metadata").permissions();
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

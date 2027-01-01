#![cfg(unix)]

//! What:
//! Checks the results folder of one prompt:
//! its private folder per prompt under the runtime folder,
//! atomic whole writes and reads,
//! hostile segment names,
//! an unusable runtime folder,
//! and removal when its owner ends normally or by a panic.
//! Why:
//! A torn result,
//! a name that leaves the folder or a folder left behind after a panic would break the shell's picture of the prompt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/results_folder.test.ts
//! ```

use monochromatic_empty_home as _;

mod results_folder_fixtures;

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that reads variables of this process.
/// Why:
/// The child fixture test reads `XDG_RUNTIME_DIR` and its marker from its own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const runtime = process.env.XDG_RUNTIME_DIR;
/// ```
use std::env;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes and can be kept;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// The runtime-folder builder takes environment values as borrowed `OsStr` slices,
/// and the child starter passes a runtime value as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes,
/// lists,
/// makes and removes files and folders.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Every test arranges real folders and result files in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the file modes of Unix.
/// What:
/// `PermissionsExt` is a trait that adds numeric modes such as `0o600`
/// to the standard library's file and folder permissions.
/// It is under `os::unix` because Windows has no such modes.
/// Why:
/// Tests check the folder's `0700` mode,
/// each result file's `0600` mode,
/// and make a runtime folder unusable for one removal case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Tests hand borrowed paths to the code under test and join names onto fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each test keeps fixture paths and a folder path to check after the owner has dropped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables.
/// Why:
/// The process-environment test starts this test binary as a child with a disposable `XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` holds a program's exit status and both output streams.
/// Why:
/// The parent test checks that the child fixture succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the shared owner pointer.
/// What:
/// `Arc` is a reference-counted pointer that lets several threads share one owned value.
/// Its sibling `Rc` is the same idea for one thread only,
/// and `Box` owns the value alone.
/// Why:
/// The concurrent test shares one results folder between writers and a reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // JS shares objects between workers differently and has no blocking barrier.
/// ```
use std::sync::Arc;

/// Import the starting gate shared by the concurrent test's threads.
/// What:
/// `Barrier` makes a fixed number of threads wait until every one of them reaches it,
/// then lets them all go on together.
/// Its siblings are a channel and a condition variable,
/// which pass values or wait for a state rather than a count of arrivals.
/// Why:
/// The writers and the reader must start at the same moment so they really act at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS has no blocking barrier.
/// ```
use std::sync::Barrier;

/// Import the shared yes-or-no flag.
/// What:
/// `AtomicBool` is a yes-or-no value that can be changed safely from several threads,
/// unlike a plain `bool`,
/// and without a lock unlike `Mutex<bool>`.
/// Why:
/// The writers tell the reader when they have finished writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS shares memory differently.
/// ```
use std::sync::atomic::AtomicBool;

/// Import the memory-order enum used with that atomic flag.
/// What:
/// This repeats the atomic memory-order type from the same standard module,
/// because the flag's `load` and `store` calls need `Ordering::Relaxed` by name.
/// Why:
/// The reader loops until the writers have finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// ```
use std::sync::atomic::Ordering;

/// Import the thread starter.
/// What:
/// `std::thread` starts functions that run beside this one in the same process.
/// Why:
/// The concurrent test needs a reader and writers running at the same moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the test fixtures.
/// What:
/// `DisposableFolder` makes a folder under the build output and `PRIVATE_FOLDER_MODE` is the fixture's `0700` mode.
/// Why:
/// Every test uses disposable folders and checks the owner-only mode against one named value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableFolder, PRIVATE_FOLDER_MODE } from './results_folder_fixtures/mod.ts';
/// ```
use crate::results_folder_fixtures::{
    DisposableFolder,
    PRIVATE_FOLDER_MODE,
};

/// Import the segment-name encoder and decoder.
/// What:
/// `encoded_file_name_parts` turns a segment name into safe path parts,
/// `decode_segment_name_from_relative_path` turns a relative result path back into its name,
/// and `RESULT_FILE_SUFFIX` marks a finished result file.
/// Why:
/// The hostile-name test checks that no encoded part can leave the folder and that names come back exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeSegmentNameFromRelativePath, encodedFileNameParts, RESULT_FILE_SUFFIX } from '../src/keeping_results_for_a_prompt/encoding_a_segment_name_as_a_file_name.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::encoding_a_segment_name_as_a_file_name::{
    RESULT_FILE_SUFFIX,
    decode_segment_name_from_relative_path,
    encoded_file_name_parts,
};

/// Import the reader of every result in a folder.
/// What:
/// `read_results` scans a results folder and returns the results found by segment name.
/// Why:
/// One test reads a folder that does not exist to prove it gives an empty map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults } from '../src/keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::reading_writing_and_removing_results::read_results;

/// Import the owner value of a prompt's results folder.
/// What:
/// `ResultsFolder` makes one private folder under the runtime folder,
/// writes and reads results there,
/// and removes it when the value ends.
/// Why:
/// Every test drives the public owner value the worker will hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResultsFolder } from '../src/keeping_results_for_a_prompt/results_folder_removed_when_its_owner_ends.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::results_folder_removed_when_its_owner_ends::ResultsFolder;

/// Import the runtime-folder builder and maker of one prompt folder.
/// What:
/// `runtime_directory_from` builds a runtime path from one environment value,
/// and `create_results_folder_in` makes one private folder under an existing runtime folder.
/// Why:
/// The unusable-runtime test checks the pure builder and the creation failure directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createResultsFolderIn, runtimeDirectoryFrom } from '../src/keeping_results_for_a_prompt/where_the_results_folder_of_a_prompt_lives.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::where_the_results_folder_of_a_prompt_lives::{
    create_results_folder_in,
    runtime_directory_from,
};

/// Import the operating system choice for the pure runtime-folder tests.
/// What:
/// `OperatingSystem` names Unix and Windows so tests on Linux can exercise both folder rules.
/// Why:
/// Windows picks its per-user temporary folder while Unix keeps `XDG_RUNTIME_DIR` alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem } from '../src/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::OperatingSystem;

/// What:
/// The mode that leaves the owner every permission,
/// used as the fixture runtime folder's own mode.
/// Why:
/// Restoring this mode after the removal-failure test returns the fixture runtime folder to its ordinary state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESTORED_RUNTIME_MODE = PRIVATE_FOLDER_MODE;
/// ```
const RESTORED_RUNTIME_MODE: u32 = PRIVATE_FOLDER_MODE;

/// What:
/// The mode that leaves the owner read and enter permission but no writing,
/// so removing an entry inside the runtime folder is refused for an ordinary account.
/// Why:
/// One test checks that a failed removal is reported rather than hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_ONLY_FOLDER_MODE = 0o500;
/// ```
const READ_ONLY_FOLDER_MODE: u32 = 0o500;

/// What:
/// The mode that only its owner may read and write,
/// required for each result file.
/// Why:
/// One test compares a real result file's bits with this required value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_ONLY_FILE_MODE = 0o600;
/// ```
const OWNER_ONLY_FILE_MODE: u32 = 0o600;

/// What:
/// The bits that hold a path's Unix permissions.
/// Why:
/// Metadata also carries bits that say what kind of file it is,
/// and masking keeps those out of the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_BITS = 0o777;
/// ```
const PERMISSION_BITS: u32 = 0o777;

/// What:
/// The longest file name in bytes this program's encoded parts allow,
/// a common file-system limit.
/// Why:
/// One test checks every encoded component,
/// including the result suffix,
/// fits one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_RESULT_FILE_NAME_BYTES = 255;
/// ```
const MAXIMUM_RESULT_FILE_NAME_BYTES: usize = 255;

/// What:
/// The marker telling the child test which environment case to check.
/// Why:
/// The same test function runs normally with the marker absent and only asserts in the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_MARKER = 'ASYNC_PROMPT_RESULTS_FOLDER_CHILD_FIXTURE';
/// ```
const CHILD_MARKER: &str = "ASYNC_PROMPT_RESULTS_FOLDER_CHILD_FIXTURE";

/// What:
/// The marker value for the child case that has a usable runtime folder.
/// Why:
/// The parent and child name the same case without repeating a bare string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_RUNTIME_SET = 'set';
/// ```
const CHILD_RUNTIME_SET: &str = "set";

/// What:
/// The marker value for the child case where `XDG_RUNTIME_DIR` is unset.
/// Why:
/// The parent and child name the same case without repeating a bare string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_RUNTIME_UNSET = 'unset';
/// ```
const CHILD_RUNTIME_UNSET: &str = "unset";

/// What:
/// The marker value for the child case where `XDG_RUNTIME_DIR` is relative.
/// Why:
/// The parent and child name the same case without repeating a bare string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_RUNTIME_RELATIVE = 'relative';
/// ```
const CHILD_RUNTIME_RELATIVE: &str = "relative";

/// What:
/// The relative runtime value the child case uses.
/// Why:
/// A relative runtime folder must be refused because it would depend on the current folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELATIVE_RUNTIME_VALUE = 'relative-runtime';
/// ```
const RELATIVE_RUNTIME_VALUE: &str = "relative-runtime";

/// What:
/// How many values each writer writes in the concurrent test.
/// Why:
/// A small fixed count gives the reader several moments beside the writers without loading the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITES_PER_WRITER = 20;
/// ```
const WRITES_PER_WRITER: usize = 20;

/// What:
/// How many writers run beside the reader in the concurrent test.
/// Why:
/// Two writers share the folder while the reader reads it between their writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITER_COUNT = 2;
/// ```
const WRITER_COUNT: usize = 2;

/// What:
/// How many characters the long hostile segment name repeats a multi-byte character for.
/// Why:
/// The name is longer than one file name in bytes after encoding,
/// so the encoder must split it across nested folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_NAME_REPEAT = 200;
/// ```
const LONG_NAME_REPEAT: usize = 200;

/// What:
/// How many filler characters each complete result holds.
/// Why:
/// A long result makes a partly written file unmistakably different from a whole one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILLER_REPEAT = 400;
/// ```
const FILLER_REPEAT: usize = 400;

/// What:
/// The component length the encoder splits long names into.
/// Why:
/// The test checks every non-final encoded component has this length,
/// matching the encoder's declared chunk size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_NAME_CHUNK_LENGTH = 200;
/// ```
const EXPECTED_NAME_CHUNK_LENGTH: usize = 200;

/// What:
/// The number of threads that meet at the starting barrier:
/// the writers and the reader.
/// Why:
/// The barrier releases all of them at once so the reader runs beside the writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTICIPANTS = WRITER_COUNT + 1;
/// ```
const PARTICIPANTS: usize = WRITER_COUNT + 1;

/// What:
/// Builds one complete result text of a given label and a large filler.
/// `String` is a growable owned text;
/// its sibling `&str` would borrow a local buffer and cannot be returned safely.
/// Why:
/// The concurrent reader compares each result with whole allowed texts,
/// so a torn write would not match any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullResult(label: string): string {
///   return `${label}\n${'x'.repeat(400)}\né`;
/// }
/// ```
fn full_result(label: &str) -> String {
    // What:
    // `"x".repeat(400)` builds a long filler text and `format!` joins it with the label, newlines and `é`.
    // Why:
    // A long value with a multi-byte character makes a partially written file distinguishable from a whole one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${label}\n${'x'.repeat(400)}\né`;
    // ```
    return format!("{label}\n{}\né", "x".repeat(FILLER_REPEAT));
}

/// What:
/// Turns encoded path parts into the relative result file path the reader sees.
/// Why:
/// The decoder works on a path including the `.result` suffix,
/// so tests build that path from the encoder's parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultRelativePath(parts: string[]): string {
///   const last = parts[parts.length - 1] + RESULT_FILE_SUFFIX;
///   return [...parts.slice(0, -1), last].join('/');
/// }
/// ```
fn result_relative_path(parts: &[String]) -> PathBuf {
    // `Vec::new()` makes an empty owned list of path parts.
    let mut path_parts: Vec<String> = Vec::new();
    // What:
    // `&parts[..parts.len() - 1]` borrows every part except the last.
    // Why:
    // Earlier parts are folder names and keep their exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = parts.slice(0, -1);
    // ```
    for part in &parts[..parts.len() - 1] {
        // `String::from(part)` copies each folder part into the list.
        path_parts.push(String::from(part));
    }
    // `parts[parts.len() - 1]` borrows the last part, which names the result file before its suffix.
    let last_part: &String = &parts[parts.len() - 1];
    // `format!` appends the result suffix to that last part.
    let file_name: String = format!("{last_part}{RESULT_FILE_SUFFIX}");
    // The result file name is the last path part.
    path_parts.push(file_name);
    // What:
    // `path_parts.join("/")` joins the parts with slashes into one relative path text,
    // and `PathBuf::from` turns that text into an owned path.
    // Why:
    // The decoder takes a `&Path` relative to the results folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path_parts.join('/');
    // ```
    return PathBuf::from(path_parts.join("/"));
}

/// What:
/// Starts the child test binary with one environment case.
/// Why:
/// The process-environment entry point reads process-wide variables,
/// so the test runs it in a child instead of changing its own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runChildTest(marker: string, runtimeValue?: string): SpawnSyncReturns<Buffer> {
///   return spawnSync(process.execPath, [__filename, '--exact', 'child_process_environment_case'], {
///     env: { [CHILD_MARKER]: marker, ...(runtimeValue === undefined ? {} : { XDG_RUNTIME_DIR: runtimeValue }) },
///   });
/// }
/// ```
fn run_child_test(
    marker: &str,
    runtime_value: Option<&OsStr>,
) -> Output {
    // `std::env::current_exe()` returns the path of this test binary.
    let test_binary: PathBuf = std::env::current_exe().expect("find test binary");
    // What:
    // `Command::new(test_binary)` describes a child started from that test binary.
    // Why:
    // The child runs the same file's child test function with its own environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnCommand(currentExe);
    // ```
    let mut command: Command = Command::new(test_binary);
    // What:
    // `.arg(...)` adds one argument,
    // `.env_clear()` removes every inherited variable,
    // and `.env(name, value)` adds one variable of our own.
    // Why:
    // The child must see only the marker and the runtime value the parent chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['--exact', 'child_process_environment_case', '--nocapture']);
    // command.env = { [CHILD_MARKER]: marker };
    // ```
    command
        .arg("--exact")
        .arg("child_process_environment_case")
        .arg("--nocapture")
        .env_clear()
        .env(CHILD_MARKER, marker);
    // What:
    // `var_os` reads a variable of this process and answers `None` when it is unset.
    // Why:
    // The child is the same test binary. This variable tells it that its places were chosen on purpose,
    // so it makes no empty home of its own and the unset runtime folder stays unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.MONOCHROMATIC_REAL_HOME !== undefined) env.MONOCHROMATIC_REAL_HOME = process.env.MONOCHROMATIC_REAL_HOME;
    // ```
    if let Some(real_home) = std::env::var_os("MONOCHROMATIC_REAL_HOME") {
        command.env("MONOCHROMATIC_REAL_HOME", real_home);
    }
    // `if let Some(value) = runtime_value` adds `XDG_RUNTIME_DIR` only when this case sets it.
    if let Some(value) = runtime_value {
        command.env("XDG_RUNTIME_DIR", value);
    }
    // What:
    // `.output()` runs the child to completion and captures its output.
    // Why:
    // The parent checks the exit status and shows the child's words on failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return child.output();
    // ```
    return command.output().expect("run child test");
}

/// A new prompt gets its own private folder directly under the runtime folder.
#[test]
fn one_prompt_gets_one_private_folder_of_its_own() {
    // `DisposableFolder::new` makes the test's own scratch folder under the build folder.
    let fixture: DisposableFolder = DisposableFolder::new("own-folders");
    // `.runtime()` makes a private stand-in for `$XDG_RUNTIME_DIR` and returns its path.
    let runtime: PathBuf = fixture.runtime();
    // `ResultsFolder::create_in` makes the first prompt's folder under that runtime folder.
    let first: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make first results folder");
    // A second call makes another prompt's folder in the same runtime folder.
    let second: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make second results folder");
    assert_ne!(first.path(), second.path());
    // Both folders sit directly under the runtime folder.
    assert_eq!(first.path().parent(), Some(runtime.as_path()));
    assert_eq!(second.path().parent(), Some(runtime.as_path()));
    // What:
    // `fs::metadata(...).permissions().mode()` reads a folder's raw mode bits,
    // and `& PERMISSION_BITS` keeps only the permission bits.
    // Why:
    // The design requires each prompt's folder to be `0700`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = statSync(first.path).mode & 0o777;
    // ```
    let first_mode: u32 = fs::metadata(first.path())
        .expect("read first results folder metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS;
    assert_eq!(first_mode, PRIVATE_FOLDER_MODE);
    // The folder's name identifies the program that owns it.
    let first_name: String = first
        .path()
        .file_name()
        .expect("results folder has a name")
        .to_string_lossy()
        .into_owned();
    assert!(
        first_name.starts_with("async-prompt-"),
        "results folder name: {first_name}"
    );
    // Both owners remove their folders when they drop here.
    drop(first);
    drop(second);
    // `fs::read_dir` lists what is left in the runtime folder; nothing should remain.
    assert!(
        fs::read_dir(&runtime)
            .expect("list runtime folder")
            .next()
            .is_none()
    );
}

/// What:
/// Checks whether one byte is a lowercase hexadecimal digit or the starting letter.
/// `u8` is one byte of text;
/// its siblings `char` and `u32` would hold a character or a number and need a conversion for bytes.
/// Why:
/// Encoded path parts hold only these ASCII bytes,
/// which no file system can treat as a separator or a special name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLowercaseHexadecimalDigit(byte: number): boolean {
///   return (byte >= 48 && byte <= 57) || (byte >= 97 && byte <= 102) || byte === 120;
/// }
/// ```
fn is_lowercase_hexadecimal_digit(byte: u8) -> bool {
    // What:
    // `is_ascii_digit()` checks `0` to `9`,
    // and the range `b'a'..=b'f'` with `.contains(&byte)` checks the lowercase hex letters.
    // The starting letter `x` is allowed because the first part begins with it.
    // Why:
    // The first part carries `x` and every other byte is one of the hexadecimal digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (byte >= 48 && byte <= 57) || (byte >= 97 && byte <= 102) || byte === 120;
    // ```
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte) || byte == b'x';
}

/// Every encoded segment name has safe components and decodes back to the same name.
#[test]
fn encoded_segment_names_have_safe_parts_and_decode_back() {
    // What:
    // The list holds the hostile names this test encodes:
    // parent and current folder steps,
    // slashes,
    // control characters,
    // an empty name,
    // a multi-byte character and a name longer than one file name.
    // Why:
    // These are the shapes that could leave the folder or break a plain file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = ['..', '.', '/', '../outside', 'a/b', 'line\n\t\r\x1b', '', 'é', 'é'.repeat(200)];
    // ```
    let long_name: String = "é".repeat(LONG_NAME_REPEAT);
    let names: [&str; 9] = [
        "..",
        ".",
        "/",
        "../outside",
        "with/slash",
        "control\n\t\r\u{1b}\u{7f}",
        "",
        "é",
        &long_name,
    ];
    for name in names {
        let parts: Vec<String> = encoded_file_name_parts(name);
        assert!(!parts.is_empty(), "no parts for {name:?}");
        for (index, part) in parts.iter().enumerate() {
            assert!(!part.is_empty(), "empty part for {name:?}");
            assert_ne!(part, ".", "dot part for {name:?}");
            assert_ne!(part, "..", "parent part for {name:?}");
            assert!(!part.contains('/'), "slash part {part} for {name:?}");
            assert!(!part.contains('\0'), "NUL part for {name:?}");
            assert!(
                part.bytes().all(is_lowercase_hexadecimal_digit),
                "foreign byte in part {part} for {name:?}"
            );
            if index > 0 && index < parts.len() - 1 {
                assert_eq!(
                    part.len(),
                    EXPECTED_NAME_CHUNK_LENGTH,
                    "non-final part length for {name:?}"
                );
            }
        }
        // The last file name also carries the `.result` suffix and must fit one file name.
        let last_file_name_length: usize = parts[parts.len() - 1].len() + RESULT_FILE_SUFFIX.len();
        assert!(
            last_file_name_length <= MAXIMUM_RESULT_FILE_NAME_BYTES,
            "last file name length {last_file_name_length} for {name:?}"
        );
        let relative_path: PathBuf = result_relative_path(&parts);
        assert_eq!(
            decode_segment_name_from_relative_path(&relative_path).as_deref(),
            Some(name)
        );
    }
}

/// Malformed relative paths do not decode to a segment name.
#[test]
fn malformed_relative_paths_do_not_decode() {
    // Each entry is a path shape the encoder never writes.
    let malformed: [&str; 8] = [
        "",
        "x.result.tmp",
        "g.result",
        "x2.result",
        "xzz.result",
        "x/61.result",
        "../x.result",
        "/x.result",
    ];
    for path_text in malformed {
        assert_eq!(
            decode_segment_name_from_relative_path(Path::new(path_text)),
            None,
            "{path_text}"
        );
    }
}

/// Hostile names write and read back whole,
/// and no file appears outside the prompt folder.
#[test]
fn hostile_segment_names_stay_inside_the_folder_and_come_back() {
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("hostile-names");
    let runtime: PathBuf = fixture.runtime();
    let folder: ResultsFolder = ResultsFolder::create_in(&runtime).expect("make results folder");
    let long_name: String = "é".repeat(LONG_NAME_REPEAT);
    // The pairs are this test's hostile segment names and the result text each must keep whole.
    let cases: [(&str, &str); 8] = [
        ("..", "parent step"),
        ("../outside", "parent and slash"),
        ("/", "slash only"),
        ("a/b/c", "slashes"),
        ("line\nbreak\ttab\rreturn\u{1b}\u{7f}", "control characters"),
        ("", "empty name"),
        ("é", "multi-byte character"),
        (&long_name, "very long name"),
    ];
    for (name, text) in cases {
        // What:
        // `match folder.write_result(...)` reads the success or failure variant of the `Result`.
        // Why:
        // A failed write must stop the test with the name and the error it carried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { folder.writeResult(name, text); } catch (error) { throw new Error(`${name}: ${error}`); }
        // ```
        match folder.write_result(name, text) {
            Ok(()) => {}
            Err(error) => panic!("write result for {name:?}: {error}"),
        }
    }
    // What:
    // `folder.read_results()` reads every result present into a map by segment name.
    // Why:
    // Each hostile name must come back exactly with its own whole text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results = folder.readResults();
    // ```
    let results = folder.read_results();
    assert_eq!(results.len(), cases.len());
    for (name, text) in cases {
        assert_eq!(
            results.get(name).map(String::as_str),
            Some(text),
            "{name:?}"
        );
    }
    // The runtime folder holds only this prompt's folder; no result escaped beside it.
    let runtime_entries: Vec<PathBuf> = fs::read_dir(&runtime)
        .expect("list runtime folder")
        .map(|entry| {
            return entry.expect("read runtime entry").path();
        })
        .collect();
    assert_eq!(runtime_entries.len(), 1);
    assert_eq!(
        runtime_entries.first().map(PathBuf::as_path),
        Some(folder.path())
    );
    // One result file is readable and writable only by its owner.
    let short_parts: Vec<String> = encoded_file_name_parts("..");
    let short_relative: PathBuf = result_relative_path(&short_parts);
    let short_file: PathBuf = folder.path().join(short_relative);
    let folder_path: PathBuf = folder.path().to_path_buf();
    let short_mode: u32 = fs::metadata(&short_file)
        .expect("read result file metadata")
        .permissions()
        .mode()
        & PERMISSION_BITS;
    assert_eq!(short_mode, OWNER_ONLY_FILE_MODE);
    // Dropping the owner removes the folder and everything inside it.
    drop(folder);
    assert!(!folder_path.exists());
}

/// A reader running beside writers sees only whole results,
/// never a partial write.
#[test]
fn writers_and_a_reader_work_at_once() {
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("writers-and-reader");
    let runtime: PathBuf = fixture.runtime();
    // What:
    // `Arc::new(...)` wraps the owner value in a reference-counted pointer
    // so the main thread and both writers share the same folder.
    // Why:
    // The writers and the reader act on one prompt's results folder at the same time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = new ResultsFolder(...);
    // ```
    let folder: Arc<ResultsFolder> =
        Arc::new(ResultsFolder::create_in(&runtime).expect("make results folder"));
    // `Arc::new(Barrier::new(PARTICIPANTS))` makes a starting gate for both writers and the reader.
    let start: Arc<Barrier> = Arc::new(Barrier::new(PARTICIPANTS));
    // `Arc::new(AtomicBool::new(false))` makes the shared finished flag, starting as no.
    let done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // The long name includes slashes, parent steps and multi-byte characters so nested folders are exercised too.
    let hostile_name: String = format!(
        "{}/../{}",
        "é".repeat(LONG_NAME_REPEAT / 2),
        "x".repeat(LONG_NAME_REPEAT / 2)
    );
    // The allowed values for the first writer's segment are two complete results.
    let first_a: String = full_result("first a");
    let first_b: String = full_result("first b");
    // The allowed values for the second writer's hostile segment are two complete results.
    let second_a: String = full_result("second a");
    let second_b: String = full_result("second b");
    // A list of writer handles is built so the main thread can join each one.
    let mut writer_handles = Vec::new();
    // What:
    // The loop starts one writer thread per configuration in this test.
    // Why:
    // Two writers write different segment names beside the reader at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const writer of writers) { /* start thread */ }
    // ```
    for writer_index in 0..WRITER_COUNT {
        // Each writer gets the shared folder, start gate and finished flag through `clone()`.
        let writer_folder: Arc<ResultsFolder> = Arc::clone(&folder);
        let writer_start: Arc<Barrier> = Arc::clone(&start);
        // The writer writes the same segment name each time and alternates two whole payloads.
        // What:
        // `.clone()` makes a second owned copy of a `String`,
        // because the thread closure takes ownership of its values and the main thread still needs the originals.
        // Its sibling borrowing with `&` would only lend the text for the length of a call.
        // Why:
        // Each writer thread needs its own owned copy of the name and both payloads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writerName = hostileName;
        // ```
        let writer_name: String = if writer_index == 0 {
            String::from("shared-segment")
        } else {
            hostile_name.clone()
        };
        // `.clone()` copies each allowed payload for this writer thread.
        let writer_a: String = if writer_index == 0 {
            first_a.clone()
        } else {
            second_a.clone()
        };
        // `.clone()` copies the second allowed payload for this writer thread.
        let writer_b: String = if writer_index == 0 {
            first_b.clone()
        } else {
            second_b.clone()
        };
        // `thread::spawn` runs this closure beside the test until it finishes.
        let handle = thread::spawn(move || {
            writer_start.wait();
            for write_number in 0..WRITES_PER_WRITER {
                let text: &str = if write_number % 2 == 0 {
                    &writer_a
                } else {
                    &writer_b
                };
                writer_folder
                    .write_result(&writer_name, text)
                    .expect("write result beside reader");
            }
        });
        writer_handles.push(handle);
    }
    // The reader thread gets its own copies of the shared values and allowed texts.
    let reader_folder: Arc<ResultsFolder> = Arc::clone(&folder);
    let reader_start: Arc<Barrier> = Arc::clone(&start);
    let reader_done: Arc<AtomicBool> = Arc::clone(&done);
    // `.clone()` copies each shared name and payload for the reader thread.
    let reader_hostile_name: String = hostile_name.clone();
    let reader_first_a: String = first_a.clone();
    let reader_first_b: String = first_b.clone();
    let reader_second_a: String = second_a.clone();
    let reader_second_b: String = second_b.clone();
    // What:
    // `thread::spawn` starts the reader loop beside the writers.
    // Why:
    // The reader reads the folder repeatedly while results are being replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = spawnThread(() => { /* loop until done */ });
    // ```
    let reader_handle = thread::spawn(move || {
        reader_start.wait();
        // The loop reads while the writers are still running.
        while !reader_done.load(Ordering::Relaxed) {
            let results = reader_folder.read_results();
            for (name, text) in results {
                if name == "shared-segment" {
                    assert!(
                        text == reader_first_a || text == reader_first_b,
                        "torn or unknown result for shared-segment: {text:?}"
                    );
                } else if name == reader_hostile_name {
                    assert!(
                        text == reader_second_a || text == reader_second_b,
                        "torn or unknown result for hostile segment: {text:?}"
                    );
                } else {
                    panic!("unexpected segment name in results: {name:?}");
                }
            }
            // `yield_now` lets the writers run instead of looping without pause.
            thread::yield_now();
        }
    });
    for handle in writer_handles {
        handle.join().expect("join writer");
    }
    // What:
    // `.store(true, Ordering::Relaxed)` sets the finished flag so the reader leaves its loop.
    // Why:
    // Once both writers finished, the reader has no more writes to observe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // done = true;
    // ```
    done.store(true, Ordering::Relaxed);
    reader_handle.join().expect("join reader");
    // After both writers finished, each segment holds one of its complete values.
    let final_results = folder.read_results();
    let shared_result: &str = final_results
        .get("shared-segment")
        .expect("shared result present")
        .as_str();
    assert!(shared_result == first_a || shared_result == first_b);
    let hostile_result: &str = final_results
        .get(&hostile_name)
        .expect("hostile result present")
        .as_str();
    assert!(hostile_result == second_a || hostile_result == second_b);
    // `Arc::try_unwrap` takes the owner value back when this is the last reference,
    // so the fixture checks the folder is removed when the owner drops.
    let folder_owner: ResultsFolder = match Arc::try_unwrap(folder) {
        Ok(value) => value,
        Err(_) => panic!("the reader or a writer still holds the results folder"),
    };
    let folder_path: PathBuf = folder_owner.path().to_path_buf();
    drop(folder_owner);
    assert!(!folder_path.exists());
}

/// An unset,
/// empty,
/// relative or unusable runtime folder makes no results folder and reads empty.
#[test]
fn an_unusable_runtime_folder_makes_no_folder() {
    // `OsStr::new` borrows a fixed text as an operating system text for the pure builder.
    assert_eq!(
        runtime_directory_from(OperatingSystem::Unix, None, None),
        None
    );
    assert_eq!(
        runtime_directory_from(OperatingSystem::Unix, Some(OsStr::new("")), None),
        None
    );
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Unix,
            Some(OsStr::new("relative-runtime")),
            None
        ),
        None
    );
    let absolute_runtime: PathBuf = PathBuf::from("/run/user/example");
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Unix,
            Some(absolute_runtime.as_os_str()),
            None
        ),
        Some(absolute_runtime.clone())
    );
    // Unix ignores a temporary-folder value and still requires an absolute XDG runtime folder.
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Unix,
            None,
            Some(absolute_runtime.as_os_str())
        ),
        None
    );
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("unusable-runtime");
    let missing_runtime: PathBuf = fixture.path().join("missing-runtime");
    assert!(create_results_folder_in(&missing_runtime).is_err());
    // The missing runtime folder is not created as a side effect.
    assert!(!missing_runtime.exists());
    assert!(ResultsFolder::create_in(&missing_runtime).is_err());
    // A file where the runtime folder should be is refused too.
    let file_runtime: PathBuf = fixture.path().join("runtime-file");
    fs::write(&file_runtime, "not a folder").expect("make file where runtime folder goes");
    assert!(create_results_folder_in(&file_runtime).is_err());
    // A relative runtime path is refused without making anything beside the current folder.
    assert!(create_results_folder_in(Path::new(RELATIVE_RUNTIME_VALUE)).is_err());
    // Reading a folder that does not exist gives an empty map.
    assert!(read_results(&missing_runtime).is_empty());
}

/// On Windows an absolute XDG runtime folder wins over the per-user temporary folder.
#[test]
fn windows_runtime_directory_prefers_an_absolute_xdg_runtime_folder() {
    let xdg: PathBuf = PathBuf::from("C:\\Users\\example\\runtime");
    let temp: PathBuf = PathBuf::from("C:\\Users\\example\\AppData\\Local\\Temp");
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Windows,
            Some(xdg.as_os_str()),
            Some(temp.as_os_str())
        ),
        Some(xdg.clone())
    );
    assert_eq!(
        runtime_directory_from(OperatingSystem::Windows, Some(xdg.as_os_str()), None),
        Some(xdg)
    );
}

/// On Windows a relative or empty XDG runtime folder falls back to the per-user temporary folder.
#[test]
fn windows_runtime_directory_falls_back_to_the_per_user_temporary_folder() {
    let temp: PathBuf = PathBuf::from("C:\\Users\\example\\AppData\\Local\\Temp");
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("relative\\runtime")),
            Some(temp.as_os_str())
        ),
        Some(temp.clone())
    );
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("")),
            Some(temp.as_os_str())
        ),
        Some(temp.clone())
    );
    assert_eq!(
        runtime_directory_from(OperatingSystem::Windows, None, Some(temp.as_os_str())),
        Some(temp)
    );
}

/// Windows without an absolute XDG runtime folder or an absolute temporary folder has no runtime folder.
#[test]
fn windows_runtime_directory_refuses_unusable_values() {
    assert_eq!(
        runtime_directory_from(OperatingSystem::Windows, None, None),
        None
    );
    assert_eq!(
        runtime_directory_from(OperatingSystem::Windows, None, Some(OsStr::new(""))),
        None
    );
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Windows,
            None,
            Some(OsStr::new("relative\\temp"))
        ),
        None
    );
    assert_eq!(
        runtime_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("relative\\runtime")),
            Some(OsStr::new("relative\\temp"))
        ),
        None
    );
}

/// The owner removes the folder on drop,
/// on an explicit call and when it ends by a panic.
#[test]
fn the_folder_is_removed_when_its_owner_ends_normally_and_by_panic() {
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("removal");
    let runtime: PathBuf = fixture.runtime();
    // The ordinary end: dropping the owner removes the folder and its result.
    let dropped_folder: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make dropped folder");
    let dropped_path: PathBuf = dropped_folder.path().to_path_buf();
    dropped_folder
        .write_result("segment", "whole result")
        .expect("write result before drop");
    assert!(dropped_path.exists());
    drop(dropped_folder);
    assert!(!dropped_path.exists());
    // The explicit end reports success and can be called twice.
    let mut removed_folder: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make explicitly removed folder");
    let explicitly_removed_path: PathBuf = removed_folder.path().to_path_buf();
    assert!(removed_folder.remove().is_ok());
    assert!(!explicitly_removed_path.exists());
    assert!(removed_folder.remove().is_ok());
    drop(removed_folder);
    // A folder already removed by something else counts as removed by drop.
    let externally_removed_folder: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make externally removed folder");
    let externally_removed_path: PathBuf = externally_removed_folder.path().to_path_buf();
    fs::remove_dir_all(&externally_removed_path).expect("remove folder outside its owner");
    drop(externally_removed_folder);
    assert!(!externally_removed_path.exists());
    // The panic end: unwinding drops the owner and still removes the folder.
    let mut panic_path: PathBuf = PathBuf::new();
    // What:
    // `std::panic::catch_unwind(...)` runs the closure and catches an unwinding panic,
    // and `AssertUnwindSafe` promises the closure's shared state is safe to use after catching it.
    // Why:
    // The test checks that the folder is gone after the owner panics without ending the test process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { /* create owner, write result, panic */ } catch { /* check folder gone */ }
    // ```
    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let panicking_folder: ResultsFolder =
            ResultsFolder::create_in(&runtime).expect("make panicking folder");
        panic_path = panicking_folder.path().to_path_buf();
        panicking_folder
            .write_result("segment", "result before panic")
            .expect("write result before panic");
        panic!("owner ends by panic");
    }));
    assert!(panic_result.is_err());
    assert!(!panic_path.exists());
}

/// A failed removal is reported and the owner still tries to remove the folder when it drops.
#[test]
fn a_failed_removal_is_reported() {
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("removal-failure");
    let runtime: PathBuf = fixture.runtime();
    let mut folder: ResultsFolder =
        ResultsFolder::create_in(&runtime).expect("make results folder");
    let folder_path: PathBuf = folder.path().to_path_buf();
    folder
        .write_result("segment", "kept until removal")
        .expect("write result");
    // What:
    // `fs::Permissions::from_mode(READ_ONLY_FOLDER_MODE)` builds the `0500` mode,
    // and `fs::set_permissions` makes the runtime folder read-only.
    // Why:
    // Removing the prompt folder needs to remove entries inside the runtime folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(runtime, READ_ONLY_FOLDER_MODE);
    // ```
    fs::set_permissions(&runtime, fs::Permissions::from_mode(READ_ONLY_FOLDER_MODE))
        .expect("make runtime folder read-only");
    // A probe tells whether this account is actually refused a write, since root is not.
    let probe_path: PathBuf = runtime.join("probe");
    let write_refused: bool = fs::write(&probe_path, "probe").is_err();
    let removal_result: Result<(), String> = folder.remove();
    // Restore the runtime folder's mode so the fixture can clean up after the test.
    fs::set_permissions(&runtime, fs::Permissions::from_mode(RESTORED_RUNTIME_MODE))
        .expect("restore runtime folder mode");
    if write_refused {
        assert!(removal_result.is_err());
        assert!(folder_path.exists());
    } else {
        // On an account that can write anyway, the removal succeeds and the probe is cleaned by the fixture.
        assert!(removal_result.is_ok());
        assert!(!folder_path.exists());
    }
    drop(folder);
    assert!(!folder_path.exists());
}

/// The environment entry point makes its folder under the disposable runtime folder and refuses unset or relative ones.
#[test]
fn results_folder_creates_itself_from_the_process_environment() {
    // `DisposableFolder::new` makes this test's scratch folder.
    let fixture: DisposableFolder = DisposableFolder::new("environment");
    let runtime: PathBuf = fixture.runtime();
    // The set case makes a folder under the disposable runtime folder and removes it again.
    let set_output: Output = run_child_test(CHILD_RUNTIME_SET, Some(runtime.as_os_str()));
    assert!(
        set_output.status.success(),
        "set child failed: {}",
        String::from_utf8_lossy(&set_output.stderr)
    );
    assert!(
        fs::read_dir(&runtime)
            .expect("list runtime folder")
            .next()
            .is_none()
    );
    // The unset case makes no folder and reports a failure.
    let unset_output: Output = run_child_test(CHILD_RUNTIME_UNSET, None);
    assert!(
        unset_output.status.success(),
        "unset child failed: {}",
        String::from_utf8_lossy(&unset_output.stderr)
    );
    // The relative case makes no folder and reports a failure.
    let relative_output: Output = run_child_test(
        CHILD_RUNTIME_RELATIVE,
        Some(OsStr::new(RELATIVE_RUNTIME_VALUE)),
    );
    assert!(
        relative_output.status.success(),
        "relative child failed: {}",
        String::from_utf8_lossy(&relative_output.stderr)
    );
}

/// The child arm checks one process-environment case and does nothing in an ordinary test run.
#[test]
fn child_process_environment_case() {
    // What:
    // `std::env::var(CHILD_MARKER)` gives the marker text or an error when it is unset.
    // `let Ok(marker) = ... else { return; }` leaves the ordinary test run before any assertion.
    // Why:
    // Only the child started by the parent carries the marker and checks the case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[CHILD_MARKER] === undefined) return;
    // ```
    let Ok(marker) = std::env::var(CHILD_MARKER) else {
        return;
    };
    // `match marker.as_str()` chooses the case the parent started.
    match marker.as_str() {
        CHILD_RUNTIME_SET => {
            // `env::var_os("XDG_RUNTIME_DIR")` reads the runtime folder value handed to this child.
            let runtime: PathBuf =
                PathBuf::from(env::var_os("XDG_RUNTIME_DIR").expect("child has a runtime folder"));
            let mut folder: ResultsFolder = ResultsFolder::create().expect("create results folder");
            // The folder sits directly under the runtime folder from the environment.
            assert_eq!(folder.path().parent(), Some(runtime.as_path()));
            let folder_path: PathBuf = folder.path().to_path_buf();
            folder
                .write_result("segment", "result text")
                .expect("write result");
            assert_eq!(
                folder.read_results().get("segment").map(String::as_str),
                Some("result text")
            );
            folder.remove().expect("remove results folder");
            assert!(!folder_path.exists());
        }
        CHILD_RUNTIME_UNSET => {
            assert!(ResultsFolder::create().is_err());
        }
        CHILD_RUNTIME_RELATIVE => {
            assert!(ResultsFolder::create().is_err());
        }
        other => panic!("unknown child marker: {other}"),
    }
}

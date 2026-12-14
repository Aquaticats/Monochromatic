//! What:
//! End-to-end tests of the built `search-shadow` binary:
//! it is started through a symlink named `rg`,
//! with a fake "real" `rg` script on PATH,
//! exactly as agents will meet it.
//! Why:
//! The unit tests prove the pieces.
//! Only a real process shows that the priority is applied and the exit codes are right
//! and the arguments arrive untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.integration.test.ts
//! const result = spawnSync(path.join(shadowDirectory, 'rg'), ['foo'], { env: { PATH } });
//! ```

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// `use std::fs;` imports the file-system module (write scripts / make links).
/// Why:
/// The fixtures are files in temporary directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::fs::File;` imports the type that opens a file,
/// so a test can hand one to a child as its standard input.
/// Why:
/// The wide-walk refusal now turns on whether the input is readable and whether `--files` reads it,
/// and only a real redirected file shows the second case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text,
/// and `use std::os::unix::ffi::OsStringExt;` imports a trait that adds `OsString::from_vec`
/// (which builds one from raw bytes).
/// Why:
/// One test sends an argument that is not valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = Buffer.from([0xff]);
/// ```
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

/// What:
/// `use std::path::Path;` imports the borrowed path type,
/// and `PathBuf` (below) the owned one.
/// Why:
/// A path the fixture keeps in a struct must own its text,
/// so the borrowed view would dangle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses plain strings for both.
/// ```
use std::path::Path;

/// What:
/// `use std::ffi::OsStr;` imports the borrowed operating-system text,
/// which names a directory whose bytes need not be valid UTF-8,
/// and `use std::os::unix::ffi::OsStrExt;` imports the trait that adds `OsStr::from_bytes`,
/// which builds one from a list of raw bytes.
/// Why:
/// One test passes a directory name whose last byte is `0xFF`,
/// which no string literal can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xff]);
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that adds `Permissions::from_mode`,
/// which builds a file's permission word from its bits.
/// Why:
/// One control needs a file this user may not read,
/// and `0o000` is that mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// `PathBuf` is the owned path (`&Path` is the borrowed sibling and `Path` alone the unsized one).
use std::path::PathBuf;

/// Imports `Command` (start a program),
/// `ExitStatus` (how it ended),
/// `Output` (its collected result),
/// and `Stdio` (what each of its streams is attached to).
use std::process::{
    Command,
    ExitStatus,
    Output,
    Stdio,
};

/// What:
/// `use std::ffi::CStr;` imports C's own text type,
/// which is what the C library writes a terminal's name into.
/// Why:
/// The pseudo-terminal this file opens is named by the C library,
/// and its name is a NUL-terminated buffer rather than Rust's `&str`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is already text.
/// ```
use std::ffi::CStr;
/// What:
/// `use std::io::Read;` imports the trait that adds `read` to a file,
/// which is how the master end of a terminal is read.
/// Why:
/// Everything the shadow writes at a terminal is read from the master end,
/// one chunk at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::io::Read;
/// What:
/// `use std::os::fd::{AsRawFd, FromRawFd};` imports the trait that adds `File::from_raw_fd`,
/// which takes ownership of a descriptor the C library opened,
/// and the trait that adds `File::as_raw_fd`,
/// which lends that descriptor's number to a C function again.
/// Why:
/// `posix_openpt` answers a bare descriptor number,
/// and a `File` is what closes it when the test is done with it,
/// while the flag that makes the read non-blocking is set through that same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node hands back a stream.
/// ```
use std::os::fd::{
    AsRawFd,
    FromRawFd,
};
/// What:
/// `use std::os::unix::fs::OpenOptionsExt;` imports the trait that adds `custom_flags`
/// to the options that open a file.
/// Why:
/// The terminal's slave is opened with `O_NOCTTY`,
/// so it never becomes the controlling terminal of the process that runs the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::os::unix::fs::OpenOptionsExt;

/// Imports the exit code for a real tool that was found but could not be started.
use search_shadow::constants::EXEC_FAILED_EXIT_CODE;
/// Imports the exit code for a missing real tool and the priority level the shim uses.
use search_shadow::constants::NOT_FOUND_EXIT_CODE;
/// What:
/// `use search_shadow::constants::SHADOWED_NAMES;` imports the names the `link` subcommand shadows,
/// the same declaration that subcommand iterates.
/// Why:
/// The link assertions must cover every shadowed name,
/// so a name added to the source list cannot silently escape the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHADOWED_NAMES } from 'search_shadow/constants';
/// ```
use search_shadow::constants::SHADOWED_NAMES;
use search_shadow::priority::LOWEST_BEST_EFFORT_LEVEL;

/// What:
/// `use search_shadow::announce::{Announcement, run_announced};` imports the child run of the announcement
/// (`--version` and `--help`) and the two requests it answers.
/// Why:
/// The control of the start check's refusal must reach the announced path,
/// which is the path a `--version` run takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Announcement, runAnnounced } from 'search-shadow/announce';
/// ```
use search_shadow::announce::{
    Announcement,
    run_announced,
};
/// What:
/// `use search_shadow::output_cap::{CappedStreams, run_capped};` imports the capped run of the real tool
/// and the pair of answers the cap turns on.
/// Why:
/// The control of the start check's refusal must reach the capped path,
/// which is the path every stream that is not a terminal takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CappedStreams, runCapped } from 'search-shadow/output-cap';
/// ```
use search_shadow::output_cap::{
    CappedStreams,
    run_capped,
};
/// What:
/// `use search_shadow::shadow_identity::ARRIVAL_VARIABLE;` imports the name of the variable a shadow puts in the
/// environment of the program it starts.
/// Why:
/// A start that replaces the shadow's process writes `exec`,
/// and a start that runs a child writes `spawn`,
/// so the value is what tells the two paths apart in a real run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARRIVAL_VARIABLE } from 'search-shadow/shadow-identity';
/// ```
use search_shadow::shadow_identity::ARRIVAL_VARIABLE;

/// What:
/// `use search_shadow::refused_start::exit_status_part;` imports the sentence a refused start ends with,
/// which says what the status `126` means.
/// Why:
/// The control compares what the program printed with the sentence the crate builds,
/// so the two cannot drift and no control types the words again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exitStatusPart } from 'search-shadow/refused-start';
/// ```
use search_shadow::refused_start::exit_status_part;

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` pastes in at compile time
/// the path of the freshly built binary.
/// `env!` is a macro (the `!`) that reads a build-time variable Cargo sets for integration tests.
/// Why:
/// The tests must run the real binary and not a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `fn write_script(directory: &Path, name: &str, body: &str)` declares a helper that writes an executable shell
/// script into `directory`.
/// Why:
/// The fake "real" tool is a script that prints its arguments and its own disk priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(directory: string, name: string, body: string): void { ... }
/// ```
fn write_script(
    directory: &Path,
    name: &str,
    body: &str,
) {
    // What:     The shadow starts this script as the real tool.
    // Why:      A write descriptor this process held on it would be inherited by a child of
    //           another test thread, and the start would be refused with `ETXTBSY`
    //           (issue 6527), so a child process writes it.
    crate::through_a_child_process::write_program(
        directory.join(name).as_path(),
        format!("#!/bin/sh\n{body}\n").as_bytes(),
    );
}

/// A fake real `rg` that prints its arguments and the disk priority it runs with.
const REAL_RG_BODY: &str = "printf 'REAL %s\\n' \"$*\"\nionice -p $$";

/// What:
/// `fn make_world(...)` declares a helper that builds the two PATH directories:
/// one holding the `rg` shadow link and one holding the fake real `rg`.
/// It returns the temporary directory (kept alive by the caller so it is not deleted early)
/// and the PATH text.
/// Why:
/// Every test starts from the same arrangement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): { root: string; pathVariable: string } { ... }
/// ```
fn make_world() -> (tempfile::TempDir, String) {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory = root.path().join("shadow");
    let real_directory = root.path().join("real");
    fs::create_dir(&shadow_directory).expect("make the shadow directory");
    fs::create_dir(&real_directory).expect("make the real directory");
    // Shadow links and fake real tools for the tools the tests drive; grep, find and bfs print which tool answered.
    for name in ["rg", "grep", "find", "bfs"] {
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    write_script(&real_directory, "rg", REAL_RG_BODY);
    write_script(&real_directory, "grep", "printf 'REAL grep %s\\n' \"$*\"");
    write_script(&real_directory, "find", "printf 'REAL find %s\\n' \"$*\"");
    write_script(&real_directory, "bfs", "printf 'REAL bfs %s\\n' \"$*\"");
    let path_variable = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// What:
/// `fn run_rg(...) -> Output` declares a helper that runs the shadow link
/// with the given arguments,
/// working directory,
/// PATH and extra environment,
/// with standard input attached to nothing.
/// Why:
/// Standard input must not be a pipe,
/// or the policy would take the run for a piped search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRg(root, args, cwd, pathVariable, env): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_rg(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    return run_tool(
        root,
        "rg",
        arguments,
        working_directory,
        path_variable,
        extra_env,
    );
}

/// What:
/// `fn run_tool(...) -> Output` declares the general helper:
/// it runs the shadow link with the given tool name and PATH as text.
/// Why:
/// The `grep` and `find` tests use the same arrangement as `rg` under a different name,
/// and all but the two of issue 6775 spell PATH as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTool(root, name, args, cwd, pathVariable, env): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_tool(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    // `OsStr::new(path_variable)` lends the text in the operating-system form the helper below takes, without
    // copying it.
    return run_tool_with_path_variable(
        root,
        name,
        arguments,
        working_directory,
        Some(OsStr::new(path_variable)),
        extra_env,
    );
}

/// What:
/// `fn run_tool_with_path_variable(...) -> Output` is the helper every runner above is built on:
/// it runs the shadow link `name` of `root` with the given arguments,
/// working directory,
/// PATH and extra environment,
/// with standard input attached to nothing.
/// `Option<&OsStr>` is a PATH that may be absent (`None`,
/// the sibling of `Some`) or present as operating-system text,
/// which carries any bytes at all.
/// Why:
/// Issue 6775 needs a PATH holding bytes that no text type can carry,
/// and a process that holds no PATH at all,
/// and `&str` names neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runToolWithPathVariable(root, name, args, cwd, pathVariable: Buffer | undefined, env): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_tool_with_path_variable(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: Option<&OsStr>,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(root.join("shadow").join(name));
    command.args(arguments);
    command.current_dir(working_directory);
    // `env_clear()` starts the child with no variables at all, so a PATH this test does not set is truly absent.
    command.env_clear();
    // What:     `if let Some(value) = path_variable` sets PATH only when the test gave one; `value` is the borrowed
    // operating-system text and the process API copies it as it is.
    // Why:      The test of the "no PATH at all" state has to start the shadow without that variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pathVariable !== undefined) command.env('PATH', pathVariable);
    // ```
    if let Some(value) = path_variable {
        command.env("PATH", value);
    }
    for (key, value) in extra_env {
        command.env(key, value);
    }
    command.stdin(Stdio::null());
    return command.output().expect("run the shadow");
}

/// What:
/// `fn texts(items: &[&str]) -> Vec<OsString>` declares a helper turning borrowed text slices into owned
/// operating-system texts.
/// Why:
/// `run_rg` takes arguments in the shape the process API wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]) => items;
/// ```
fn texts(items: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// What:
/// `fn a_path_whose_first_entry_is_not_text(entry: &[u8], rest: &str) -> OsString` builds a PATH value whose first
/// entry is the given raw bytes and whose remaining entries are the given text.
/// Why:
/// Issue 6775's shape is one entry that is not valid text standing before the entries that hold the tools,
/// and no text type can spell that value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: Buffer = Buffer.concat([Buffer.from(entry), Buffer.from(':'), Buffer.from(rest)]);
/// ```
fn a_path_whose_first_entry_is_not_text(
    entry: &[u8],
    rest: &str,
) -> OsString {
    // What:     `Vec::new()` starts an empty byte buffer; `extend_from_slice` appends bytes to it and `push` appends
    // one byte.
    // Why:      The value is built as bytes because one of its entries is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.concat([Buffer.from(entry), Buffer.from(':'), Buffer.from(rest)]);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(entry);
    // `b':'` is the separator this platform's path list uses.
    bytes.push(b':');
    bytes.extend_from_slice(rest.as_bytes());
    // `OsString::from_vec(bytes)` takes the buffer and answers operating-system text.
    return OsString::from_vec(bytes);
}

/// What:
/// `fn run_rg_with_piped_stdin(...) -> Output` declares a helper that runs the `rg` shadow link with standard input
/// attached to a pipe and no extra environment.
/// Why:
/// The lost-input rule turns on a pipe exactly,
/// so the end-to-end case needs a real one.
/// `Command::output` closes the write end at once,
/// so the child sees a pipe at its end without any writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRgWithPipedStdin(root, args, cwd, pathVariable): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_rg_with_piped_stdin(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
) -> Output {
    return run_rg_with_piped_stdin_and_environment(
        root,
        arguments,
        working_directory,
        path_variable,
        &[],
    );
}

/// What:
/// `fn run_rg_with_piped_stdin_and_environment(...) -> Output` is the piped runner above with the extra variables a
/// case needs,
/// which is how a test hands the shadow a `RIPGREP_CONFIG_PATH`.
/// Why:
/// The refusals whose words come from a configuration file have to be driven through a real pipe,
/// and only this shape gives the child both that file and a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRgWithPipedStdinAndEnvironment(root, args, cwd, pathVariable, extraEnv): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_rg_with_piped_stdin_and_environment(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(working_directory);
    command.env_clear();
    command.env("PATH", path_variable);
    for (key, value) in extra_env {
        command.env(key, value);
    }
    // `Stdio::piped()` gives the child one end of a pipe as standard input; the parent's end closes when it reads.
    command.stdin(Stdio::piped());
    return command.output().expect("run the shadow");
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the real tool with the arguments and at the lowest best-effort priority', () => { ... });
/// ```
#[test]
fn runs_the_real_tool_with_the_arguments_at_the_lowest_best_effort_priority() {
    let (root, path_variable) = make_world();
    let output = run_rg(
        root.path(),
        &texts(&["foo", "bar"]),
        root.path(),
        &path_variable,
        &[],
    );
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();

    // `assert!(condition, "message")` stops the test with the message when the condition is false (a macro).
    assert!(
        output.status.success(),
        "the shadow failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("REAL foo bar"),
        "arguments did not arrive: {stdout}"
    );
    // Only assert the class where `ionice` exists, since the shim runs the tool at normal priority without it.
    if Path::new("/usr/bin/ionice").exists() {
        let expected = format!("best-effort: prio {LOWEST_BEST_EFFORT_LEVEL}");
        assert!(
            stdout.contains(&expected),
            "the tool did not run at {expected}: {stdout}"
        );
    }
}

/// Positive control for the test above:
/// the same script run directly does not report level 7.
#[test]
fn the_fake_tool_alone_does_not_run_at_level_seven() {
    if !Path::new("/usr/bin/ionice").exists() {
        return;
    }
    let (root, _path_variable) = make_world();
    let direct = Command::new(root.path().join("real").join("rg"))
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run the script");
    let seventh = format!("prio {LOWEST_BEST_EFFORT_LEVEL}");
    assert!(!String::from_utf8_lossy(&direct.stdout).contains(&seventh));
}

/// The policy refusal:
/// a wide walk with no path at a repository root exits 2 with the reason on stderr.
#[test]
fn refuses_a_wide_walk_with_no_path_at_a_repository_root() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo"]),
        &repository,
        &path_variable,
        &[],
    );

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refused"));
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// The `-r` ban:
/// ripgrep's `-r` is `--replace`,
/// so the shadow refuses it anywhere with no repository needed.
#[test]
fn refuses_the_short_r_flag_with_an_explanation() {
    let (root, path_variable) = make_world();

    let output = run_rg(
        root.path(),
        &texts(&["-rl", "foo"]),
        root.path(),
        &path_variable,
        &[],
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr.contains("--replace"), "{stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");

    // The long form is explicit and must still run.
    let long_form = run_rg(
        root.path(),
        &texts(&["--replace", "X", "foo"]),
        root.path(),
        &path_variable,
        &[],
    );
    assert!(String::from_utf8_lossy(&long_form.stdout).contains("REAL --replace X foo"));
}

/// A named path bounds the walk,
/// so it runs.
#[test]
fn runs_a_wide_search_when_a_path_is_named() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo", ".github"]),
        &repository,
        &path_variable,
        &[],
    );

    assert!(String::from_utf8_lossy(&output.stdout).contains("REAL --hidden foo .github"));
}

/// The escape hatch lets one deliberate full walk through.
#[test]
fn the_escape_variable_lets_a_full_walk_through() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo"]),
        &repository,
        &path_variable,
        &[("SEARCH_SHADOW_ALLOW_WIDE", "1")],
    );

    assert!(String::from_utf8_lossy(&output.stdout).contains("REAL --hidden foo"));
}

/// With no real tool anywhere on PATH,
/// the shadow says so and exits 127.
#[test]
fn exits_127_when_the_real_tool_is_missing() {
    let (root, _path_variable) = make_world();
    let only_shadow = format!("{}", root.path().join("shadow").display());

    let output = run_rg(
        root.path(),
        &texts(&["foo"]),
        root.path(),
        &only_shadow,
        &[],
    );

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no real `rg`"));
}

/// What:
/// `fn runs_the_real_tool_after_a_path_entry_that_is_not_valid_text()` is issue 6775's first control,
/// run through
/// the built binary:
/// PATH's first entry ends in byte `0xFF`,
/// the shadow's links stand behind it,
/// and the real tool
/// behind those.
/// Why:
/// A PATH is bytes,
/// and `bash` skips an entry it cannot use and runs the tool from the rest of the list (measured);
/// the shadow used to read the whole value as text,
/// fail,
/// and answer that no real tool was on PATH with status 127.
/// The tool behind the entry must run with its own standard output,
/// standard error and status.
#[test]
fn runs_the_real_tool_after_a_path_entry_that_is_not_valid_text() {
    let (root, path_variable) = make_world();
    // A plain fixture: no priority line, so a direct run and the run through the shadow print the same bytes.
    write_script(
        &root.path().join("real"),
        "rg",
        "printf 'REAL %s\\n' \"$*\"",
    );

    // What:     `root.path().join("nowhere").as_os_str().as_bytes()` reads the fixture folder's own bytes and
    // `to_vec()` copies them into a growable buffer.
    // Why:      The bad entry shares the fixture's absolute prefix, so it is one entry of this world and no other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const badEntry: Buffer = Buffer.concat([Buffer.from(root + '/nowhere'), Buffer.from([0xff])]);
    // ```
    let mut bad_entry: Vec<u8> = root.path().join("nowhere").as_os_str().as_bytes().to_vec();
    bad_entry.push(b'\xff');
    let value: OsString = a_path_whose_first_entry_is_not_text(&bad_entry, &path_variable);

    let through_shadow = run_tool_with_path_variable(
        root.path(),
        "rg",
        &texts(&["foo"]),
        root.path(),
        Some(OsStr::new(&value)),
        &[],
    );
    let direct = Command::new(root.path().join("real").join("rg"))
        .arg("foo")
        .env_clear()
        .output()
        .expect("run the real tool directly");

    assert_eq!(
        through_shadow.status.code(),
        direct.status.code(),
        "the shadow's status differs from the real tool's: {}",
        String::from_utf8_lossy(&through_shadow.stderr)
    );
    assert_eq!(through_shadow.stdout, direct.stdout);
    assert_eq!(through_shadow.stderr, direct.stderr);
}

/// What:
/// `fn an_unset_path_says_the_variable_is_missing()` is issue 6775's second control,
/// run through the built binary:
/// the shadow starts with no PATH variable at all,
/// and the same search runs once PATH is set again.
/// Why:
/// The absent variable used to be read as the empty text,
/// so the shadow answered that no real tool was on PATH and
/// sent a person to fix a variable that is not there.
/// The line has to name the state instead,
/// and the status is the one a shell gives a command it cannot find
/// (measured:
/// `bash -c 'no-such-command'` exits 127,
/// and so does `env --unset=PATH no-such-command`).
/// The second half is the positive control:
/// the same fixture and arguments,
/// and only PATH put back.
#[test]
fn an_unset_path_says_the_variable_is_missing() {
    let (root, path_variable) = make_world();

    let without_path = run_tool_with_path_variable(
        root.path(),
        "grep",
        &texts(&["needle", "a.txt"]),
        root.path(),
        None,
        &[],
    );
    let stderr = String::from_utf8_lossy(&without_path.stderr).to_string();

    assert_eq!(without_path.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(
        stderr.contains("PATH is not set"),
        "the line does not name the missing variable: {stderr}"
    );
    assert!(
        !stderr.contains("no real `grep` found on PATH"),
        "the line sends the reader to fix a PATH that is not there: {stderr}"
    );

    let with_path = run_tool(
        root.path(),
        "grep",
        &texts(&["needle", "a.txt"]),
        root.path(),
        &path_variable,
        &[],
    );

    assert!(
        with_path.status.success(),
        "the same search does not run with a PATH: {}",
        String::from_utf8_lossy(&with_path.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&with_path.stdout),
        "REAL grep needle a.txt\n"
    );
}

/// What:
/// `fn an_empty_path_entry_is_skipped_and_the_tool_behind_it_runs()` guards the byte reading:
/// PATH starts with an empty entry,
/// and the folder the search stands in holds its own `grep`.
/// Why:
/// A shell and `execvp` read an empty entry as the folder they stand in (measured:
/// `PATH=":$other" grep` runs
/// `./grep`),
/// and the shadow skips it on purpose (`find_in_path` says why):
/// the folder a search is pointed at would
/// otherwise choose the program that runs the search,
/// so a plain file named `grep` in the folder being searched
/// would become the tool.
/// So the real tool behind the entry runs,
/// and the entry itself is read as nothing.
/// The guard fails the moment the empty entry is read as the folder,
/// which is the way not taken.
#[test]
fn an_empty_path_entry_is_skipped_and_the_tool_behind_it_runs() {
    let (root, path_variable) = make_world();
    let standing = root.path().join("standing");
    fs::create_dir(&standing).expect("make the folder the search stands in");
    write_script(&standing, "grep", "printf 'STANDING %s\\n' \"$*\"");
    let value = format!(":{path_variable}");

    let output = run_tool(
        root.path(),
        "grep",
        &texts(&["needle", "a.txt"]),
        &standing,
        &value,
        &[],
    );

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        stdout.contains("REAL grep"),
        "the tool behind the empty entry did not run: {stdout}"
    );
    assert!(
        !stdout.contains("STANDING"),
        "the program in the folder the search stands in ran, which the entry must not choose: {stdout}"
    );
}

/// An argument that is not valid UTF-8 must reach the real tool byte for byte.
#[test]
fn passes_a_non_utf8_argument_through_unchanged() {
    let (root, path_variable) = make_world();
    // A script that prints the bytes of its first argument as hex.
    write_script(
        &root.path().join("real"),
        "rg",
        "printf '%s' \"$1\" | od -An -tx1",
    );
    let arguments: Vec<OsString> = vec![OsString::from_vec(vec![0xff, 0x61])];

    let output = run_rg(root.path(), &arguments, root.path(), &path_variable, &[]);

    assert!(String::from_utf8_lossy(&output.stdout).contains("ff 61"));
}

/// `search-shadow link DIRECTORY` links only the tools that exist on PATH and reports the rest,
/// and `--help` describes the command.
#[test]
fn the_link_subcommand_links_only_present_tools_and_help_mentions_it() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let links_directory = root.path().join("bin");
    let (world, _path_variable) = make_world();
    // PATH holds the fake real tools of the world (rg, grep, find) and nothing else.
    let real_directory = world.path().join("real");
    let only_fakes = real_directory.to_string_lossy().to_string();

    let linked = Command::new(SHADOW_EXECUTABLE)
        .arg("link")
        .arg(&links_directory)
        .env_clear()
        .env("PATH", &only_fakes)
        .output()
        .expect("run link");
    let stdout = String::from_utf8_lossy(&linked.stdout).to_string();

    assert!(
        linked.status.success(),
        "{}",
        String::from_utf8_lossy(&linked.stderr)
    );
    // A tool without a real binary gets no link, so `command -v` stays honest. Both sets come from
    // the source list and the fake world's real tools, so every shadowed name gets one assertion.
    for name in SHADOWED_NAMES {
        let link = links_directory.join(name);
        if real_directory.join(name).exists() {
            assert!(
                link.symlink_metadata().is_ok(),
                "{name} link missing although the fake world has its real tool"
            );
        } else {
            assert!(
                link.symlink_metadata().is_err(),
                "{name} must not be linked when no real tool is on PATH"
            );
        }
    }
    assert!(stdout.contains("linked"), "{stdout}");
    assert!(stdout.contains("skipped, no real tool on PATH"), "{stdout}");

    // What: `env_clear()` gives `--help` the same empty environment the run above gets, and `PATH` the same fixture.
    // Why: this spawn inherited everything the test process holds, so a variable naming one of the person's folders
    // reached a program this crate starts (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const help = spawnSync(SHADOW_EXECUTABLE, ['--help'], { env: { PATH: onlyFakes }, clearEnv: true });
    // ```
    let help = Command::new(SHADOW_EXECUTABLE)
        .arg("--help")
        .env_clear()
        .env("PATH", &only_fakes)
        .output()
        .expect("run help");
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("link"));
}

/// What:
/// `fn link_world() -> (tempfile::TempDir, String)` makes a world for the `link` command's tests:
/// `home` and `run` (the directory that `XDG_RUNTIME_DIR` names) for the child process's own environment,
/// and `tools`,
/// which holds one stand-in `rg` script.
/// It answers the guard that keeps the world alive and the `tools` path as text for `PATH`.
/// Why:
/// `link` links a name only when a real program of that name is on PATH,
/// so a world whose PATH holds one stand-in gives exactly one link and nothing left to this machine's tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkWorld(): [TempDir, string] { ... }
/// ```
fn link_world() -> (tempfile::TempDir, String) {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    fs::create_dir(root.path().join("home")).expect("make the fixture home");
    fs::create_dir(root.path().join("run")).expect("make the fixture runtime directory");
    let tools = root.path().join("tools");
    fs::create_dir(&tools).expect("make the fixture tools directory");
    // The stand-in says nothing about real ripgrep: it exists so the PATH lookup finds a program named `rg`.
    write_script(&tools, "rg", "exit 0");
    return (root, tools.to_string_lossy().to_string());
}

/// What:
/// `fn run_link(root: &Path, links_directory: &OsStr, path_variable: &str) -> Output` starts the built binary as
/// `search-shadow link LINKS_DIRECTORY` with its own HOME,
/// XDG_RUNTIME_DIR and PATH,
/// and answers what it wrote and the status it ended with.
/// Why:
/// The directory travels as the bytes the shell passed,
/// and only a real start shows whether the program still holds those bytes when it reaches the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLink(root, linksDirectory: Buffer, pathVariable: string) { ... }
/// ```
fn run_link(
    root: &Path,
    links_directory: &OsStr,
    path_variable: &str,
) -> Output {
    // `OsStr::new(path_variable)` lends the text in the operating-system form the helper below takes.
    return run_link_with_path_variable(root, links_directory, Some(OsStr::new(path_variable)));
}

/// What:
/// `fn run_link_with_path_variable(root: &Path, links_directory: &OsStr, path_variable: Option<&OsStr>) -> Output`
/// starts the built binary as `search-shadow link LINKS_DIRECTORY` with its own HOME and XDG_RUNTIME_DIR and either a
/// PATH of any bytes or no PATH at all.
/// Why:
/// Issue 6775 covers a PATH holding bytes that no text type can carry,
/// and a process that holds no PATH,
/// and `link` reads that value too.
fn run_link_with_path_variable(
    root: &Path,
    links_directory: &OsStr,
    path_variable: Option<&OsStr>,
) -> Output {
    let mut command = Command::new(SHADOW_EXECUTABLE);
    command.arg("link");
    command.arg(links_directory);
    command.current_dir(root);
    command.env_clear();
    command.env("HOME", root.join("home"));
    command.env("XDG_RUNTIME_DIR", root.join("run"));
    // What:     `if let Some(value) = path_variable` sets PATH only when the test gave one.
    // Why:      The "no PATH at all" state is started by leaving the variable out entirely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pathVariable !== undefined) command.env('PATH', pathVariable);
    // ```
    if let Some(value) = path_variable {
        command.env("PATH", value);
    }
    return command.output().expect("run link");
}

/// What:
/// `fn entry_names(directory: &Path) -> Vec<OsString>` lists the names in a directory as the operating system spells
/// them.
/// `Vec<OsString>` is an owned growable list of operating-system text,
/// which the sibling `Vec<String>` cannot be for a name with a byte that is not valid UTF-8.
/// Why:
/// What appeared on disk is the whole question of these two tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryNames(directory: string): Buffer[] { return fs.readdirSync(directory); }
/// ```
fn entry_names(directory: &Path) -> Vec<OsString> {
    let entries = fs::read_dir(directory).expect("list the directory");
    let mut names: Vec<OsString> = Vec::new();
    for entry in entries {
        let directory_entry = entry.expect("read one directory entry");
        names.push(directory_entry.file_name());
    }
    return names;
}

/// What:
/// `fn says(output: &Output, text: &str) -> bool` answers whether the given text appears in the child's standard
/// error.
/// Why:
/// A refusal is a line a person reads,
/// so a test checks the line and not only the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function says(output, text) { return output.stderr.toString('utf8').includes(text); }
/// ```
fn says(
    output: &Output,
    text: &str,
) -> bool {
    // `.stderr` holds bytes; `from_utf8_lossy` turns them into text for this comparison alone.
    return String::from_utf8_lossy(&output.stderr).contains(text);
}

/// What:
/// `fn built_binary_real_path() -> PathBuf` answers the path of the binary these tests start,
/// with every symbolic link on the way resolved.
/// Why:
/// Each link the program makes points at its own executable,
/// and the test compares that target with the program it started,
/// without depending on how cargo spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtBinaryRealPath(): string { return fs.realpathSync(SHADOW_EXECUTABLE); }
/// ```
fn built_binary_real_path() -> PathBuf {
    return fs::canonicalize(SHADOW_EXECUTABLE).expect("resolve the built binary's path");
}

/// A directory argument whose last byte is `0xFF` is used as those bytes or refused with a line that names them,
/// and the program never makes a directory out of a text form in which the byte was replaced.
/// On this development machine's file system (ZFS answers `EILSEQ` for a name that is not valid UTF-8) the run is the
/// refusal;
/// a file system that holds such a name takes the other branch.
#[test]
fn the_link_subcommand_never_uses_a_directory_the_argument_does_not_name() {
    let (root, path_variable) = link_world();

    // What:     `OsStr::from_bytes(b"linkdir\xff")` builds the directory's name from its bytes, and
    // `root.path().join(...)` puts that name under the world.
    // Why:      The byte `0xFF` is not valid UTF-8, so the name can only reach the program as bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argument = path.join(root.path(), Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xff]));
    // ```
    let argument: PathBuf = root.path().join(OsStr::from_bytes(b"linkdir\xff"));

    // What:     `fs::create_dir(&argument).err()` answers `Some(error)` when the file system will not hold this name
    // and `None` when it makes the directory.
    // Why:      Which of the two correct answers the program owes is the file system's to say, so the test asks it
    // once, before the run, and then holds the program to the matching answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refusal; try { fs.mkdirSync(argument); } catch (error) { refusal = error; }
    // ```
    let refusal = fs::create_dir(&argument).err();
    // A file system that made the directory holds the name; it is removed again so the program, not this test, makes
    // the directory the run below uses.
    if refusal.is_none() {
        fs::remove_dir(&argument).expect("remove the probe directory");
    }

    let output = run_link(root.path(), argument.as_os_str(), &path_variable);

    // What:     `OsStr::from_bytes(b"linkdir\xef\xbf\xbd")` is the same name with the byte `0xFF` replaced by the
    // replacement character `U+FFFD`, whose UTF-8 form is those three bytes.
    // Why:      That is the name a text conversion invents, and it must never appear: a person who typed one byte must
    // not receive a folder named after three others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invented = Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xef, 0xbf, 0xbd]);
    // ```
    let invented_name: OsString = OsString::from(OsStr::from_bytes(b"linkdir\xef\xbf\xbd"));
    assert!(
        !entry_names(root.path()).contains(&invented_name),
        "no directory named with the replacement character appears"
    );

    if refusal.is_some() {
        assert_eq!(
            output.status.code(),
            Some(1),
            "a directory the file system refuses ends the run with status 1"
        );
        // The line names the argument's own bytes: `Path`'s debug form writes the byte `0xFF` as `\xFF` inside quotes.
        assert!(
            says(&output, "linkdir\\xFF"),
            "the line names the argument's byte: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            argument.symlink_metadata().is_err(),
            "no directory is left where the file system refused the name"
        );
    } else {
        assert_eq!(
            output.status.code(),
            Some(0),
            "a directory the file system holds is linked into: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_link(argument.join("rg")).expect("read the link the run made"),
            built_binary_real_path()
        );
    }
}

/// An ordinary directory of valid text is linked into as before,
/// so the bytes the command line now carries have not cost the everyday case anything.
#[test]
fn the_link_subcommand_links_a_real_tool_into_an_ordinary_directory() {
    let (root, path_variable) = link_world();
    let links_directory = root.path().join("bin");

    let output = run_link(root.path(), links_directory.as_os_str(), &path_variable);

    assert_eq!(
        output.status.code(),
        Some(0),
        "the run succeeds: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link the run made"),
        built_binary_real_path()
    );
    // The program says what it linked and where the link points; `format!` builds the expected line from the same two
    // values the program reads.
    let written = String::from_utf8_lossy(&output.stdout);
    assert!(
        written.contains(&format!(
            "linked {} -> {}",
            links_directory.join("rg").display(),
            built_binary_real_path().display()
        )),
        "the line names the link and its target: {written}"
    );
}

/// What:
/// `fn the_link_subcommand_links_from_a_path_whose_first_entry_is_not_text()` is issue 6775's control for `link`:
/// PATH's first entry ends in byte `0xFF`,
/// and the real tool stands in the entry behind it.
/// Why:
/// `link` reads the same value with the same reader as the search,
/// so a value that is not text has to link the tools it names instead of answering that PATH holds none.
#[test]
fn the_link_subcommand_links_from_a_path_whose_first_entry_is_not_text() {
    let (root, tools_text) = link_world();
    let links_directory = root.path().join("bin");
    // What:     `root.path().join("nowhere").as_os_str().as_bytes()` reads the fixture folder's own bytes and
    // `to_vec()` copies them into a growable buffer the bad entry is built from.
    // Why:      The entry stays inside this world, so no folder of the machine itself is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const badEntry: Buffer = Buffer.concat([Buffer.from(root + '/nowhere'), Buffer.from([0xff])]);
    // ```
    let mut bad_entry: Vec<u8> = root.path().join("nowhere").as_os_str().as_bytes().to_vec();
    bad_entry.push(b'\xff');
    let value: OsString = a_path_whose_first_entry_is_not_text(&bad_entry, &tools_text);

    let linked = run_link_with_path_variable(
        root.path(),
        links_directory.as_os_str(),
        Some(OsStr::new(&value)),
    );
    let stdout = String::from_utf8_lossy(&linked.stdout).to_string();

    assert!(linked.status.success(), "{stdout}");
    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link the run made"),
        built_binary_real_path(),
        "the stand-in tool behind the entry that is not text was not linked: {stdout}"
    );
}

/// What:
/// `fn the_link_subcommand_says_path_is_not_set()` is issue 6775's control for the other state of `link`:
/// the command starts with no PATH variable at all.
/// Why:
/// A report that says every shadowed tool is missing reads as "none of them is installed" unless it says the list
/// itself is missing,
/// so the run has to name the variable and the names it could not look for.
#[test]
fn the_link_subcommand_says_path_is_not_set() {
    let (root, _tools_text) = link_world();
    let links_directory = root.path().join("bin");

    let linked = run_link_with_path_variable(root.path(), links_directory.as_os_str(), None);
    let stdout = String::from_utf8_lossy(&linked.stdout).to_string();
    let stderr = String::from_utf8_lossy(&linked.stderr).to_string();

    assert!(linked.status.success(), "{stderr}");
    assert!(
        stderr.contains("PATH is not set"),
        "the run did not say PATH is missing: {stderr}"
    );
    assert!(
        stdout.contains("skipped, no real tool looked for"),
        "the report does not name the names it could not look for: {stdout}"
    );
    assert!(
        links_directory.join("rg").symlink_metadata().is_err(),
        "a link was made although there was no PATH to look on"
    );
}

/// A recursive grep from a repository root is refused through the real process,
/// and a named subdirectory runs.
#[test]
fn refuses_a_recursive_grep_from_a_repository_root_but_runs_a_bounded_one() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");
    fs::create_dir_all(repository.join("package")).expect("make a subdirectory");

    let refused = run_tool(
        root.path(),
        "grep",
        &texts(&["-rn", "foo"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let allowed = run_tool(
        root.path(),
        "grep",
        &texts(&["-rn", "foo", "package"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );

    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("a whole repository"));
    assert!(refused.stdout.is_empty(), "the real tool must not have run");
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("REAL grep -rn foo package"));
}

/// The incident:
/// a shell pipeline into a search that names a path.
/// ripgrep never reads the pipe there,
/// so the shadow refuses through the real process and the pipe's lines are not silently dropped.
#[test]
fn refuses_a_shell_pipeline_into_a_search_that_names_a_path() {
    let (root, path_variable) = make_world();
    let shadow = root.path().join("shadow").join("rg");
    // The pipeline shape of 2026-11-01 (`find ... | rg --invert-match X .`), reduced to its decision. The shadow's path
    // arrives as a positional (`$1`) and is quoted where it is used, so a directory with a space or a metacharacter
    // cannot change the command.
    let script = "printf 'a\\nb\\n' | \"$1\" --invert-match X .";

    let output = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("pipeline")
        .arg(&shadow)
        .current_dir(root.path())
        .env_clear()
        .env("PATH", &path_variable)
        .output()
        .expect("run the pipeline");

    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("refused"), "{stderr}");
    assert!(stderr.contains("standard input is a pipe"), "{stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// The same pipe with no search path runs:
/// there the pipe is the input.
#[test]
fn runs_a_piped_search_that_names_no_path() {
    let (root, path_variable) = make_world();

    let output = run_rg_with_piped_stdin(root.path(), &texts(&["X"]), root.path(), &path_variable);

    assert!(
        output.status.success(),
        "the shadow failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("REAL X"),
        "the real tool did not run"
    );
}

/// Every spelling that hands ripgrep the pipe through a flag's value (`-f -`,
/// `--file=-`,
/// `--file -`,
/// `-f-`,
/// `--in -`,
/// `--in0 -`) and every value flag the shadow once read as a search path
/// (`-G`,
/// `--glob-not`,
/// `--max-bytes`,
/// `--hostname-bin`) must reach the real tool through a real pipe.
/// The fake real `rg` prints its arguments,
/// so its own line is the proof that the shadow did not refuse.
#[test]
fn runs_every_piped_spelling_that_hands_the_pipe_or_a_value_to_ripgrep() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    // `--in=-` is the spelling that already passed; it stays beside the others so a change to it shows.
    for arguments in [
        &["-f", "-", "a.txt"][..],
        &["--file=-", "a.txt"],
        &["--file", "-", "a.txt"],
        &["-f-", "a.txt"],
        &["--in", "-", "needle"],
        &["--in0", "-", "needle"],
        &["--in=-", "needle"],
        &["-G", "*.txt", "needle"],
        &["--glob-not", "*.txt", "needle"],
        &["--max-bytes", "10000", "needle"],
        &["--hostname-bin", "/usr/bin/hostname", "needle"],
    ] {
        let output =
            run_rg_with_piped_stdin(root.path(), &texts(arguments), &repository, &path_variable);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?} was refused although ripgrep reads that pipe: {stderr}"
        );
        assert!(
            stdout.contains("REAL "),
            "{arguments:?} did not reach the real tool: {stdout}"
        );
    }
}

/// A flag the shadow does not know refuses nothing:
/// the real tool decides,
/// exactly as it would without a shadow.
#[test]
fn runs_a_piped_search_whose_flag_the_shadow_does_not_know() {
    let (root, path_variable) = make_world();

    let output = run_rg_with_piped_stdin(
        root.path(),
        &texts(&["--a-flag-ripgrep-does-not-have", "VALUE", "PATTERN"]),
        root.path(),
        &path_variable,
    );

    assert!(
        output.status.success(),
        "the shadow refused an argument list it cannot read: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("REAL "),
        "the real tool did not run"
    );
}

/// The wide walk behind a value flag:
/// `100000` is the value of `--max-bytes`,
/// not a search path,
/// so `rg --hidden --max-bytes 100000 needle` walks the whole repository and is refused.
#[test]
fn refuses_a_wide_walk_whose_value_flag_sits_before_the_pattern() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let refused = run_rg(
        root.path(),
        &texts(&["--hidden", "--max-bytes", "100000", "needle"]),
        &repository,
        &path_variable,
        &[],
    );
    let bounded = run_rg(
        root.path(),
        &texts(&["--hidden", "--max-bytes", "100000", "needle", "."]),
        &repository,
        &path_variable,
        &[],
    );
    let listed = run_rg(
        root.path(),
        &texts(&["--hidden", "--in", "paths.txt", "needle"]),
        &repository,
        &path_variable,
        &[],
    );

    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("refused"));
    assert!(refused.stdout.is_empty(), "the real tool must not have run");
    assert!(
        String::from_utf8_lossy(&bounded.stdout)
            .contains("REAL --hidden --max-bytes 100000 needle .")
    );
    // A path list in a file names the paths, so the walk is bounded there too.
    assert!(
        String::from_utf8_lossy(&listed.stdout).contains("REAL --hidden --in paths.txt needle")
    );
}

/// A pipe beside a path list that lives in a file is dropped there exactly as it is beside a named path,
/// so the refusal fires.
#[test]
fn refuses_a_pipe_beside_a_path_list_that_lives_in_a_file() {
    let (root, path_variable) = make_world();

    let output = run_rg_with_piped_stdin(
        root.path(),
        &texts(&["--in", "paths.txt", "needle"]),
        root.path(),
        &path_variable,
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("standard input is a pipe"), "{stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");

    // `--in -` reads the list from the pipe itself, so it runs.
    let through = run_rg_with_piped_stdin(
        root.path(),
        &texts(&["--in", "-", "needle"]),
        root.path(),
        &path_variable,
    );
    assert!(
        String::from_utf8_lossy(&through.stdout).contains("REAL --in - needle"),
        "{}",
        String::from_utf8_lossy(&through.stderr)
    );
}

/// An unbounded find from a repository root is refused,
/// and the same find with a small depth limit runs.
#[test]
fn refuses_an_unbounded_find_from_a_repository_root_but_runs_a_bounded_one() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let refused = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let allowed = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-maxdepth", "2", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let escaped = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent"), ("SEARCH_SHADOW_ALLOW_WIDE", "1")],
    );

    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("-maxdepth 3"));
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("REAL find . -maxdepth 2 -name x"));
    assert!(String::from_utf8_lossy(&escaped.stdout).contains("REAL find . -name x"));
}

/// What:
/// `fn make_own_home(root: &Path) -> (PathBuf, PathBuf)` makes the two folders a fixture runs in:
/// its own `HOME` and its own `XDG_RUNTIME_DIR`.
/// Why:
/// A start is probed in a world of its own,
/// and a run must not read the person's own home or write their runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeOwnHome(root: string): [string, string] {
/// const home = path.join(root, 'home');
/// const runtime = path.join(root, 'run');
/// fs.mkdirSync(home); fs.mkdirSync(runtime, { mode: 0o700 });
/// return [home, runtime];
/// }
/// ```
fn make_own_home(root: &Path) -> (PathBuf, PathBuf) {
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("run");
    fs::create_dir(&home).expect("make the fixture's home");
    fs::create_dir(&runtime).expect("make the fixture's runtime directory");
    return (home, runtime);
}

/// What:
/// `fn run_in_its_own_world(...) -> Output` runs the `rg` shadow link with the fixture's own `HOME`,
/// `XDG_RUNTIME_DIR` and `PATH`,
/// and with every other variable dropped.
/// Why:
/// `env_clear` is what keeps this machine's session bus address out of the run,
/// and the two directories are what a start may read and write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInItsOwnWorld(root, args, pathVariable, home, runtime): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_in_its_own_world(
    root: &Path,
    arguments: &[OsString],
    path_variable: &str,
    home: &Path,
    runtime: &Path,
) -> Output {
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.stdin(Stdio::null());
    return command.output().expect("run the shadow");
}

/// What one run wired to a terminal gave back.
struct AtATerminal {
    /// How the shadow ended.
    status: ExitStatus,
    /// Everything the terminal carried,
    /// which is both of the run's streams.
    carried: String,
    /// The process number the kernel gave the shadow,
    /// which the start that replaces the shadow keeps and a start that runs a child does not.
    process_number: u32,
}

/// What:
/// `fn a_pseudo_terminal_pair() -> (fs::File, fs::File)` opens one pseudo-terminal and answers its two ends:
/// the master,
/// which is where everything written to the terminal is read,
/// and the slave,
/// which is what a run's streams are attached to so that `isatty` answers yes.
/// Why:
/// `streams_to_cap` leaves a stream alone only when a person is watching it,
/// so a terminal on both streams is the only wiring that reaches the start replacing the shadow's process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPseudoTerminalPair(): [number, number] { /* posix_openpt, grantpt, unlockpt, then open the slave */ }
/// ```
fn a_pseudo_terminal_pair() -> (fs::File, fs::File) {
    // What:     `libc::posix_openpt` asks the kernel for an unused terminal and answers its master descriptor;
    //           `O_RDWR` is both directions, and `O_NOCTTY` keeps it from becoming this process's controlling
    //           terminal.
    // Why:      The master is the end the test reads, and a controlling terminal would change how this process's own
    //           writes behave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const masterNumber = posixOpenpt(O_RDWR | O_NOCTTY);
    // ```
    let master_number: libc::c_int = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    assert!(master_number >= 0, "a pseudo-terminal is opened");
    // What:     `fs::File::from_raw_fd` takes the descriptor over, so the `File` closes it when it goes out of scope.
    // Why:      A leaked descriptor would keep the terminal alive after the test.
    let master: fs::File = unsafe { fs::File::from_raw_fd(master_number) };
    // What:     `grantpt` gives the slave the owner's own rights and `unlockpt` lets it be opened.
    // Why:      Without both, opening the slave by name fails with a permission error.
    assert_eq!(
        unsafe { libc::grantpt(master_number) },
        0,
        "the terminal's slave is granted"
    );
    assert_eq!(
        unsafe { libc::unlockpt(master_number) },
        0,
        "the terminal's slave is unlocked"
    );
    // What:     `name` is a C buffer the slave's path is written into, and `libc::ptsname_r` fills it.
    // Why:      The slave is opened by its path, and this call names it without a shared static buffer.
    let mut name: [libc::c_char; 128] = [0; 128];
    let naming: libc::c_int =
        unsafe { libc::ptsname_r(master_number, name.as_mut_ptr(), name.len()) };
    assert_eq!(naming, 0, "the terminal's slave is named");
    // What:     `CStr::from_ptr(...).to_string_lossy().into_owned()` reads the NUL-terminated path as owned text.
    // Why:      The path a pseudo-terminal is given is ASCII, so the lossy form names the same file.
    let slave_path: PathBuf = unsafe { CStr::from_ptr(name.as_ptr()) }
        .to_string_lossy()
        .into_owned()
        .into();
    // What:     `fs::OpenOptions::new().read(true).write(true).custom_flags(O_NOCTTY).open(...)` opens the slave end,
    //           in both directions and without taking it as this process's controlling terminal.
    // Why:      This handle is what a run's standard output and standard error are attached to.
    let slave: fs::File = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(&slave_path)
        .expect("the terminal's slave opens");
    // What:     The pair is the tail expression, so it is this function's answer.
    // Why:      The caller reads the master and hands the slave to the run.
    return (master, slave);
}

/// What:
/// `fn run_at_a_terminal_on_both_streams(...) -> AtATerminal` runs the `rg` shadow link with both of its streams
/// attached to one pseudo-terminal,
/// and answers its status,
/// everything the terminal carried,
/// and the shadow's process number.
/// Why:
/// This is the wiring a person at a terminal gives the shadow,
/// and the only one that reaches the start which replaces the shadow's process (`src/shim.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAtATerminalOnBothStreams(root, args, pathVariable, home, runtime): AtATerminal { ... }
/// ```
fn run_at_a_terminal_on_both_streams(
    root: &Path,
    arguments: &[OsString],
    path_variable: &str,
    home: &Path,
    runtime: &Path,
) -> AtATerminal {
    let (mut master, slave) = a_pseudo_terminal_pair();
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.stdin(Stdio::null());
    // What:     `Stdio::from(file)` hands that file's descriptor to the run as the stream, and the clone is a second
    //           descriptor for the second stream.
    // Why:      Both streams have to be the terminal, and each needs its own descriptor to hand over.
    let second_handle: fs::File = slave.try_clone().expect("a second handle on the terminal");
    command.stdout(Stdio::from(second_handle));
    command.stderr(Stdio::from(slave));
    let mut child = command.spawn().expect("start the shadow at a terminal");
    let process_number: u32 = child.id();
    // What:     `drop(command)` gives up the caller's own two handles on the terminal's slave, which `Command` keeps
    //           from the spawn until it is dropped.
    // Why:      While any handle on the slave is open, the terminal never reports its end, so the read below would wait
    //           for a run that has already ended.
    drop(command);
    // What:     `libc::fcntl(master, F_GETFL)` reads the master's own flags and `F_SETFL` writes them back with
    //           `O_NONBLOCK` added.
    // Why:      A blocking read waits until the run closes its end of the terminal, and the deadline below could never be
    //           seen while it waits.
    let master_number: libc::c_int = master.as_raw_fd();
    let flags: libc::c_int = unsafe { libc::fcntl(master_number, libc::F_GETFL) };
    assert!(flags >= 0, "the terminal's master has flags to read");
    assert_eq!(
        unsafe { libc::fcntl(master_number, libc::F_SETFL, flags | libc::O_NONBLOCK) },
        0,
        "the terminal's master is made non-blocking"
    );
    // What:     `readable_until` is the moment this helper stops waiting for the run, one minute after the run started.
    // Why:      A read of a terminal waits for the run to close its end, so a run that never ends would wait forever, and
    //           no control may wait without a bound.
    let readable_until: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(60);
    // What:     `carried` collects everything the terminal shows, and each `read` takes the next chunk of it.
    // Why:      Nothing of this run is collected by the process API: its streams are the terminal.
    let mut carried: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0; 4096];
    loop {
        match master.read(&mut chunk) {
            // What:     `Ok(0)` is the end of the terminal's data.
            // Why:      That is how this loop learns the run is done writing.
            Ok(0) => break,
            // What:     `Ok(read)` is that many bytes, which are appended to `carried`.
            // Why:      The run's answer arrives in as many chunks as the terminal hands over.
            Ok(read) => carried.extend_from_slice(&chunk[..read]),
            // What:     `ErrorKind::Interrupted` is a read a signal ended, which is not a failure.
            // Why:      A signal sent to the test runner must not lose the rest of the run's output.
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            // What:     `ErrorKind::WouldBlock` is a non-blocking read that found nothing written yet.
            // Why:      The loop waits a moment and asks again, which is how the deadline above is reached.
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if std::time::Instant::now() >= readable_until {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            // What:     Any other error is the terminal reporting that its slave end is gone, which is how Linux ends
            //           the read of a master whose last slave closed.
            // Why:      The status below is the run's answer; the error only says nothing more was written.
            Err(_) => break,
        }
    }
    // What:     `child.kill()` ends a run this helper gave up waiting for, and its own answer is not needed.
    // Why:      Waiting for a run that never ended would leave the test without an answer.
    if std::time::Instant::now() >= readable_until {
        let _killed: std::io::Result<()> = child.kill();
    }
    let status: ExitStatus = child.wait().expect("wait for the shadow at a terminal");
    // What:     The three answers are the tail expression, and the terminal's own line ends are kept as the terminal
    //           wrote them.
    // Why:      A pseudo-terminal translates every line end it is given into a carriage return and a line feed, and the
    //           caller reads past that carriage return.
    return AtATerminal {
        status,
        carried: String::from_utf8_lossy(&carried).to_string(),
        process_number,
    };
}

/// What:
///     `fn the_status_part_holds_its_own_words(part, tool)` checks that one printed part is the sentence about the
///     status,
///     by what that part itself holds:
///     the label `search-shadow: exit status:`,
///     the status number,
///     and the tool's name.
/// Why:
///     A control that only compares a part with `exit_status_part` says the print and the builder agree,
///     and says nothing about the words:
///     a builder that answered an empty string would keep such a control green.
///     The label is typed here rather than read from the builder for that reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatusPartHoldsItsOwnWords(part: string, tool: string): void {
///   assert(part.startsWith('search-shadow: exit status: '));
///   assert(part.includes(`exits with ${EXEC_FAILED_EXIT_CODE}`));
///   assert(part.includes(`\`${tool}\``));
/// }
/// ```
fn the_status_part_holds_its_own_words(
    part: &str,
    tool: &str,
) {
    assert!(
        part.starts_with("search-shadow: exit status: "),
        "the status part must carry the label a person reads it by: {part}"
    );
    assert!(
        part.contains(&format!("exits with {EXEC_FAILED_EXIT_CODE}")),
        "the status part must name the status number {EXEC_FAILED_EXIT_CODE}: {part}"
    );
    assert!(
        part.contains(&format!("`{tool}`")),
        "the status part must name the tool whose status it is not: {part}"
    );
}

/// The incident of issue 6773:
/// a file the kernel refuses (the ELF magic followed by bytes no ELF header defines) must end with the
/// shadow's own parts and status 126,
/// and no shell may take the start over and report a program nobody typed.
#[test]
fn a_program_the_kernel_refuses_ends_with_the_shadow_parts_and_126() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    // The first four bytes are the ELF magic; the rest is bytes no ELF header defines.
    let mut corrupt: Vec<u8> = Vec::from(*b"\x7fELF");
    corrupt.resize(512, 0x41);
    crate::through_a_child_process::write_program(&root.path().join("real").join("rg"), &corrupt);

    // The capped path: both streams are pipes here, so the cap takes them and the shadow starts the program as a
    // child of its own (`src/output_cap/what_the_cap_applies_to.rs`, `cap_applies`).
    // The start that replaces the shadow's process has its own control, at a terminal on both streams
    // (`a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes`).
    let capped = run_in_its_own_world(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    let line: String = String::from_utf8_lossy(&capped.stderr).to_string();

    assert_eq!(
        capped.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool a person typed and the program the lookup chose: {line}"
    );
    assert!(
        line.contains(&root.path().join("real").join("rg").display().to_string()),
        "the line must name the program the lookup chose: {line}"
    );
    assert!(line.contains("Exec format error (os error 8)"), "{line}");
    assert!(
        line.contains("kernel"),
        "the line must say the kernel refused the file: {line}"
    );
    assert!(
        !line.contains("/bin/sh"),
        "a shell took the start over: {line}"
    );
    assert!(
        capped.stdout.is_empty(),
        "the program must not have run: {}",
        String::from_utf8_lossy(&capped.stdout)
    );

    // What:     `parts` is the text the shadow printed, split at each line end, so the control reads what a person
    //           reads: one part per line.
    // Why:      Sharing a line would let a path's own line break pass for the end of a part, and the part that says
    //           what the status means is the last one.
    let parts: Vec<&str> = line.lines().collect();
    assert!(
        line.ends_with('\n'),
        "every part ends its own line: {line:?}"
    );
    assert_eq!(
        parts.len(),
        3,
        "a refused start prints three parts, each on its own line, and the third says what the status 126 means: {line}"
    );
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {line}"
    );
    // What:     `the_status_part_holds_its_own_words(parts[2], "rg")` reads the printed part's own words: the label,
    //           the number and the tool's name.
    // Why:      The equality below says the print and the builder agree; this says what a person reads.
    the_status_part_holds_its_own_words(parts[2], "rg");
    assert_eq!(
        parts[2],
        exit_status_part("rg"),
        "the third part says what the status 126 means, in the words the crate builds: {line}"
    );

    // The announced path runs the same file as a child for a `--version` request, and must print the same parts for the
    // same fault.
    let announced = run_in_its_own_world(
        root.path(),
        &texts(&["--version"]),
        &path_variable,
        &home,
        &runtime,
    );
    assert_eq!(announced.status.code(), Some(EXEC_FAILED_EXIT_CODE));
    assert_eq!(
        String::from_utf8_lossy(&announced.stderr),
        line,
        "the capped path and the announced path must print the same parts for one fault"
    );
}

/// The incident of issue 6781:
/// a script whose interpreter does not exist is still there,
/// and the line must say so,
/// because the system's own words blame the file a person can see.
#[test]
fn a_program_whose_interpreter_is_missing_says_the_file_is_still_there() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    crate::through_a_child_process::write_program(
        &root.path().join("real").join("rg"),
        b"#!/nonexistent/interpreter\nprintf 'unreachable\\n'\n",
    );

    // The capped path: both streams are pipes, so the shadow runs the program as a child and passes its output on.
    let capped = run_in_its_own_world(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    let line: String = String::from_utf8_lossy(&capped.stderr).to_string();

    assert_eq!(capped.status.code(), Some(EXEC_FAILED_EXIT_CODE), "{line}");
    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool a person typed and the program the lookup chose: {line}"
    );
    assert!(
        line.contains("is there"),
        "the program exists, so the line must not blame it: {line}"
    );
    assert!(
        line.contains("/nonexistent/interpreter"),
        "the line must name the interpreter that is missing: {line}"
    );
    assert!(
        !line.contains("/bin/sh"),
        "a shell took the start over: {line}"
    );

    // What:     `parts` is the printed text split at each line end, which is what a person reads.
    // Why:      The part that says what status `126` is stands last, after the cause and the repair.
    let parts: Vec<&str> = line.lines().collect();
    assert!(
        line.ends_with('\n'),
        "every part ends its own line: {line:?}"
    );
    assert_eq!(
        parts.len(),
        3,
        "a refused start prints three parts, each on its own line, and the third says what the status 126 means: {line}"
    );
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {line}"
    );
    // What:     `the_status_part_holds_its_own_words(parts[2], "rg")` reads the printed part's own words.
    // Why:      The equality below says the print and the builder agree; this says what a person reads.
    the_status_part_holds_its_own_words(parts[2], "rg");
    assert_eq!(
        parts[2],
        exit_status_part("rg"),
        "the third part says what the status 126 means, in the words the crate builds: {line}"
    );

    // The announced path runs the same file as a child for a `--version` request, and prints the same parts.
    let announced = run_in_its_own_world(
        root.path(),
        &texts(&["--version"]),
        &path_variable,
        &home,
        &runtime,
    );
    assert_eq!(announced.status.code(), Some(EXEC_FAILED_EXIT_CODE));
    assert_eq!(
        String::from_utf8_lossy(&announced.stderr),
        line,
        "the capped path and the announced path must print the same parts for one fault"
    );
}

/// What:
///     `const THE_ARM_TO_RUN: &str = "SEARCH_SHADOW_START_CHECK_ARM";` names the variable that tells this file's own
///     child process which of the two child paths to run.
/// Why:
///     `run_capped` and `run_announced` print to the standard error of the process that calls them,
///     so the control runs each of them in a child of its own and reads what that child printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ARM_TO_RUN = 'SEARCH_SHADOW_START_CHECK_ARM';
/// ```
const THE_ARM_TO_RUN: &str = "SEARCH_SHADOW_START_CHECK_ARM";

/// What:
///     `const THIS_CONTROL_IS_A_CHILD: &str = "SEARCH_SHADOW_START_CHECK_CHILD";` is the variable that says a process
///     is the child this control started.
/// Why:
///     The child's role is read before the parent's,
///     so a child never starts another child:
///     this variable is the guard against a run that spawns itself without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_CONTROL_IS_A_CHILD = 'SEARCH_SHADOW_START_CHECK_CHILD';
/// ```
const THIS_CONTROL_IS_A_CHILD: &str = "SEARCH_SHADOW_START_CHECK_CHILD";

/// What:
///     `fn a_terminal_on_both_streams_reaches_the_start_that_replaces_the_shadow()` is the guard of the control after
///     it:
///     with a terminal on both streams the shadow replaces its own process with the real tool,
///     and the real tool here reports the arrival marker it was handed.
/// Why:
///     A run whose streams are pipes takes the capped path,
///     so a control of the replacing start has to be shown to reach it rather than assumed to.
///     The marker is written by that start alone
///     (`src/launch.rs`,
///     `arrival_for_exec`),
///     and its first word says which start wrote it:
///     `exec` here,
///     and `spawn` on the child paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a terminal on both streams reaches the start that replaces the shadow', () => { ... });
/// ```
#[test]
fn a_terminal_on_both_streams_reaches_the_start_that_replaces_the_shadow() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    // What:     The stand-in real `rg` reports the marker it was started with, which says how it was started.
    // Why:      The mode and the process number in that marker are the only evidence of which start reached it.
    write_script(
        &root.path().join("real"),
        "rg",
        &format!("printf '%s\\n' \"${{{ARRIVAL_VARIABLE}}}\""),
    );

    let at_a_terminal: AtATerminal = run_at_a_terminal_on_both_streams(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    // What:     `marker` is what the real tool wrote, which is the marker value and nothing else.
    // Why:      A terminal's own line end is trimmed, so the marker's words are read as they were written.
    let marker: String = at_a_terminal.carried.trim().to_string();

    assert_eq!(
        at_a_terminal.status.code(),
        Some(0),
        "the real tool ran at the terminal: {marker}"
    );
    // What:     `replacing_start` is the beginning of the marker only the start that replaces the shadow writes.
    // Why:      It names the mode and the process number, and that number stays the shadow's own only when no child
    //           was forked in between.
    let replacing_start: String = format!("exec {} ", at_a_terminal.process_number);
    assert!(
        marker.starts_with(&replacing_start),
        "a terminal on both streams must reach the start that replaces the shadow, whose marker begins {replacing_start:?}: {marker}"
    );
}

/// What:
///     `fn a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes()` is the control the
///     second-pass read of `0.2.3-alpha.7` asked for:
///     the start a person at a terminal meets,
///     which replaces the shadow's process,
///     must print the three parts for a program the kernel refuses.
/// Why:
///     Both end-to-end controls of a refused start give the shadow pipes on both streams,
///     and a piped stream takes the capped path,
///     so no control read the parts of the arm `run_shim` reaches at a terminal (`src/shim.rs`).
///     The control above shows this wiring reaches that arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a refused start at a terminal prints the three parts the replacing start writes', () => { ... });
/// ```
#[test]
fn a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    // The first four bytes are the ELF magic; the rest is bytes no ELF header defines.
    let mut corrupt: Vec<u8> = Vec::from(*b"\x7fELF");
    corrupt.resize(512, 0x41);
    crate::through_a_child_process::write_program(&root.path().join("real").join("rg"), &corrupt);

    let at_a_terminal: AtATerminal = run_at_a_terminal_on_both_streams(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    // What:     `line` is the text the terminal carried, with the pair a terminal writes for a line end turned back
    //           into the line end the shadow gave it.
    // Why:      The parts are read by splitting lines, and that carriage return belongs to the terminal.
    let line: String = at_a_terminal.carried.replace("\r\n", "\n");

    assert_eq!(
        at_a_terminal.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start at a terminal: {line}"
    );
    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the first part must name the tool a person typed and the program the lookup chose: {line}"
    );
    assert!(
        line.contains(&root.path().join("real").join("rg").display().to_string()),
        "the parts must name the program the lookup chose: {line}"
    );
    assert!(line.contains("Exec format error (os error 8)"), "{line}");
    assert!(
        !line.contains("/bin/sh"),
        "a shell took the start over: {line}"
    );

    // What:     `parts` is the printed text split at each line end, which is what a person reads at a terminal.
    // Why:      The part that says what status `126` is stands last, after the cause and the repair.
    let parts: Vec<&str> = line.lines().collect();
    assert_eq!(
        parts.len(),
        3,
        "a refused start prints three parts at a terminal too: {line}"
    );
    assert!(
        parts[1].starts_with("search-shadow: what to do: "),
        "the second part names the repair: {line}"
    );
    the_status_part_holds_its_own_words(parts[2], "rg");
    assert_eq!(
        parts[2],
        exit_status_part("rg"),
        "the third part says what the status 126 means, in the words the crate builds: {line}"
    );
}

/// What:
///     `fn run_the_arm_this_child_was_given()` runs `run_capped` or `run_announced` with a program the start check
///     refuses,
///     in the child process this file started for it,
///     and holds the status each answered.
/// Why:
///     Those two functions write the refused start's parts to standard error,
///     so what this child printed is what the parent control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheArmThisChildWasGiven(): void { /* runCapped or runAnnounced, then assert the status */ }
/// ```
fn run_the_arm_this_child_was_given() {
    // What:     `std::env::var(THE_ARM_TO_RUN)` reads the arm's name out of this child's own environment.
    // Why:      The parent names the arm, and the child has no other way to be told which one to run.
    let arm: String = std::env::var(THE_ARM_TO_RUN).expect("the arm this child was given");
    // What:     `SHADOW_EXECUTABLE` is the built shadow itself, whose own file carries the identity text every shadow
    //           carries.
    // Why:      That text is what the start check refuses, so this refusal needs no fixture written by hand.
    let program: PathBuf = PathBuf::from(SHADOW_EXECUTABLE);
    // What:     `run_capped` is the path every stream that is not a terminal takes, and `run_announced` is the path a
    //           `--version` request takes; each answers the status it ended with.
    // Why:      The refusal happens before either starts anything, so the two arms differ only in which function
    //           reached the check.
    let answered: i32 = match arm.as_str() {
        "capped" => run_capped(
            "rg",
            &program,
            &[],
            CappedStreams {
                standard_output: true,
                standard_error: false,
            },
        ),
        "announced" => run_announced(
            "rg",
            &program,
            &texts(&["--version"]),
            Announcement::Version,
        ),
        other => panic!("this control has no arm named {other}"),
    };
    assert_eq!(
        answered, EXEC_FAILED_EXIT_CODE,
        "the status the printed parts explain"
    );
}

/// What:
///     `fn a_start_check_refusal_prints_the_three_parts_through_both_child_paths()` runs this control's own program
///     once per child path,
///     with a shadow as the program the lookup chose,
///     and reads the parts the start check's refusal printed.
/// Why:
///     The check's refusal arms of `run_capped` and `run_announced` had no run of their own:
///     only the unit control of `parts()` held their words.
///     A program the lookup would skip cannot stand on a fixture's `PATH`,
///     so the two functions are called here rather than reached through the shadow,
///     and each call is a child process because both print to their caller's standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a start check refusal prints the three parts through both child paths', () => { ... });
/// ```
#[test]
fn a_start_check_refusal_prints_the_three_parts_through_both_child_paths() {
    // What:     `std::env::var_os(THIS_CONTROL_IS_A_CHILD)` answers `Some` in the process this control started.
    // Why:      That process runs one arm and returns, so it can never start another child.
    if std::env::var_os(THIS_CONTROL_IS_A_CHILD).is_some() {
        run_the_arm_this_child_was_given();
        return;
    }
    let program: PathBuf = PathBuf::from(SHADOW_EXECUTABLE);
    for arm in ["capped", "announced"] {
        // What:     `std::env::current_exe()` is this test binary, started again with `--exact` for this one test and
        //           `--nocapture`, so the child's standard error reaches this process.
        // Why:      The child has to be this program, because the two functions under control are the crate's own.
        let output: Output =
            Command::new(std::env::current_exe().expect("this test's own program"))
                .args([
                    "--exact",
                    "a_start_check_refusal_prints_the_three_parts_through_both_child_paths",
                    "--nocapture",
                ])
                .env(THIS_CONTROL_IS_A_CHILD, "1")
                .env(THE_ARM_TO_RUN, arm)
                .stdin(Stdio::null())
                .output()
                .expect("start this control's own child");
        let said: String = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the child of the {arm} arm must pass, and its own message is above: {said}"
        );
        // What:     `parts` collects the lines this crate wrote, which are the ones carrying its own name.
        // Why:      The child also writes the test harness's lines, and they are not parts of a refused start.
        let mut parts: Vec<&str> = Vec::new();
        for written in said.lines() {
            if written.starts_with("search-shadow:") {
                parts.push(written);
            }
        }
        assert_eq!(
            parts.len(),
            3,
            "the {arm} arm's refusal prints three parts, and its own text is above: {said}"
        );
        assert!(
            parts[0].contains(&program.display().to_string()),
            "the first part must name the program the check refused: {said}"
        );
        assert!(
            parts[0].contains("a shadow"),
            "the first part must say the program is a shadow: {said}"
        );
        assert!(
            parts[1].starts_with("search-shadow: what to do: "),
            "the second part names the repair: {said}"
        );
        the_status_part_holds_its_own_words(parts[2], "rg");
        assert_eq!(
            parts[2],
            exit_status_part("rg"),
            "the third part says what the status 126 means, in the words the crate builds: {said}"
        );
    }
}

///     `const TOOL_ID_DIRECTORY: &str = "cargo-monochromatic-search-shadow";` is the folder the installed toolchain
///     holds this crate under,
///     so the tool's own folder is `<toolchain root>/cargo-monochromatic-search-shadow`.
/// Why:
///     The fixture must leave the layout the real install leaves,
///     because where a program sits is what `link` reads to decide what its links name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_ID_DIRECTORY = 'cargo-monochromatic-search-shadow';
/// ```
const TOOL_ID_DIRECTORY: &str = "cargo-monochromatic-search-shadow";

/// What:
///     `const CURRENT_LINK_NAME: &str = "current";` is the name of the link the toolchain keeps beside a tool's
///     version folders,
///     naming the newest installed version.
/// Why:
///     `env::current_exe()` answers a path inside a version folder,
///     and that folder goes at the next install,
///     so this link is the one name of the program that survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CURRENT_LINK_NAME = 'current';
/// ```
const CURRENT_LINK_NAME: &str = "current";

/// What:
///     `const UNPACKED_FOLDER_NAME: &str = "unpacked";` names the folder below a version folder that the release
///     archive unpacks into,
///     so a program sits at `<tool folder>/<version>/unpacked/search-shadow`.
/// Why:
///     The real install's folder carries the version in its name
///     (`package/chromapm/cli/src/toolchain/install_archive.rs`,
///     `link_stable_programs`);
///     this name carries a fixed word instead,
///     because nothing `link` does reads it,
///     and a fixture that copied the version into it would be the thing under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNPACKED_FOLDER_NAME = 'unpacked';
/// ```
const UNPACKED_FOLDER_NAME: &str = "unpacked";

/// What:
///     `const PROGRAM_NAME: &str = "search-shadow";` is the file name of the shadow program itself,
///     inside the folder the archive unpacks into and at the version folder's version-independent link.
/// Why:
///     Both names are written from it,
///     and `link` recognizes a link by the last segment of what it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_NAME = 'search-shadow';
/// ```
const PROGRAM_NAME: &str = "search-shadow";

/// What:
///     `const OLDER_VERSION: &str = "0.2.3-alpha.1";` is the version whose links an older release wrote,
///     and `const NEWER_VERSION` the one an upgrade installs.
/// Why:
///     The two versions are the input the tests are about;
///     naming them keeps each test's upgrade readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLDER_VERSION = '0.2.3-alpha.1';
/// ```
const OLDER_VERSION: &str = "0.2.3-alpha.1";
const NEWER_VERSION: &str = "0.2.3-alpha.2";
/// The version a second upgrade installs.
/// It is the one whose install leaves the newer version removed.
const NEWEST_VERSION: &str = "0.2.3-alpha.3";

/// What:
///     `fn install_one_version(tool_directory: &Path, version: &str) -> PathBuf` makes the folders and the two links
///     one install of this repository's release archive leaves:
///     `<tool folder>/<version>/<unpacked>/search-shadow` as a copy of this build's binary,
///     and `<tool folder>/<version>/search-shadow` as a link to it.
/// Why:
///     `link` names its links from the program it runs,
///     so the tests must run a real copy from inside a version folder.
/// `PathBuf` is the owned path the caller keeps (`&Path` is the borrowed sibling);
/// it is owned because it outlives this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installOneVersion(toolDirectory: string, version: string): string
/// ```
fn install_one_version(
    tool_directory: &Path,
    version: &str,
) -> PathBuf {
    let version_directory: PathBuf = tool_directory.join(version);
    // What:     `version_directory.join(UNPACKED_FOLDER_NAME).join(PROGRAM_NAME)` is the program inside the folder the
    //           archive untarred into.
    // Why:      This is the path `env::current_exe()` answers for a run of the installed program.
    let unpacked_program: PathBuf = version_directory
        .join(UNPACKED_FOLDER_NAME)
        .join(PROGRAM_NAME);
    // `copy_program` copies through a child process, so no thread's child can inherit a write descriptor.
    crate::through_a_child_process::copy_program(Path::new(SHADOW_EXECUTABLE), &unpacked_program);
    // What:     `symlink(UNPACKED_FOLDER_NAME, ...)` writes the version folder's version-independent name for the
    //           program, which the toolchain's own install writes too, so `current/search-shadow` names a file.
    // Here only the part below the version folder is named, so the link works whatever the folder is called.
    std::os::unix::fs::symlink(
        Path::new(UNPACKED_FOLDER_NAME).join(PROGRAM_NAME),
        version_directory.join(PROGRAM_NAME),
    )
    .expect("write the version folder's version-independent link");
    return unpacked_program;
}

/// What:
///     `fn point_current_at(tool_directory: &Path, version: &str)` writes the tool's `current` link beside its version
///     folders,
///     naming `version`.
/// Why:
///     This is the step the toolchain's install makes after it unpacks an archive
///     (`package/chromapm/cli/src/toolchain/published_archive.rs`,
///     `point_current_at_newest_archive`),
///     and the reason `current/search-shadow` names a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointCurrentAt(toolDirectory: string, version: string): void
/// ```
fn point_current_at(
    tool_directory: &Path,
    version: &str,
) {
    let current: PathBuf = tool_directory.join(CURRENT_LINK_NAME);
    // What:     `let _ = fs::remove_file(&current);` removes the link if one is there and ignores the error of a run
    //           where none is.
    // Why:      `symlink` refuses a path that is taken.
    // The real install replaces the link in one step (`atomic_symlink`); this fixture runs one step at a time.
    let _ = fs::remove_file(&current);
    std::os::unix::fs::symlink(version, &current).expect("point current at the version");
}

/// What:
///     `fn remove_one_version(tool_directory: &Path, version: &str)` deletes a version folder whole.
/// Why:
///     This is what an upgrade does to the folder an older release's links named
///     (`package/chromapm/cli/src/toolchain/published_archive.rs`,
///     `remove_older_archives`),
///     and it is the state the repair has to mend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeOneVersion(toolDirectory: string, version: string): void
/// ```
fn remove_one_version(
    tool_directory: &Path,
    version: &str,
) {
    fs::remove_dir_all(tool_directory.join(version)).expect("remove the superseded version folder");
}

/// What:
///     `fn link_from_current(tool_directory: &Path, real_directory: &Path, link_directory: &Path) -> Output` runs the
///     install's own postinstall command,
///     `<tool folder>/current/search-shadow link <link directory>`,
///     with a PATH holding only this fixture.
/// Why:
///     This is the command `.config`'s plan runs after an install
///     (`chromapm.plan.jsonc`,
///     the `cargo:monochromatic-search-shadow` row),
///     and it runs the program through the one name of it that survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkFromCurrent(toolDirectory: string, realDirectory: string, linkDirectory: string): Output
/// ```
fn link_from_current(
    tool_directory: &Path,
    real_directory: &Path,
    link_directory: &Path,
) -> Output {
    return link_from_program(
        &tool_directory.join(CURRENT_LINK_NAME).join(PROGRAM_NAME),
        real_directory,
        link_directory,
    );
}

/// Run the selected copy even if another install has moved `current` since it started.
fn link_from_program(
    program: &Path,
    real_directory: &Path,
    link_directory: &Path,
) -> Output {
    return Command::new(program)
        .arg("link")
        .arg(link_directory)
        // What:     `env_clear()` gives the command no inherited variable at all, and the two `env` calls put back
        //           only the PATH and HOME the fixture owns.
        // Why:      Nothing of this machine's toolchain may decide what the run finds or writes.
        .env_clear()
        .env("PATH", real_directory)
        .env("HOME", link_directory.join("home"))
        .env("XDG_RUNTIME_DIR", link_directory.join("runtime"))
        .stdin(Stdio::null())
        .output()
        .expect("run the postinstall's link command");
}

/// What:
///     `fn run_through_the_link(...) -> Output` runs `rg --version` through a shadow link with the fixture's own PATH.
/// Why:
///     A search is what the links are for,
///     so a link that resolves is only half the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runThroughTheLink(link: string, linkDirectory: string, realDirectory: string): Output
/// ```
fn run_through_the_link(
    link: &Path,
    link_directory: &Path,
    real_directory: &Path,
) -> Output {
    let path_variable = format!("{}:{}", link_directory.display(), real_directory.display());
    return Command::new(link)
        .arg("--version")
        .env_clear()
        .env("PATH", path_variable)
        .env("HOME", link_directory.join("home"))
        .stdin(Stdio::null())
        .output()
        .expect("run a search through the shadow link");
}

/// What:
///     The two-version fixture the upgrade tests share:
///     a toolchain folder with one version installed and `current` naming it,
///     a real `rg` of the fixture's own,
///     and the link directory a checkout would hold.
/// Why:
///     Both tests start from an install and then upgrade it,
///     and only what they do after that differs.
struct Installed {
    /// Kept alive so the fixture is not deleted while a test runs.
    root: tempfile::TempDir,
    /// `<toolchain root>/cargo-monochromatic-search-shadow`.
    tool_directory: PathBuf,
    /// The directory holding a stand-in real `rg`.
    real_directory: PathBuf,
    /// The directory `link` fills with shadow links.
    link_directory: PathBuf,
}

/// What:
///     `fn installed_with(version: &str) -> Installed` builds the fixture with one version installed.
/// Why:
///     Each test names its own first version and then upgrades from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installedWith(version: string): Installed
/// ```
fn installed_with(version: &str) -> Installed {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let tool_directory: PathBuf = root.path().join("toolchain").join(TOOL_ID_DIRECTORY);
    install_one_version(&tool_directory, version);
    point_current_at(&tool_directory, version);
    let real_directory: PathBuf = root.path().join("real");
    fs::create_dir(&real_directory).expect("make the real directory");
    // What:     The stand-in real tool prints one version line and nothing else.
    // Why:      The shadow adds one line after it,
    //           which is how a run through a link proves the shadow ran and not the tool alone.
    write_script(
        &real_directory,
        "rg",
        "printf 'ripgrep 16.0.0 (a stand-in)\n'",
    );
    let link_directory: PathBuf = root
        .path()
        .join("worktree")
        .join(".cache")
        .join("search-shadow-bin");
    return Installed {
        root,
        tool_directory,
        real_directory,
        link_directory,
    };
}

/// What:
///     A link `link` wrote inside a version folder must still resolve after an upgrade removes that folder.
/// Why:
///     An upgrade in any checkout deletes the version folder every other checkout's links named,
///     and a search through a dangling link runs the next tool on PATH at whatever priority the caller had,
///     with none of the shadow's refusals (issue 6772).
#[test]
fn a_link_written_in_a_version_folder_resolves_after_an_upgrade_removes_it() {
    let fixture = installed_with(OLDER_VERSION);
    let linked = link_from_current(
        &fixture.tool_directory,
        &fixture.real_directory,
        &fixture.link_directory,
    );
    assert!(
        linked.status.success(),
        "{}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let link: PathBuf = fixture.link_directory.join("rg");

    // What:     The upgrade: the newer version is unpacked, `current` moves to it, and the older folder goes.
    // Why:      This is the order `.chromapm` installs and removes in, and it is what the link has to survive.
    let newer_program: PathBuf = install_one_version(&fixture.tool_directory, NEWER_VERSION);
    point_current_at(&fixture.tool_directory, NEWER_VERSION);
    remove_one_version(&fixture.tool_directory, OLDER_VERSION);

    let resolved = fs::canonicalize(&link).expect(
        "the shadow link still resolves after the upgrade removed the folder it was written in",
    );
    assert_eq!(
        resolved,
        fs::canonicalize(&newer_program).expect("resolve the program the upgrade installed"),
        "the link must name the version `current` names"
    );

    let searched = run_through_the_link(&link, &fixture.link_directory, &fixture.real_directory);
    let stdout = String::from_utf8_lossy(&searched.stdout).to_string();
    assert!(
        searched.status.success(),
        "the search failed: {}",
        String::from_utf8_lossy(&searched.stderr)
    );
    assert!(
        stdout.contains("shadowing rg at"),
        "the search did not run the shadow: {stdout}"
    );
    drop(fixture.root);
}

/// What:
///     A link an older release wrote,
///     left dangling by an upgrade,
///     is repaired by the next `link` in that folder,
///     and the repaired link then survives the next upgrade.
/// Why:
///     The worktrees an older release installed cannot repair themselves:
///     nothing runs through a dangling link,
///     so the next `link` a person runs there is the whole repair,
///     and it is worth nothing unless what it writes outlives the next version move.
#[test]
fn a_dangling_link_from_an_older_release_is_repaired_and_then_survives_an_upgrade() {
    let fixture = installed_with(OLDER_VERSION);
    // What:     The link an older release wrote: the resolved path of the program, inside the folder its version
    //           unpacks into.
    // Why:      That release named `env::current_exe()` itself, and every install removes the folders that came before
    //           it, so 0.2.3-alpha.2's links in the worktrees of this machine dangle over a removed 0.2.3-alpha.1
    //           folder (issue 6772, measured 2026-11-30: 128 of 416 links, in 52 worktrees).
    //           The fixture writes that shape by hand because it starts only this build's program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(join(toolDirectory, OLDER_VERSION, 'unpacked', PROGRAM_NAME), join(linkDirectory, 'rg'));
    // ```
    let link: PathBuf = fixture.link_directory.join("rg");
    fs::create_dir_all(&fixture.link_directory).expect("make the link directory");
    std::os::unix::fs::symlink(
        fixture
            .tool_directory
            .join(OLDER_VERSION)
            .join(UNPACKED_FOLDER_NAME)
            .join(PROGRAM_NAME),
        &link,
    )
    .expect("write the link an older release wrote");

    // The upgrade an older release's worktrees met: the newer version is installed and the older folder goes.
    install_one_version(&fixture.tool_directory, NEWER_VERSION);
    point_current_at(&fixture.tool_directory, NEWER_VERSION);
    remove_one_version(&fixture.tool_directory, OLDER_VERSION);
    assert!(
        fs::canonicalize(&link).is_err(),
        "the link from the older release must dangle after the upgrade, or this test proves nothing"
    );

    // What:     The repair: the next `link` in that folder, run by the program the install just exposed.
    // Why:      A dangling link runs nothing, so no search can notice or repair it.
    let repaired = link_from_current(
        &fixture.tool_directory,
        &fixture.real_directory,
        &fixture.link_directory,
    );
    let repair_stdout = String::from_utf8_lossy(&repaired.stdout).to_string();
    assert!(
        repaired.status.success(),
        "{}",
        String::from_utf8_lossy(&repaired.stderr)
    );
    assert!(
        repair_stdout.contains("repaired"),
        "the run must say it repaired a link whose program is gone: {repair_stdout}"
    );
    assert_eq!(
        fs::read_link(&link).expect("read the repaired link"),
        fixture
            .tool_directory
            .join(CURRENT_LINK_NAME)
            .join(PROGRAM_NAME),
        "the repaired link must name the path that survives the next upgrade"
    );
    assert!(
        fs::canonicalize(&link).is_ok(),
        "the repaired link must resolve: {repair_stdout}"
    );

    // The next upgrade must leave the repaired link alone.
    install_one_version(&fixture.tool_directory, NEWEST_VERSION);
    point_current_at(&fixture.tool_directory, NEWEST_VERSION);
    remove_one_version(&fixture.tool_directory, NEWER_VERSION);
    assert!(
        fs::canonicalize(&link).is_ok(),
        "the repaired link must resolve after the next upgrade too"
    );
    let searched = run_through_the_link(&link, &fixture.link_directory, &fixture.real_directory);
    let stdout = String::from_utf8_lossy(&searched.stdout).to_string();
    assert!(
        stdout.contains("shadowing rg at"),
        "the search after the repair did not run the shadow: {stdout}"
    );
    drop(fixture.root);
}

/// What:
///     `fn every_link_of_two_installs_resolves_after_the_older_folder_goes()` is the check issue 6772 asks for:
///     one tool folder holding two installed versions,
///     `link` run through the newer version's `current` link,
///     then the older version's folder removed,
///     as the next install of any checkout removes it.
/// Why:
///     The owner's documented step rests on links written from then on surviving later upgrades
///     (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///     "The owner confirms the two picks"),
///     and two versions in one folder are what makes the removal real rather than described.
///     One link resolving proves less than every link the run wrote resolving,
///     which is the state 128 of 416 links in 52 worktrees met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('every link of two installs resolves after the older folder goes', () => { ... });
/// ```
#[test]
fn every_link_of_two_installs_resolves_after_the_older_folder_goes() {
    let fixture = installed_with(OLDER_VERSION);
    // What:     The upgrade's install: the newer version is unpacked beside the older one and `current` moves to it.
    // Why:      `link` must be run by the newer version while the older folder is still there,
    //           or there is no removal for the link to survive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newerProgram = installOneVersion(toolDirectory, NEWER_VERSION);
    // pointCurrentAt(toolDirectory, NEWER_VERSION);
    // ```
    let newer_program: PathBuf = install_one_version(&fixture.tool_directory, NEWER_VERSION);
    point_current_at(&fixture.tool_directory, NEWER_VERSION);

    // The README's documented step, run by the program the newer install exposed.
    let linked = link_from_current(
        &fixture.tool_directory,
        &fixture.real_directory,
        &fixture.link_directory,
    );
    assert!(
        linked.status.success(),
        "the link run failed: {}",
        String::from_utf8_lossy(&linked.stderr)
    );

    // What:     Every entry of the link directory that is a symbolic link, by its own name.
    // Why:      Directories are none of this check's business, and a link is what the run wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkNames = fs.readdirSync(linkDirectory).filter((name) => fs.lstatSync(path.join(linkDirectory, name)).isSymbolicLink());
    // ```
    let mut link_names: Vec<OsString> = Vec::new();
    for name in entry_names(&fixture.link_directory) {
        let entry = fixture.link_directory.join(&name);
        if entry
            .symlink_metadata()
            .expect("read the entry's own record")
            .file_type()
            .is_symlink()
        {
            link_names.push(name);
        }
    }
    // Only the fixture's stand-in `rg` is on PATH, so the run wrote exactly that one link.
    assert_eq!(link_names, vec![OsString::from("rg")]);

    // What:     The target each link spells, read before the older folder goes.
    // Why:      The claim is about the path in place when the link is written,
    //           not about how a link that names a removed folder would read afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of linkNames) expect(fs.readlinkSync(path.join(linkDirectory, name))).toBe(path.join(toolDirectory, 'current', 'search-shadow'));
    // ```
    for name in &link_names {
        let written = fs::read_link(fixture.link_directory.join(name)).expect("read the link");
        assert_eq!(
            written,
            fixture
                .tool_directory
                .join(CURRENT_LINK_NAME)
                .join(PROGRAM_NAME),
            "a link must name the path an upgrade leaves in place"
        );
    }

    // The next install of any checkout removes the older version's folder.
    remove_one_version(&fixture.tool_directory, OLDER_VERSION);
    // The folder that went must be the older one, and the installed newer program must still be there.
    assert!(
        !fixture.tool_directory.join(OLDER_VERSION).exists(),
        "the older version's folder must be the one that was removed"
    );
    let newer_resolved = fs::canonicalize(&newer_program)
        .expect("the newer install's program is still there after the older folder goes");

    // What:     Every link the run wrote, resolved and started.
    // Why:      A link that dangles starts nothing,
    //           and a start that reaches the shadow is the whole point of the link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of linkNames) { const link = path.join(linkDirectory, name); expect(fs.realpathSync(link)).toBe(newerResolved); ... }
    // ```
    for name in &link_names {
        let link: PathBuf = fixture.link_directory.join(name);
        assert_eq!(
            fs::canonicalize(&link).expect(
                "every link must still resolve after the older version's folder is removed"
            ),
            newer_resolved,
            "a link must lead to the program the newer install placed"
        );
        let searched =
            run_through_the_link(&link, &fixture.link_directory, &fixture.real_directory);
        let stdout = String::from_utf8_lossy(&searched.stdout).to_string();
        assert!(
            stdout.contains("shadowing rg at"),
            "the start through the link did not reach this shadow: {stdout}"
        );
    }
    drop(fixture.root);
}

/// What:
/// `fn run_rg_with_file_stdin(...) -> Output` declares a helper that runs the `rg` shadow link with standard input
/// attached to a real file.
/// Why:
/// The wide-walk refusal must not treat a redirected file as the input a `--files` listing reads,
/// and only a real file shows that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runRgWithFileStdin = (root, args, cwd, pathVariable, input): SpawnSyncReturns<Buffer> => { ... };
/// ```
fn run_rg_with_file_stdin(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    input: &Path,
) -> Output {
    // `File::open(input)` opens the fixture file for reading; its descriptor becomes the child's standard input.
    let file: File = File::open(input).expect("open the fixture standard input");
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(working_directory);
    command.env_clear();
    command.env("PATH", path_variable);
    // `Stdio::from(file)` hands the open file to the child as standard input.
    command.stdin(Stdio::from(file));
    return command.output().expect("run the shadow");
}

/// A `--files` listing reads no standard input,
/// so a pipe or a redirected file does not bound the wide walk it would make.
/// ripgrep 16.0.0 does list the whole directory for both shapes;
/// this test only proves the shadow now refuses them,
/// and the fake real `rg` is the marker that it did not run.
#[test]
fn refuses_a_wide_files_listing_beside_readable_standard_input() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");
    let input = root.path().join("input.txt");
    fs::write(&input, "x\n").expect("write the fixture standard input");

    let piped = run_rg_with_piped_stdin(
        root.path(),
        &texts(&["--hidden", "--files"]),
        &repository,
        &path_variable,
    );
    assert_eq!(
        piped.status.code(),
        Some(2),
        "a pipe must not bound the listing"
    );
    assert!(String::from_utf8_lossy(&piped.stderr).contains("refused"));
    assert!(piped.stdout.is_empty(), "the real tool must not have run");

    let redirected = run_rg_with_file_stdin(
        root.path(),
        &texts(&["--hidden", "--files"]),
        &repository,
        &path_variable,
        &input,
    );
    assert_eq!(
        redirected.status.code(),
        Some(2),
        "a redirected file must not bound the listing"
    );
    assert!(String::from_utf8_lossy(&redirected.stderr).contains("refused"));
    assert!(
        redirected.stdout.is_empty(),
        "the real tool must not have run"
    );

    // A named path bounds the listing, so the same shape runs.
    let bounded = run_rg_with_piped_stdin(
        root.path(),
        &texts(&["--hidden", "--files", "."]),
        &repository,
        &path_variable,
    );
    assert_eq!(bounded.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&bounded.stdout).contains("REAL --hidden --files ."),
        "the bounded listing did not reach the real tool"
    );
}

/// ripgrep reads a one-letter flag's value from the rest of the same word and strips one `=` after the letter,
/// so `-f=-` hands it the pipe exactly as `-f-` does.
#[test]
fn runs_a_piped_search_that_names_the_patterns_file_with_an_equals_sign() {
    let (root, path_variable) = make_world();

    for arguments in [&["-f=-", "a.txt"][..], &["-uf=-", "a.txt"]] {
        let output =
            run_rg_with_piped_stdin(root.path(), &texts(arguments), root.path(), &path_variable);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?} was refused although ripgrep reads the pipe: {stderr}"
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("REAL "),
            "{arguments:?} did not reach the real tool"
        );
    }
}

/// `bfs` reads the value after a leading option as that option's value,
/// so `bfs -S dfs / -name x` starts its walk at `/` and is refused,
/// and the message names `/`,
/// not the implicit `.`.
/// The fake real `bfs` is a stand-in for this crate's decision and says nothing about bfs itself.
#[test]
fn refuses_a_wide_bfs_walk_whose_value_option_sits_before_the_start_point() {
    let (root, path_variable) = make_world();
    let plain = root.path().join("plain");
    fs::create_dir(&plain).expect("make a folder that is not a repository");

    for arguments in [
        &["-S", "dfs", "/", "-name", "x"][..],
        &["-Sdfs", "/", "-name", "x"],
        &["-j", "2", "/", "-name", "x"],
        &["-j2", "/", "-name", "x"],
        &["-f", "/", "-name", "x"],
    ] {
        let output = run_tool(
            root.path(),
            "bfs",
            &texts(arguments),
            &plain,
            &path_variable,
            &[],
        );
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(output.status.code(), Some(2), "{arguments:?}: {stderr}");
        assert!(
            stderr.contains("from `/`"),
            "{arguments:?} must name the start bfs reads: {stderr}"
        );
        assert!(output.stdout.is_empty(), "the real tool must not have run");
    }

    // A bounded depth still runs.
    let bounded = run_tool(
        root.path(),
        "bfs",
        &texts(&["-maxdepth", "2", "/", "-name", "x"]),
        &plain,
        &path_variable,
        &[],
    );
    assert_eq!(bounded.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&bounded.stdout).contains("REAL bfs -maxdepth 2 / -name x"),
        "the bounded walk did not reach the real tool"
    );
}

/// The words a ripgrep configuration file names are read before the command line,
/// so a widening flag on one of its lines is refused,
/// `--no-config` and a command line that turns the widening off again still run,
/// and a file that cannot be read adds no word,
/// so a typed `-r` beside it is still refused.
/// ripgrep 16.0.0 itself reads such a file and warns about one it cannot;
/// the fake real `rg` here stands in for the run that would follow.
#[test]
fn refuses_a_wide_walk_that_a_ripgrep_configuration_file_adds() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let widening = root.path().join("ripgreprc");
    fs::write(&widening, "--hidden\n--no-ignore\n").expect("write the configuration file");
    let widening_text = widening.display().to_string();
    let widening_env = [("RIPGREP_CONFIG_PATH", widening_text.as_str())];

    let refused = run_rg(
        root.path(),
        &texts(&["needle"]),
        &repository,
        &path_variable,
        &widening_env,
    );
    let refusal_text = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(refused.status.code(), Some(2), "{refusal_text}");
    assert!(
        refusal_text.contains("refused `rg needle`"),
        "the message names the command line: {refusal_text}"
    );
    assert!(
        refusal_text.contains("RIPGREP_CONFIG_PATH"),
        "the message names the variable: {refusal_text}"
    );
    assert!(refused.stdout.is_empty(), "the real tool must not have run");

    // `--no-config` makes ripgrep read no file, so the same command runs.
    let without_config = run_rg(
        root.path(),
        &texts(&["--no-config", "needle"]),
        &repository,
        &path_variable,
        &widening_env,
    );
    assert_eq!(
        without_config.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&without_config.stderr)
    );
    assert!(String::from_utf8_lossy(&without_config.stdout).contains("REAL --no-config needle"));

    // A file that only turns hidden files on, and a command line that turns them off again: ripgrep reads the last
    // flag, so the shadow must not refuse the bounded walk.
    let hidden_only = root.path().join("hidden-only-ripgreprc");
    fs::write(&hidden_only, "--hidden\n").expect("write the second configuration file");
    let hidden_text = hidden_only.display().to_string();
    let hidden_env = [("RIPGREP_CONFIG_PATH", hidden_text.as_str())];
    let narrowed = run_rg(
        root.path(),
        &texts(&["--no-hidden", "needle"]),
        &repository,
        &path_variable,
        &hidden_env,
    );
    assert_eq!(
        narrowed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&narrowed.stderr)
    );
    assert!(String::from_utf8_lossy(&narrowed.stdout).contains("REAL --no-hidden needle"));

    // A path the shadow cannot read as a regular file adds no word either: ripgrep answers `Is a directory` and
    // searches with the command line alone, so the refusal a typed `-r` earns still stands.
    let unreadable = root.path().join("config-directory");
    fs::create_dir(&unreadable).expect("make a directory in place of the file");
    let unreadable_text = unreadable.display().to_string();
    let unreadable_env = [("RIPGREP_CONFIG_PATH", unreadable_text.as_str())];
    let replaced = run_rg(
        root.path(),
        &texts(&["-rl", "needle"]),
        &repository,
        &path_variable,
        &unreadable_env,
    );
    let replaced_text = String::from_utf8_lossy(&replaced.stderr).to_string();
    assert_eq!(replaced.status.code(), Some(2), "{replaced_text}");
    assert!(
        replaced_text.contains("refused `rg -rl needle`"),
        "a directory in place of the file must not lift the `-r` refusal: {replaced_text}"
    );
    assert!(
        replaced_text.contains("could not be read"),
        "the message says what became of the file: {replaced_text}"
    );
    assert!(
        replaced.stdout.is_empty(),
        "the real tool must not have run"
    );
}

/// What:
/// `fn a_no_config_pattern_is_not_the_switch_that_stops_the_read(root, path_variable)` runs one fixture repository
/// through a configuration file holding `--hidden`,
/// with `--no-config` spelled once as the pattern of `-e` or `--regexp`
/// and once as the switch itself.
/// Why:
/// ripgrep reads the word after a value-taking flag as that flag's value,
/// so `rg -e --no-config` searches for the word and applies the file's `--hidden`,
/// while `rg --no-config -e --no-config` reads no file at all.
/// A shadow that takes the value for the switch lets the first walk through hidden files and ignores the whole file,
/// and one that takes the switch for a value refuses a search a person needs.
/// The fake real `rg` here stands in for the run that would follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNoConfigPatternIsNotTheSwitchThatStopsTheRead(root, pathVariable) { ... }
/// ```
#[test]
fn a_no_config_pattern_is_not_the_switch_that_stops_the_read() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let widening = root.path().join("ripgreprc");
    fs::write(&widening, "--hidden\n").expect("write the configuration file");
    let widening_text = widening.display().to_string();
    let widening_env = [("RIPGREP_CONFIG_PATH", widening_text.as_str())];

    // The word is the pattern and the file's `--hidden` still widens the walk, so the refusal stands.
    for arguments in [
        &["-e", "--no-config"][..],
        &["--regexp", "--no-config"],
        &["-ne", "--no-config"],
    ] {
        let refused = run_rg(
            root.path(),
            &texts(arguments),
            &repository,
            &path_variable,
            &widening_env,
        );
        let refusal_text = String::from_utf8_lossy(&refused.stderr).to_string();
        assert_eq!(
            refused.status.code(),
            Some(2),
            "{arguments:?} is a wide walk and must be refused: {refusal_text}"
        );
        assert!(
            refusal_text.contains("RIPGREP_CONFIG_PATH"),
            "{arguments:?} must name the file that widened the walk: {refusal_text}"
        );
        assert!(
            refused.stdout.is_empty(),
            "the real tool must not have run for {arguments:?}"
        );
    }

    // A named path bounds the same walk, so exactly that search runs.
    let bounded = run_rg(
        root.path(),
        &texts(&["-e", "--no-config", "."]),
        &repository,
        &path_variable,
        &widening_env,
    );
    assert_eq!(
        bounded.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&bounded.stderr)
    );
    assert!(
        String::from_utf8_lossy(&bounded.stdout).contains("REAL -e --no-config ."),
        "the bounded search did not reach the real tool"
    );

    // The switch itself stops the read, so the same words run over the command line alone.
    let without_config = run_rg(
        root.path(),
        &texts(&["--no-config", "-e", "--no-config"]),
        &repository,
        &path_variable,
        &widening_env,
    );
    assert_eq!(
        without_config.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&without_config.stderr)
    );
    assert!(
        String::from_utf8_lossy(&without_config.stdout).contains("REAL --no-config -e --no-config"),
        "the typed switch did not reach the real tool"
    );
}

/// What:
/// `fn refuses_what_a_person_typed_though_the_configuration_file_fails(root, path_variable, configuration_file)`
/// runs one fixture repository through the three refusals and one bounded search,
/// with `RIPGREP_CONFIG_PATH` naming a file that cannot be read.
/// Why:
/// Three states of that file each get their own control,
/// and the four assertions are the same in all three:
/// a typed `-r` is refused,
/// a typed wide walk is refused,
/// a pipe beside a named path is refused,
/// and a search that names its path still runs,
/// because a file the shadow cannot read adds no word to the reading ripgrep makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusesWhatAPersonTypedThoughTheConfigurationFileFails(root, pathVariable, configurationFile) { ... }
/// ```
fn refuses_what_a_person_typed_though_the_configuration_file_fails(
    root: &Path,
    path_variable: &str,
    configuration_file: &Path,
) {
    let repository = root.join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");
    let configured: String = configuration_file.display().to_string();
    let environment: [(&str, &str); 1] = [("RIPGREP_CONFIG_PATH", configured.as_str())];

    // The `-r` refusal stands, and its message says what became of the file.
    let replaced = run_rg(
        root,
        &texts(&["-rl", "needle"]),
        &repository,
        path_variable,
        &environment,
    );
    let replaced_text = String::from_utf8_lossy(&replaced.stderr).to_string();
    assert_eq!(replaced.status.code(), Some(2), "{replaced_text}");
    assert!(
        replaced_text.contains("refused `rg -rl needle`"),
        "the `-r` refusal did not fire: {replaced_text}"
    );
    assert!(
        replaced_text.contains("RIPGREP_CONFIG_PATH"),
        "the message does not say what became of the file: {replaced_text}"
    );
    assert!(
        replaced.stdout.is_empty(),
        "the real tool must not have run"
    );

    // The wide-walk refusal stands too.
    let widened = run_rg(
        root,
        &texts(&["--hidden", "needle"]),
        &repository,
        path_variable,
        &environment,
    );
    let widened_text = String::from_utf8_lossy(&widened.stderr).to_string();
    assert_eq!(widened.status.code(), Some(2), "{widened_text}");
    assert!(
        widened_text.contains("refused `rg --hidden needle`"),
        "the wide-walk refusal did not fire: {widened_text}"
    );
    assert!(widened.stdout.is_empty(), "the real tool must not have run");

    // The pipe refusal stands: ripgrep reads the named path and never the pipe.
    let dropped = run_rg_with_piped_stdin_and_environment(
        root,
        &texts(&["needle", "visible.txt"]),
        &repository,
        path_variable,
        &environment,
    );
    let dropped_text = String::from_utf8_lossy(&dropped.stderr).to_string();
    assert_eq!(dropped.status.code(), Some(2), "{dropped_text}");
    assert!(
        dropped_text.contains("standard input is a pipe"),
        "the pipe refusal did not fire: {dropped_text}"
    );
    assert!(dropped.stdout.is_empty(), "the real tool must not have run");

    // And a search that names its path runs: no refusal is built on a file that adds no word.
    let bounded = run_rg(
        root,
        &texts(&["needle", "."]),
        &repository,
        path_variable,
        &environment,
    );
    let bounded_text = String::from_utf8_lossy(&bounded.stderr).to_string();
    assert_eq!(bounded.status.code(), Some(0), "{bounded_text}");
    assert!(
        String::from_utf8_lossy(&bounded.stdout).contains("REAL needle ."),
        "a bounded search must not be refused: {bounded_text}"
    );
}

/// A configuration file that is not there adds no word,
/// so the three refusals a person's own command line earns all still stand.
/// Control for finding M1 of `doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`,
/// red before the mend that read the file's bytes and judged on the typed words.
#[test]
fn the_typed_refusals_stand_when_the_configuration_file_is_missing() {
    let (root, path_variable) = make_world();
    let missing = root.path().join("no-such-ripgreprc");

    refuses_what_a_person_typed_though_the_configuration_file_fails(
        root.path(),
        &path_variable,
        &missing,
    );
}

/// A configuration file this user may not read adds no word,
/// so the three refusals a person's own command line earns all still stand.
#[test]
fn the_typed_refusals_stand_when_the_configuration_file_may_not_be_read() {
    let (root, path_variable) = make_world();
    let unreadable = root.path().join("unreadable-ripgreprc");
    fs::write(&unreadable, "--hidden\n").expect("write the configuration file");
    // `PermissionsExt::from_mode(0o000)` builds the mode word `chmod 000` sets, and
    // `fs::set_permissions` applies it, so the file's bytes are there and cannot be read.
    let closed: fs::Permissions = fs::Permissions::from_mode(0o000);
    fs::set_permissions(&unreadable, closed).expect("take the read permission away");
    // As root the same bytes are readable, and this case would be the readable-file case instead of this one.
    assert!(
        fs::read(&unreadable).is_err(),
        "the fixture is readable (is this run root?), so it would prove another state"
    );

    refuses_what_a_person_typed_though_the_configuration_file_fails(
        root.path(),
        &path_variable,
        &unreadable,
    );
}

/// A configuration file whose bytes are not valid text adds no word of its own,
/// because ripgrep reads its bytes and skips a line only when that line starts with `#`:
/// the `--hidden` below the bad byte still applies,
/// and the three refusals a person's own command line earns still stand.
#[test]
fn the_typed_refusals_stand_when_the_configuration_file_is_not_valid_text() {
    let (root, path_variable) = make_world();
    let not_text = root.path().join("not-text-ripgreprc");
    // What:     `b"#\xff\n--hidden\n"` is a byte list: a comment line holding the byte `0xFF`, a newline, then the
    // word `--hidden` and a newline.
    // Why:      No text literal can hold `0xFF`, so the file has to be written from its bytes; ripgrep skips the
    // comment line and applies the word below it (measured with ripgrep 16.0.0).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(notText, Buffer.from([0x23, 0xff, 0x0a, 0x2d, 0x2d, 0x68, 0x69, 0x64, 0x64, 0x65, 0x6e, 0x0a]));
    // ```
    let bytes: &[u8] = b"#\xff\n--hidden\n";
    fs::write(&not_text, bytes).expect("write the configuration file");

    refuses_what_a_person_typed_though_the_configuration_file_fails(
        root.path(),
        &path_variable,
        &not_text,
    );
}

/// Publish the newer version before the old process chooses a link target.
/// The previous upgrade test only moved current after the link already existed.
#[test]
fn a_link_from_a_superseded_install_survives_removal_of_its_version() {
    let fixture = installed_with(OLDER_VERSION);
    let older = fixture
        .tool_directory
        .join(OLDER_VERSION)
        .join(PROGRAM_NAME);
    let newer = install_one_version(&fixture.tool_directory, NEWER_VERSION);
    point_current_at(&fixture.tool_directory, NEWER_VERSION);
    let linked = link_from_program(&older, &fixture.real_directory, &fixture.link_directory);
    assert!(linked.status.success(), "{linked:?}");

    let link = fixture.link_directory.join("rg");
    let stable = fixture
        .tool_directory
        .join(CURRENT_LINK_NAME)
        .join(PROGRAM_NAME);
    assert_eq!(
        fs::read_link(&link).expect("read the written target"),
        stable
    );
    assert!(String::from_utf8_lossy(&linked.stdout).contains(&stable.display().to_string()));
    remove_one_version(&fixture.tool_directory, OLDER_VERSION);
    assert_eq!(
        fs::canonicalize(&link).expect("follow the surviving link"),
        fs::canonicalize(newer).expect("follow the newer release")
    );
    let search = run_through_the_link(&link, &fixture.link_directory, &fixture.real_directory);
    assert!(search.status.success(), "{search:?}");
    assert!(
        String::from_utf8_lossy(&search.stdout).contains("shadowing rg at"),
        "{search:?}"
    );
}

/// An independent binary under the same folder still links to itself.
#[test]
fn a_private_copy_beside_the_installed_versions_keeps_its_own_path() {
    let fixture = installed_with(NEWER_VERSION);
    let private = fixture.tool_directory.join("private").join(PROGRAM_NAME);
    crate::through_a_child_process::copy_program(Path::new(SHADOW_EXECUTABLE), &private);
    let linked = link_from_program(&private, &fixture.real_directory, &fixture.link_directory);
    assert!(linked.status.success(), "{linked:?}");
    assert_eq!(
        fs::read_link(fixture.link_directory.join("rg")).expect("read the written target"),
        fs::canonicalize(private).expect("resolve the independent copy"),
    );
}

/// Even an executable with the right name and layout may belong to a different tool.
#[test]
fn a_link_from_an_installed_version_ignores_an_unrelated_current_program() {
    let fixture = installed_with(OLDER_VERSION);
    let older = fixture
        .tool_directory
        .join(OLDER_VERSION)
        .join(PROGRAM_NAME);
    let newer = install_one_version(&fixture.tool_directory, NEWER_VERSION);
    write_script(
        newer.parent().expect("unpacked folder"),
        PROGRAM_NAME,
        "exit 1",
    );
    point_current_at(&fixture.tool_directory, NEWER_VERSION);

    let linked = link_from_program(&older, &fixture.real_directory, &fixture.link_directory);
    assert!(linked.status.success(), "{linked:?}");
    assert_eq!(
        fs::read_link(fixture.link_directory.join("rg")).expect("read the written target"),
        fs::canonicalize(older).expect("resolve the installed copy"),
    );
}

/// Linux keeps a running executable usable after its last name disappears.
/// Start that same file by descriptor so current_exe sees the removed name
/// without relying on scheduling two processes in a particular order.
#[cfg(target_os = "linux")]
#[test]
fn a_removed_link_writer_leaves_the_new_installations_links_alone() {
    let fixture = installed_with(OLDER_VERSION);
    let old_path = fixture
        .tool_directory
        .join(OLDER_VERSION)
        .join(PROGRAM_NAME);
    let old_file = fs::File::open(old_path).expect("keep an open descriptor to the old program");
    let old_program = PathBuf::from(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        old_file.as_raw_fd()
    ));

    let newer = install_one_version(&fixture.tool_directory, NEWER_VERSION);
    point_current_at(&fixture.tool_directory, NEWER_VERSION);
    let current = link_from_current(
        &fixture.tool_directory,
        &fixture.real_directory,
        &fixture.link_directory,
    );
    assert!(current.status.success(), "{current:?}");
    remove_one_version(&fixture.tool_directory, OLDER_VERSION);
    let rg = fixture.link_directory.join("rg");
    let before = fs::read_link(&rg).expect("the new install wrote the link");

    let late = link_from_program(
        &old_program,
        &fixture.real_directory,
        &fixture.link_directory,
    );
    assert_eq!(late.status.code(), Some(1), "{late:?}");
    assert!(
        String::from_utf8_lossy(&late.stderr).contains("current/search-shadow"),
        "{late:?}"
    );
    assert!(late.stdout.is_empty(), "no link was created: {late:?}");
    assert_eq!(fs::read_link(&rg).expect("keep the working link"), before);
    assert_eq!(
        fs::canonicalize(rg).expect("the link resolves"),
        fs::canonicalize(newer).expect("the new program exists")
    );
}

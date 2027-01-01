//! What:
//!     The binary-boundary tests of `fs-id`.
//!     Each test starts the built program on real paths and compares its lines with what
//!     `monochromatic-fs-id` answers for the same paths.
//! Why:
//!     The command's options,
//!     its line format,
//!     its failure line,
//!     and its exit status only show at the binary boundary.
//!     The library is asked in the same test so the expected line is not guessed or copied by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fs-id-command.test.ts: spawn the built binary, read both streams and compare with the library
//! ```

use monochromatic_empty_home as _;

/// What:
///     The library's entry point and the two result types.
/// Why:
///     The test asks the same library for the line the command must print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type ResolveOptions, resolveFsIdWith } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    ResolveOptions,
    resolve_fs_id_with,
};
/// What:
///     `OsStr` is borrowed text in the operating system's own form,
///     where its sibling `OsString` owns it.
/// Why:
///     Options and paths are lent to the child process as `OsStr`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::ffi::OsStr;
/// What:
///     File operations for fixtures that need a held file or a script.
/// Why:
///     The Linux deleted-file and fake-program cases make real fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, rmSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;
/// What:
///     `AsRawFd` gives the open file's descriptor number on Linux.
/// Why:
///     The held deleted file is named through `/proc/<pid>/fd/<number>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: file.fd.
/// ```
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd as _;
/// What:
///     `OwnedFd` owns a file descriptor that `Stdio` can hand to a child.
/// Why:
///     The closed-pipe test gives the child a pipe whose reader is already gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a file descriptor number.
/// ```
#[cfg(unix)]
use std::os::fd::OwnedFd;
/// What:
///     `OsStrExt` adds `OsStr::from_bytes` on Unix.
/// Why:
///     A non-UTF-8 argument cannot be written as a Rust string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Uint8Array.
/// ```
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt as _;
/// What:
///     `PermissionsExt` sets the executable mode of the fake `findmnt` script.
/// Why:
///     The operating system starts it as a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt as _;
/// What:
///     `UnixStream` makes a connected pair of local sockets without a named path.
/// Why:
///     Dropping the reader leaves the writer with no reader before the child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { socketPair } from 'node:net';
/// ```
#[cfg(unix)]
use std::os::unix::net::UnixStream;
/// What:
///     Borrowed paths and `PathBuf`,
///     an owned path.
/// Why:
///     Arguments borrow a path and fixtures own their paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Stdio` redirects a child stream to a file or pipe.
/// Why:
///     The write-error and closed-pipe tests need stdout set before the child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawnSync({ stdio: ['ignore', fileOrPipe, 'pipe'] })
/// ```
#[cfg(unix)]
use std::process::Stdio;
/// What:
///     `Command` starts the built program,
///     `Output` holds its two streams and status,
///     and `Stdio` says where a stream comes from.
/// Why:
///     Every test drives the real binary as a caller does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
///     `Builder` makes a disposable folder with a chosen prefix,
///     and `TempDir` deletes it when dropped.
/// Why:
///     A failed assertion must not leave its fixture folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     The path Cargo gives the test binary of this crate for the freshly built `fs-id` program.
/// Why:
///     It names the binary of this build,
///     whatever the profile and platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_fs_id!;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_fs-id");
/// What:
///     The status a program returns for success.
/// Why:
///     Tests state the exact status they expect instead of testing only zero or nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUCCESS_STATUS = 0;
/// ```
const SUCCESS_STATUS: i32 = 0;
/// What:
///     The status Rust's `ExitCode::FAILURE` reports,
///     from `library/std/src/sys/process/motor.rs:260` and the Unix and Windows process modules.
/// Why:
///     A failed path or failed stdout write must end with this exact status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_STATUS = 1;
/// ```
const FAILURE_STATUS: i32 = 1;
/// What:
///     The status clap's usage errors exit with,
///     `USAGE_CODE` in clap_builder 4.6.10 `src/util/mod.rs:32`.
/// Why:
///     A missing path is a command-line usage error,
///     not a path failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE_STATUS = 2;
/// ```
const USAGE_STATUS: i32 = 2;

/// What:
///     A fresh disposable folder under Cargo's build directory.
/// Why:
///     Every test gets a real folder of its own that is removed even when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(label: string): string {
///   return mkdtempSync(path.join(CARGO_TARGET_TMPDIR, `fs-id-cli-${label}-`));
/// }
/// ```
fn fixture_folder(label: &str) -> TempDir {
    let prefix: String = format!("fs-id-cli-{label}-");
    // `tempdir_in` makes the folder under Cargo's build directory and deletes it on drop.
    return Builder::new()
        .prefix(&prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("make the fixture folder");
}

/// What:
///     A test stand-in for the binary's path escaping,
///     covering only the ordinary fixture paths these tests use.
/// Why:
///     Fixture paths are UTF-8 with no control characters,
///     so only a Windows backslash needs escaping here.
///     `main_tests.rs` checks every escape form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapedFixturePath(path: string): string {
///   return path.replaceAll('\\', '\\\\');
/// }
/// ```
fn escaped_fixture_path(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "\\\\");
}

/// What:
///     The stdout line the library's answer must print for a path.
/// Why:
///     The test compares the binary with the library's own answer instead of a fixed identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedLine(path: string, preserveTargetPath: boolean): string {
///   const resolution = resolveFsIdWith(path, { emitDiagnostics: false, preserveTargetPath });
///   return `${escapedFixturePath(path)}\t${resolution.value}\t${resolution.isStable ? 'stable' : 'runtime'}\t${resolution.reason ?? ''}`;
/// }
/// ```
fn expected_line(
    path: &Path,
    preserve_target_path: bool,
) -> Result<String, FsIdError> {
    let options: ResolveOptions = ResolveOptions {
        emit_diagnostics: false,
        preserve_target_path,
    };
    // `?` returns the library's error when the path cannot be resolved.
    let resolution = resolve_fs_id_with(path, options)?;
    let stability: &str = if resolution.is_stable() {
        "stable"
    } else {
        "runtime"
    };
    // `unwrap_or_default` gives an empty text when there is no reason.
    let reason: String = resolution.reason.unwrap_or_default();
    return Ok(format!(
        "{}\t{}\t{stability}\t{reason}",
        escaped_fixture_path(path),
        resolution.value
    ));
}

/// What:
///     Starts the built program with the given arguments.
/// Why:
///     Every case passes its own options and paths to the real binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runFsId(args: string[]): Output {
///   return spawnSync(BIN, args, { encoding: 'utf8' });
/// }
/// ```
fn run_fs_id(arguments: &[&OsStr]) -> Output {
    return Command::new(BIN)
        .args(arguments)
        .output()
        .expect("start the built fs-id program");
}

/// What:
///     Checks that every real path prints its own path and the library's answer,
///     in the order given.
/// Why:
///     The line format,
///     its path field and path order are what a script reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(`${expected(checkout)}\n${expected(fixture)}\n`);
/// ```
#[test]
fn each_real_path_prints_its_path_and_the_libraries_answer_in_order() {
    let folder: TempDir = fixture_folder("real-paths");
    let checkout: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output: Output = run_fs_id(&[checkout.as_os_str(), folder.path().as_os_str()]);
    let expected_checkout: String =
        expected_line(checkout, false).expect("the checkout has an identity");
    let expected_folder: String =
        expected_line(folder.path(), false).expect("the fixture folder has an identity");
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "fs-id failed on real paths: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("identity lines are UTF-8"),
        format!("{expected_checkout}\n{expected_folder}\n")
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a failure in the middle of the list names the path once,
///     both other paths still print in order,
///     and the exit status is failing.
/// Why:
///     One bad path must not hide or mis-pair the answers around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(`${expected(first)}\n${expected(last)}\n`);
/// expect(stderr.lines).toHaveLength(1);
/// expect(status).toBe(1);
/// ```
#[test]
fn a_failed_path_in_the_middle_names_its_path_and_the_others_still_print() {
    let first: TempDir = fixture_folder("middle-first");
    let last: TempDir = fixture_folder("middle-last");
    let missing: PathBuf = first.path().join("missing-path");
    let output: Output = run_fs_id(&[
        first.path().as_os_str(),
        missing.as_os_str(),
        last.path().as_os_str(),
    ]);
    let expected_first: String =
        expected_line(first.path(), false).expect("the first folder has an identity");
    let expected_last: String =
        expected_line(last.path(), false).expect("the last folder has an identity");
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(
        String::from_utf8(output.stdout).expect("identity lines are UTF-8"),
        format!("{expected_first}\n{expected_last}\n")
    );
    let stderr: String = String::from_utf8(output.stderr).expect("escaped error line is UTF-8");
    assert_eq!(stderr.lines().count(), 1, "one error line: {stderr}");
    let escaped_missing: String = escaped_fixture_path(&missing);
    assert!(
        stderr.starts_with(&format!("fs-id: cannot read the path {escaped_missing}: ")),
        "the error line names the path: {stderr}"
    );
    assert_eq!(
        stderr.matches(&escaped_missing).count(),
        1,
        "the path is named once: {stderr}"
    );
}

/// What:
///     Checks that `--no-canonicalize` asks the library about a missing path without canonicalizing it.
/// Why:
///     The flag must reach the library,
///     and its failure differs from a canonicalize failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderr).toContain('cannot tell which filesystem holds');
/// expect(stderr).not.toContain('cannot read the path');
/// ```
#[test]
fn no_canonicalize_is_used_for_a_missing_path() {
    let folder: TempDir = fixture_folder("no-canonicalize-missing");
    let missing: PathBuf = folder.path().join("missing-path");
    let output: Output = run_fs_id(&[OsStr::new("--no-canonicalize"), missing.as_os_str()]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(
        String::from_utf8(output.stdout).expect("no stdout is UTF-8"),
        ""
    );
    let stderr: String = String::from_utf8(output.stderr).expect("escaped error line is UTF-8");
    assert_eq!(stderr.lines().count(), 1, "one error line: {stderr}");
    let escaped_missing: String = escaped_fixture_path(&missing);
    assert!(
        stderr.starts_with(&format!(
            "fs-id: cannot tell which filesystem holds {escaped_missing}: "
        )),
        "the skipped canonicalize left the library to ask about the path: {stderr}"
    );
    assert!(
        !stderr.contains("cannot read the path"),
        "the path was not refused before the library asked: {stderr}"
    );
}

/// What:
///     Checks that `--no-canonicalize` resolves a deleted file kept open through `/proc`.
/// Why:
///     Canonicalizing such a path fails,
///     so this test fails if the flag is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = openSync(file, 'w'); unlinkSync(file);
/// expect(runFsId([`/proc/${pid}/fd/${held.fd}`]).status).not.toBe(0);
/// expect(runFsId(['--no-canonicalize', `/proc/${pid}/fd/${held.fd}`]).status).toBe(0);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn no_canonicalize_resolves_a_deleted_open_file() {
    let folder: TempDir = fixture_folder("deleted-open-file");
    let held_path: PathBuf = folder.path().join("held-file");
    let held = fs::File::create(&held_path).expect("create the held file");
    fs::remove_file(&held_path).expect("remove the held file while it stays open");
    let proc_path: PathBuf = PathBuf::from(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        held.as_raw_fd()
    ));
    let without_flag: Output = run_fs_id(&[proc_path.as_os_str()]);
    assert_eq!(without_flag.status.code(), Some(FAILURE_STATUS));
    assert_eq!(
        String::from_utf8(without_flag.stdout).expect("no stdout is UTF-8"),
        ""
    );
    let with_flag: Output = run_fs_id(&[OsStr::new("--no-canonicalize"), proc_path.as_os_str()]);
    let expected: String =
        expected_line(&proc_path, true).expect("the deleted open file has an identity");
    assert_eq!(
        with_flag.status.code(),
        Some(SUCCESS_STATUS),
        "fs-id --no-canonicalize failed: {}",
        String::from_utf8_lossy(&with_flag.stderr)
    );
    assert_eq!(
        String::from_utf8(with_flag.stdout).expect("identity line is UTF-8"),
        format!("{expected}\n")
    );
    assert_eq!(String::from_utf8_lossy(&with_flag.stderr), "");
}

/// What:
///     Checks that a non-UTF-8 argument appears as `\xNN` bytes in the stderr record.
/// Why:
///     Two different paths must never print the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderr).toContain('missing-\\xff-name');
/// ```
#[cfg(unix)]
#[test]
fn a_non_utf8_argument_is_escaped() {
    let folder: TempDir = fixture_folder("non-utf8");
    let raw_name: &OsStr = OsStr::from_bytes(b"missing-\xff-name");
    let missing: PathBuf = folder.path().join(raw_name);
    let output: Output = run_fs_id(&[missing.as_os_str()]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(
        String::from_utf8(output.stdout).expect("no stdout is UTF-8"),
        ""
    );
    let stderr: String = String::from_utf8(output.stderr).expect("escaped error line is UTF-8");
    assert_eq!(stderr.lines().count(), 1, "one error line: {stderr}");
    let expected_prefix: String = format!(
        "fs-id: cannot read the path {}/missing-\\xff-name: ",
        escaped_fixture_path(folder.path())
    );
    assert!(
        stderr.starts_with(&expected_prefix),
        "the escaped path field is present: {stderr}"
    );
}

/// What:
///     Checks that a fake `findmnt` whose error holds a line break and a tab still prints one stdout record.
/// Why:
///     The reviewer split one record into two with such a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.PATH = fakeDir; // fake findmnt prints "first line\nsecond\tline" and exits 1
/// expect(stdout.lines).toHaveLength(1);
/// expect(stdout).toContain('first line\\nsecond\\tline');
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_fake_findmnt_with_line_breaks_stays_one_record() {
    let folder: TempDir = fixture_folder("fake-findmnt");
    let script_path: PathBuf = folder.path().join("findmnt");
    let script: &str = "#!/bin/sh\nprintf 'first line\\nsecond\\tline\\n' >&2\nexit 1\n";
    fs::write(&script_path, script).expect("write the fake findmnt program");
    let mut permissions = fs::metadata(&script_path)
        .expect("read the fake findmnt permissions")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script_path, permissions).expect("make the fake findmnt executable");
    let output: Output = Command::new(BIN)
        .env("PATH", folder.path())
        .arg("/proc")
        .output()
        .expect("start fs-id with the fake findmnt");
    assert!(
        output.status.success(),
        "fs-id failed with the fake findmnt: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout: String = String::from_utf8(output.stdout).expect("escaped record is UTF-8");
    assert_eq!(stdout.matches('\n').count(), 1, "one record line: {stdout}");
    assert_eq!(stdout.matches('\t').count(), 3, "four fields: {stdout}");
    assert!(
        stdout.starts_with("/proc\t"),
        "the path starts the line: {stdout}"
    );
    assert!(
        stdout.contains("first line\\nsecond\\tline"),
        "the reason keeps its escaped breaks: {stdout}"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a stdout write failure is reported on stderr and exits with status 1.
/// Why:
///     `println!` panicked with status 101 on a full disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(1);
/// expect(stderr).toContain('cannot write standard output');
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_full_stdout_reports_its_error_and_exits_failure() {
    let folder: TempDir = fixture_folder("full-stdout");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let output: Output = Command::new(BIN)
        .arg(folder.path())
        .stdout(Stdio::from(full))
        .stderr(Stdio::piped())
        .output()
        .expect("start fs-id with stdout on /dev/full");
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    let stderr: String = String::from_utf8(output.stderr).expect("escaped error line is UTF-8");
    assert_eq!(stderr.lines().count(), 1, "one error line: {stderr}");
    assert!(
        stderr.contains("cannot write standard output"),
        "the write failure is named: {stderr}"
    );
}

/// What:
///     Checks that a closed stdout pipe ends quietly with success.
/// Why:
///     `println!` panicked with status 101 when the reader was gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(0);
/// expect(stderr).toBe('');
/// ```
#[cfg(unix)]
#[test]
fn a_closed_stdout_pipe_ends_quietly() {
    let folder: TempDir = fixture_folder("closed-pipe");
    let (reader, writer) = UnixStream::pair().expect("make a local socket pair");
    drop(reader);
    // `OwnedFd::from` transfers the writer socket to the child's standard output.
    let writer_fd: OwnedFd = writer.into();
    let output: Output = Command::new(BIN)
        .arg(folder.path())
        .stdout(Stdio::from(writer_fd))
        .stderr(Stdio::piped())
        .output()
        .expect("start fs-id with a closed stdout pipe");
    assert_eq!(output.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a call with no path writes a usage error and exits with status 2.
/// Why:
///     Clap owns usage errors,
///     and a missing argument must not ask about an empty path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(USAGE_STATUS);
/// expect(stderr.toLowerCase()).toContain('usage');
/// ```
#[test]
fn no_path_is_a_usage_error() {
    let output: Output = run_fs_id(&[]);
    assert_eq!(output.status.code(), Some(USAGE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(stderr.contains("usage"), "usage is named: {stderr}");
    assert!(
        stderr.contains("path"),
        "the missing path is named: {stderr}"
    );
}

/// What:
///     Checks that `--help` exits with zero,
///     lists the options,
///     and does not leak the source comment blocks.
/// Why:
///     A person reads concise options here,
///     and the comments beside the declarations stay for readers of the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toContain('--no-canonicalize');
/// expect(stdout).not.toContain('What:');
/// expect(stdout).not.toContain("In TS you'd write");
/// ```
#[test]
fn help_lists_the_options_without_the_source_comments() {
    let output: Output = run_fs_id(&[OsStr::new("--help")]);
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "help must exit 0: {stdout}");
    assert!(stdout.contains("fs-id"), "help names the program: {stdout}");
    assert!(stdout.contains("Usage:"), "help lists usage: {stdout}");
    assert!(
        stdout.contains("--no-canonicalize"),
        "help lists --no-canonicalize: {stdout}"
    );
    assert!(stdout.contains("PATH"), "help lists PATH: {stdout}");
    for leaked in ["What:", "Why:", "In TS you'd write", "pseudocode", "```"] {
        assert!(
            !stdout.contains(leaked),
            "help must not leak {leaked:?}: {stdout}"
        );
    }
}

/// What:
///     Checks that `--version` exits with zero and starts with the program name.
/// Why:
///     Package managers read the version line from standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout.startsWith('fs-id ')).toBe(true);
/// ```
#[test]
fn version_prints_the_program_name_and_exits_zero() {
    let output: Output = run_fs_id(&[OsStr::new("--version")]);
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "version must exit 0: {stdout}");
    assert!(
        stdout.starts_with("fs-id "),
        "version starts with the program name: {stdout}"
    );
    assert!(
        stdout.as_bytes().iter().any(u8::is_ascii_digit),
        "version holds a number: {stdout}"
    );
}

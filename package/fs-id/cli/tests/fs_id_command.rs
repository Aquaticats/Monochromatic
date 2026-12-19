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
///     File operations for the disposable fixture folder.
/// Why:
///     A test makes a real folder,
///     asks about its identity and removes nothing beyond it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, rmSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     Borrowed and owned filesystem paths.
/// Why:
///     Arguments borrow a path and the fixture folder owns its text.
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
///     `Command` starts the built program and `Output` holds its two streams and status.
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
///     A fresh folder under Cargo's build directory for one test.
///     `PathBuf` owns the path,
///     where `&Path` would only borrow it.
/// Why:
///     Every test needs a real path of its own and no test writes under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchFolder(label: string): string {
///   const folder = path.join(CARGO_TARGET_TMPDIR, `fs-id-cli-${label}-${process.pid}`);
///   rmSync(folder, { recursive: true, force: true });
///   mkdirSync(folder, { recursive: true });
///   return folder;
/// }
/// ```
fn scratch_folder(label: &str) -> PathBuf {
    // `Path::new` borrows the compile-time build directory, and `join` makes an owned path under it.
    let folder: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fs-id-cli-{label}-{}", std::process::id()));
    // `exists` answers whether an earlier run of this test left the folder behind.
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("remove the old fixture folder");
    }
    fs::create_dir_all(&folder).expect("make the fixture folder");
    return folder;
}

/// What:
///     The line the library's answer must print.
/// Why:
///     The test compares the binary with the library's own answer instead of a fixed identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedLine(path: string, preserveTargetPath: boolean): string {
///   const resolution = resolveFsIdWith(path, { emitDiagnostics: false, preserveTargetPath });
///   return `${resolution.value}\t${resolution.isStable ? 'stable' : 'runtime'}\t${resolution.reason ?? ''}`;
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
    return Ok(format!("{}\t{stability}\t{reason}", resolution.value));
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
fn run_fs_id(arguments: &[&std::ffi::OsStr]) -> Output {
    return Command::new(BIN)
        .args(arguments)
        .output()
        .expect("start the built fs-id program");
}

/// What:
///     Checks that every real path prints exactly the line the library answers,
///     in the order given.
/// Why:
///     The line format and path order are what a script reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(`${expected(checkout)}\n${expected(fixture)}\n`);
/// ```
#[test]
fn each_real_path_prints_the_libraries_answer_in_order() {
    let folder: PathBuf = scratch_folder("real-paths");
    let checkout: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // `&[folder.as_path(), checkout]` lends Cargo arguments as an array of borrowed paths.
    let output: Output = run_fs_id(&[checkout.as_os_str(), folder.as_os_str()]);
    let expected_checkout: String =
        expected_line(checkout, false).expect("the checkout has an identity");
    let expected_folder: String =
        expected_line(&folder, false).expect("the fixture folder has an identity");
    assert!(
        output.status.success(),
        "fs-id failed on real paths: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("identity lines are UTF-8"),
        format!("{expected_checkout}\n{expected_folder}\n")
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    fs::remove_dir_all(&folder).expect("remove the fixture folder");
}

/// What:
///     Checks that `--no-follow` passes `preserve_target_path = true` to the library.
/// Why:
///     The option changes which path the library is asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(`${expected(fixture, true)}\n`);
/// ```
#[test]
fn no_follow_asks_about_the_path_as_it_is() {
    let folder: PathBuf = scratch_folder("no-follow");
    let output: Output = run_fs_id(&[std::ffi::OsStr::new("--no-follow"), folder.as_os_str()]);
    let expected: String =
        expected_line(&folder, true).expect("the fixture folder has an identity");
    assert!(
        output.status.success(),
        "fs-id --no-follow failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("identity lines are UTF-8"),
        format!("{expected}\n")
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    fs::remove_dir_all(&folder).expect("remove the fixture folder");
}

/// What:
///     Checks that a missing path writes one error line naming the path,
///     the other path still prints,
///     and the exit status is not zero.
/// Why:
///     One bad path must not hide the answers for the others,
///     and a script must still see the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toBe(`${expected(fixture)}\n`);
/// expect(stderr).toContain(missing);
/// expect(status).not.toBe(0);
/// ```
#[test]
fn a_failed_path_names_the_path_and_the_others_still_print() {
    let folder: PathBuf = scratch_folder("one-failed");
    let missing: PathBuf = folder.join("missing-path");
    let output: Output = run_fs_id(&[missing.as_os_str(), folder.as_os_str()]);
    let expected: String =
        expected_line(&folder, false).expect("the fixture folder has an identity");
    assert!(
        !output.status.success(),
        "a missing path must end with a failing status"
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("identity lines are UTF-8"),
        format!("{expected}\n")
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(stderr.lines().count(), 1, "one error line: {stderr}");
    assert!(
        stderr.starts_with(&format!("fs-id: {}: ", missing.display())),
        "the error line names the path: {stderr}"
    );
    fs::remove_dir_all(&folder).expect("remove the fixture folder");
}

/// What:
///     Checks that a call with no path writes a usage error and exits with status 2.
/// Why:
///     Clap owns usage errors,
///     and a missing argument must not ask about an empty path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(status).toBe(2);
/// expect(stderr.toLowerCase()).toContain('usage');
/// ```
#[test]
fn no_path_is_a_usage_error() {
    let output: Output = run_fs_id(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(stderr.contains("usage"), "usage is named: {stderr}");
    assert!(
        stderr.contains("path"),
        "the missing path is named: {stderr}"
    );
}

/// What:
///     Checks that `--help` exits with zero and lists the options.
/// Why:
///     A person reads the flags and the positional argument there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stdout).toContain('--no-follow');
/// expect(stdout).toContain('PATH');
/// ```
#[test]
fn help_lists_the_options_and_exits_zero() {
    let output: Output = run_fs_id(&[std::ffi::OsStr::new("--help")]);
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "help must exit 0: {stdout}");
    assert!(stdout.contains("fs-id"), "help names the program: {stdout}");
    assert!(stdout.contains("Usage:"), "help lists usage: {stdout}");
    assert!(
        stdout.contains("--no-follow"),
        "help lists --no-follow: {stdout}"
    );
    assert!(stdout.contains("PATH"), "help lists PATH: {stdout}");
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
    let output: Output = run_fs_id(&[std::ffi::OsStr::new("--version")]);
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

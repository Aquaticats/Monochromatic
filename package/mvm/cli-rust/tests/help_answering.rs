//! What:
//!     Real invocations of the built Rust `mvm` for help calls and for calls it must hand over.
//! Why:
//!     A help call must print its page without starting Node or any other program,
//!     and a call that is no help call must still reach today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // help_answering.test.ts: trap `node` on PATH and run help and non-help calls.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:      the wrapper and the trap script use Unix executable bits and `/bin/sh`.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that build the trap program and check its marker.
/// What:
///     `std::fs` writes and creates files and folders,
/// sets permissions and checks whether a path exists.
///     Its sibling `std::path` names paths without touching disk.
/// Why:
///     The test puts a trap `node` on PATH whose execution writes a marker file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import `PermissionsExt`,
/// the Unix permission mode helper.
/// What:
///     `PermissionsExt::from_mode(0o700)` builds the executable permission bits of a script.
///     Its sibling `fs::set_permissions` alone takes an existing `Permissions` value.
/// Why:
///     The trap script must be executable so the hand-over can start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync(path, 0o700)
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The test names the built binary,
/// the trap folder,
/// the trap script and the marker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder that starts the built binary.
/// What:
///     `Command` describes the program,
/// arguments and environment of one child process.
/// Why:
///     Each case runs the built `mvm` with a PATH holding only the trap folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the disposable folder builder.
/// What:
///     `Builder` makes a uniquely named folder inside `CARGO_TARGET_TMPDIR` and removes it on drop.
///     Its sibling `tempfile::tempdir` creates one under the system temporary folder.
/// Why:
///     The trap script and marker stay out of the system temporary folder and are removed with the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_mvm;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// A trap folder holding one executable `node` script and its marker path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trap = { root: TempDir; marker: string; bin: string };
/// ```
struct Trap {
    /// The disposable root that removes both folders.
    root: TempDir,
    /// The file the trap writes when it runs.
    marker: PathBuf,
    /// The only folder on the child's PATH.
    bin: PathBuf,
}

/// Build a folder holding an executable `node` that marks its start and exits 77.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trap(): Trap { ... }
/// ```
fn make_trap() -> Trap {
    // What: create the parent folder Cargo names for this test binary.
    // Why:  `tempdir_in` needs it to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(env.CARGO_TARGET_TMPDIR, { recursive: true });
    // ```
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR",))
        .expect("Cargo's test temporary folder must be creatable");
    // What: make one disposable root and take its own path.
    // Why:  the trap folder and marker are joined beneath it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(CARGO_TARGET_TMPDIR, 'mvm-help-trap-'));
    // ```
    let root: TempDir = Builder::new()
        .prefix("mvm-help-trap-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("the trap root must be creatable");
    let bin: PathBuf = root.path().join("bin");
    let marker: PathBuf = root.path().join("node-started");
    fs::create_dir_all(bin.as_path()).expect("the trap folder must be creatable");
    let script: PathBuf = bin.join("node");
    // What: write a shell script that touches the marker and exits 77.
    // Why:  its marker proves a hand-over started it, and its status differs from help's zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(script, '#!/bin/sh\n: > "$MARKER"\nexit 77\n');
    // ```
    fs::write(script.as_path(), "#!/bin/sh\n: > \"$MARKER\"\nexit 77\n")
        .expect("the trap script must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap script must be executable");
    return Trap {
        root,
        marker,
        bin,
    };
}

/// Run the built program with a chosen PATH and,
/// for the trap,
/// its marker variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithPath(args: string[], path: string, marker?: string): Output { ... }
/// ```
fn run_with_path(
    args: &[&str],
    path: &Path,
    trap: &Trap,
) -> Output {
    // What: build a child command with only PATH (and MARKER for the trap) in its environment.
    // Why:  no other program or inherited variable can affect the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(BIN, args, { env: { PATH: path, MARKER: marker }, encoding: 'utf8' });
    // ```
    let mut command = Command::new(BIN);
    command.args(args);
    command.env_clear();
    command.env("PATH", path.as_os_str());
    command.env("MARKER", trap.marker.as_os_str());
    // What: run the program to completion and collect its streams.
    // Why:  each case checks its exit status and text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(...);
    // ```
    return command.output().expect("the built mvm must start");
}

/// Remove a marker left by one case before the next case runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearMarker(marker: string): void { if (fs.existsSync(marker)) fs.rmSync(marker); }
/// ```
fn clear_marker(trap: &Trap) {
    if trap.marker.exists() {
        fs::remove_file(trap.marker.as_path()).expect("the old marker must be removable");
    }
}

/// Every help call answers on standard output,
/// exits zero,
/// and starts no trap program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers every help call without starting node', () => { ... });
/// ```
#[test]
fn help_calls_answer_without_starting_node() {
    let trap = make_trap();
    // What: the help calls and the first line each must print.
    // Why:  a call that fell through to Node would run the trap and leave the marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = [['--help', 'mvm - ephemeral VM manager'], ...];
    // ```
    let cases: &[(&[&str], &str)] = &[
        (&["--help"], "mvm - ephemeral VM manager"),
        (
            &["--backend", "libvirt", "--help"],
            "mvm - ephemeral VM manager",
        ),
        (&["create", "--help"], "Create and start a new VM"),
        (
            &["scan-a-branch", "--help"],
            "mvm scan-a-branch: scan what a branch adds",
        ),
        (&["ls", "--help"], "Usage: mvm ls"),
        (
            &["run-commit", "--help"],
            "Run a command line on a fresh machine",
        ),
    ];
    for &(args, first_line) in cases {
        clear_marker(&trap);
        let output: Output = run_with_path(args, trap.bin.as_path(), &trap);
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0,),
            "help for {args:?} must exit zero: {stderr}"
        );
        assert!(
            !trap.marker.exists(),
            "help for {args:?} must start no program"
        );
        assert!(
            stderr.is_empty(),
            "help for {args:?} must write nothing on stderr: {stderr}"
        );
        assert!(
            stdout.contains(first_line,),
            "help for {args:?} must print {first_line:?}: {stdout}",
        );
    }
    // What: an existing folder with no program at all stands as PATH.
    // Why:  help needs no Node even when PATH holds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const empty = join(root, 'empty'); mkdirSync(empty);
    // ```
    let empty: PathBuf = trap.root.path().join("empty");
    fs::create_dir_all(empty.as_path()).expect("the empty PATH folder must be creatable");
    clear_marker(&trap);
    let output: Output = run_with_path(&["--help"], empty.as_path(), &trap);
    assert_eq!(
        output.status.code(),
        Some(0,),
        "root help must succeed without Node"
    );
    assert!(
        String::from_utf8_lossy(output.stdout.as_slice(),)
            .starts_with("mvm - ephemeral VM manager\n",),
        "root help must print its first line",
    );
}

/// Calls that are no help call,
/// including refusals today prints,
/// are handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over every call that is not a help call', () => { ... });
/// ```
#[test]
fn calls_today_refuses_are_handed_over() {
    let trap = make_trap();
    // What: calls that are not help calls, including ones today refuses.
    // Why:  each must reach the program on PATH instead of printing a clap page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = [[], ['-h'], ['help'], ..., ['exec', 'vm', '--', 'tool', '--help']];
    // ```
    let calls: &[&[&str]] = &[
        &[],
        &["-h"],
        &["help"],
        &["--version"],
        &["exec", "vm", "--", "tool", "--help"],
        &["create", "--from", "--help"],
        &["destroy", "--by", "--help"],
        &["scan-a-branch", "--help", "junk"],
        &["scan-a-branch", "--base", "--help"],
        &["--", "--help"],
    ];
    for &args in calls {
        clear_marker(&trap);
        let output: Output = run_with_path(args, trap.bin.as_path(), &trap);
        assert!(
            trap.marker.exists(),
            "{args:?} must be handed over to the program on PATH",
        );
        assert_eq!(
            output.status.code(),
            Some(77,),
            "{args:?} must end with the trap program's status",
        );
    }
}

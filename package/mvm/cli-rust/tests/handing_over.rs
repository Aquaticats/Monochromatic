//! What:
//!     Real invocations of the built `mvm` against a disposable checkout holding a stand-in program,
//!     checking every property that must pass through the hand-over.
//! Why:
//!     The wrapper's whole promise is that nothing changes between the caller and today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // handing-over.test.ts: spawn the built mvm in a fake checkout and check its child.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:      the wrapper and these tests use Unix-only process calls and `/proc`.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that build fake checkouts and read the recorded log.
/// What:
///     `std::fs` creates folders,
/// copies the built program,
/// writes the stand-in and reads files.
///     Its siblings are `std::path` (names paths) and `std::io` (streams and errors).
/// Why:
///     Every test needs a disposable checkout holding the built `mvm` and a stand-in `cli.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the byte conversion for a non-UTF-8 argument on Unix.
/// What:
///     `OsStringExt::from_vec` builds an `OsString` from arbitrary bytes.
///     Its sibling `OsStr::to_string_lossy` would replace invalid bytes instead of preserving them.
/// Why:
///     One test passes bytes that are not valid UTF-8 and checks they arrive byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from([0x66, 0x6f, 0x6f, 0xff, 0xfe]).
/// ```
use std::os::unix::ffi::OsStringExt as _;

/// Import the permission-mode calls for making copied programs and symlinks usable.
/// What:
///     `PermissionsExt::from_mode` builds Unix permissions from an octal number,
///     and `symlink` creates a symbolic link.
///     Their siblings are `set_readonly` (cannot express a mode) and `hard_link` (needs one filesystem).
/// Why:
///     The copied `mvm` must be executable and the one-entry `PATH` holds a `node` symlink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join or test a path.
/// Why:
///     The test joins checkout folders and compares reported paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder and its stream handles.
/// What:
///     `Command` starts the copied `mvm`,
/// `Stdio` names how its three streams are wired,
///     and `Output` holds what a finished child wrote.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Each test is a real invocation with chosen arguments,
/// environment,
/// working folder and input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync, spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// Import the buffered reader that waits for the stand-in's first line.
/// What:
///     `BufRead::read_line` reads one line from the child's standard output.
///     Its sibling `read_to_string` waits for end of file.
/// Why:
///     The signal test waits for the child to be ready before sending SIGINT.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const reader = createInterface({ input: child.stdout });
/// ```
use std::io::{
    BufRead,
    BufReader,
    Write,
};

/// Import the temporary folder builder under Cargo's test temporary folder.
/// What:
///     `Builder::tempdir_in` creates a uniquely named folder inside a chosen parent and removes it on drop.
///     Its sibling `tempfile::tempdir` creates one under the system temporary folder,
/// which this repository forbids.
/// Why:
///     Every fake checkout lives under `CARGO_TARGET_TMPDIR` and is cleaned up even on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// Import the threading sleep used while waiting for the signal log line.
/// What:
///     `thread::sleep` pauses the test between reads.
///     Its sibling `std::time::Instant` measures how long the wait has lasted.
/// Why:
///     The child's signal handler writes its log just after the signal is sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await new Promise(resolve => setTimeout(resolve, 10));
/// ```
use std::thread;

/// Import the time types that bound the signal log wait.
/// What:
///     `Duration` is a span of time and `Instant` is a moment on the clock.
///     Their sibling is a bare number whose unit the reader must remember.
/// Why:
///     The test waits for an event with a deadline and fails instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The stand-in TypeScript program source,
/// compiled into this test binary.
/// What:
///     `include_str!` reads the sibling fixture file's bytes at build time.
///     Its sibling `fs::read_to_string` would read it at run time.
/// Why:
///     Each fake checkout writes this exact stand-in as its `package/mvm/cli/src/cli.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_PROGRAM = readFileSync(new URL('./fixture.stand-in-mvm.ts', import.meta.url), 'utf8');
/// ```
const FIXTURE_PROGRAM: &str = include_str!("fixture.stand-in-mvm.ts");

/// The built `mvm` binary Cargo gives this test.
/// What:
///     `env!("CARGO_BIN_EXE_mvm")` is Cargo's path for the crate's binary target.
///     Its sibling `option_env!` would let it be absent.
/// Why:
///     Every test copies this build into a fake checkout and starts it as a real child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_mvm;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The exit status the wrapper uses when it cannot hand over.
/// What:
///     `1` is the generic nonzero status.
///     Its sibling `0` names success.
/// Why:
///     Both refusal tests state the exact status instead of only "not zero".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_STATUS = 1;
/// ```
const REFUSAL_STATUS: i32 = 1;

/// The status the stand-in exits with to show the caller's status passes through.
/// What:
///     `7` is a value no ordinary failure uses,
/// so only the stand-in can have produced it.
///     Its siblings are `0` (success) and `1` (generic failure).
/// Why:
///     The caller receives exactly this status from the handed-over program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_EXIT_STATUS = 7;
/// ```
const FIXTURE_EXIT_STATUS: i32 = 7;

/// The number of bytes in the long argument.
/// What:
///     `200_000` is much longer than a command-line word usually is,
/// while staying inside Linux's argument limit.
///     Its siblings are a short word and a multi-megabyte word,
/// which Linux refuses.
/// Why:
///     A long argument must reach the handed-over program without truncation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_ARGUMENT_BYTES = 200_000;
/// ```
const LONG_ARGUMENT_BYTES: usize = 100_000;

/// The raw bytes of a non-UTF-8 argument.
/// What:
///     `b"foo\xff\xfe"` holds two bytes that no UTF-8 decoder accepts.
///     Its sibling `b"foo"` is ordinary ASCII text.
/// Why:
///     The hand-over passes the original bytes,
/// not a decoded string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NON_UTF8_ARGUMENT = Buffer.from([0x66, 0x6f, 0x6f, 0xff, 0xfe]);
/// ```
const NON_UTF8_ARGUMENT: &[u8] = b"foo\xff\xfe";

/// The raw bytes standard input carries in the pass-through test.
/// What:
///     These bytes include NUL,
/// newline and invalid UTF-8.
///     Their sibling is plain text,
/// which would hide binary corruption.
/// Why:
///     Standard input must reach the handed-over program unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDARD_INPUT_BYTES = Buffer.from([0x00, 0x01, 0x0a, 0xff, 0xfe]);
/// ```
const STANDARD_INPUT_BYTES: &[u8] = b"\x00\x01\x0a\xff\xfe";

/// The raw bytes standard error carries in the pass-through test.
/// What:
///     These bytes include NUL and invalid UTF-8.
///     Its sibling is one readable sentence.
/// Why:
///     Standard error must reach the caller unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDARD_ERROR_BYTES = Buffer.from([0x00, 0xff, 0x6f, 0x6b, 0x0a]);
/// ```
const STANDARD_ERROR_BYTES: &[u8] = b"\x00\xffok\n";

/// The longest wait for the signal handler's log line.
/// What:
///     `5` seconds is far longer than the nearly instant write and ends a hung child's test.
///     Its siblings are a millisecond,
/// too short on a busy machine,
/// and forever,
/// which can hang the suite.
/// Why:
///     The wait must end with a failure when no signal handler writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_WAIT_SECONDS = 5;
/// ```
const SIGNAL_WAIT_SECONDS: u64 = 5;

/// One fake checkout holding a copy of the built program and a stand-in.
/// What:
///     `FakeCheckout` owns the temporary root and names the copied `mvm` path.
///     Its sibling is a bare `TempDir`,
/// which would not name the program inside it.
/// Why:
///     Every test starts the copied program by path and needs the root alive while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FakeCheckout = { root: TempDir; mvm: string };
/// ```
struct FakeCheckout {
    /// The disposable root that removes itself when the test ends.
    root: TempDir,
    /// The copied executable the test starts.
    mvm: PathBuf,
}

/// Create a disposable checkout with the built program and the stand-in TypeScript file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeCheckout(prefix: string): FakeCheckout { ... }
/// ```
fn fake_checkout(prefix: &str) -> FakeCheckout {
    // What:     create the disposable root under Cargo's test temporary folder.
    // Why:      `tempdir_in` keeps scratch out of the system temporary folder and removes it on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(CARGO_TARGET_TMPDIR, prefix));
    // ```
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR"))
        .expect("Cargo's test temporary folder must be creatable");
    // What:     build the unique folder with the caller's prefix.
    // Why:      the prefix identifies a failed test's leftover folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = builder.prefix(prefix).tempdirIn(targetTmp);
    // ```
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the disposable checkout folder must be creatable");
    // What:     the folder holding the copied built binary at the cargo debug layout.
    // Why:      walking up from this copy must find the fake checkout's TypeScript file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binaryFolder = join(root.path(), 'package/mvm/cli-rust/target/debug');
    // ```
    let binary_folder: PathBuf = root.path().join("package/mvm/cli-rust/target/debug");
    fs::create_dir_all(binary_folder.as_path()).expect("the fake target folder must be creatable");
    // What:     the copied executable's path.
    // Why:      the test starts this copy, so its ancestors are the fake checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mvm = join(binaryFolder, 'mvm');
    // ```
    let mvm: PathBuf = binary_folder.join("mvm");
    fs::copy(BIN, mvm.as_path()).expect("the built mvm must be copyable");
    // What:     make the copy executable for its owner.
    // Why:      the filesystem may not keep the mode through the copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(mvm, 0o700);
    // ```
    fs::set_permissions(mvm.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the copied mvm must be made executable");
    // What:     the folder where today's `cli.ts` is expected inside the fake checkout.
    // Why:      the copied program finds this file first while walking up its ancestors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scriptFolder = join(root.path(), 'package/mvm/cli/src');
    // ```
    let script_folder: PathBuf = root.path().join("package/mvm/cli/src");
    fs::create_dir_all(script_folder.as_path()).expect("the fake script folder must be creatable");
    // What:     write the stand-in program where the wrapper looks for today's program.
    // Why:      the test observes what the wrapper passed to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(scriptFolder, 'cli.ts'), FIXTURE_PROGRAM);
    // ```
    fs::write(script_folder.join("cli.ts"), FIXTURE_PROGRAM)
        .expect("the stand-in program must be writable");
    // What:     write this crate's manifest at the fake checkout root.
    // Why:      the wrapper stops at the nearest checkout holding this crate's manifest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root.path(), 'package/mvm/cli-rust/Cargo.toml'), '');
    // ```
    fs::write(
        root.path().join("package/mvm/cli-rust/Cargo.toml"),
        "[package]\nname = \"stand-in\"\n",
    )
    .expect("the fake crate manifest must be writable");
    // What:     return the owned root and the program path together.
    // Why:      the caller keeps the root alive while the child runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, mvm };
    // ```
    return FakeCheckout {
        root,
        mvm,
    };
}

/// Find Node on this test process's PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeOnPath(): string { ... }
/// ```
fn node_on_path() -> PathBuf {
    // What:     read this test process's PATH value.
    // Why:      Cargo and nextest were started with the repository's Node on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = process.env.PATH ?? '';
    // ```
    let path: std::ffi::OsString =
        std::env::var_os("PATH").expect("this test needs PATH to find Node");
    // What:     split PATH into borrowed folder paths.
    // Why:      each folder may hold a `node` executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = path.split(delimiter);
    // ```
    for folder in std::env::split_paths(path.as_os_str()) {
        // What:     the candidate path of `node` in this folder.
        // Why:      the first executable candidate is the Node this test would run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(folder, 'node');
        // ```
        let candidate: PathBuf = folder.join("node");
        // What:     check that the candidate is an executable regular file.
        // Why:      a directory or non-executable file named node is not a program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isFile(candidate) && (statSync(candidate).mode & 0o111) !== 0) return candidate;
        // ```
        if let Ok(metadata) = fs::metadata(candidate.as_path()) {
            // `metadata.is_file()` tells a regular file from a folder.
            if metadata.is_file() && ((metadata.permissions().mode() & 0o111) != 0) {
                // What:     this candidate is the first usable Node on PATH.
                // Why:      the test hands it to the child's one-entry PATH.
                return candidate;
            }
        }
    }
    // What:     `panic!` stops the test when no Node was found.
    // Why:      every test that hands over needs some Node on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error('no executable node on PATH');
    // ```
    panic!("no executable node on PATH");
}

/// Create a one-entry folder holding a symlink named `node` to the given Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeBinFolder(node: string, root: string): string { ... }
/// ```
fn node_bin_folder(
    node: &Path,
    root: &Path,
) -> PathBuf {
    // What:     the folder that becomes the child's whole PATH.
    // Why:      it holds one `node` symlink and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(root, 'node-bin');
    // ```
    let folder: PathBuf = root.join("node-bin");
    fs::create_dir_all(folder.as_path()).expect("the node folder must be creatable");
    // What:     join the folder with the name `node`.
    // Why:      the wrapper looks for exactly this program name on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = join(folder, 'node');
    // ```
    let link: PathBuf = folder.join("node");
    symlink(node, link.as_path()).expect("the node symlink must be creatable");
    // What:     return the folder as the PATH value for the child.
    // Why:      the child inherits a PATH that finds only this Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder;
    // ```
    return folder;
}

/// Format bytes as lowercase hexadecimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexOf(bytes: Buffer): string { return bytes.toString('hex'); }
/// ```
fn hex_of(bytes: &[u8]) -> String {
    // What:     the writable text buffer collecting two hex digits per byte.
    // Why:      the stand-in prints the same lowercase hex through Node's Buffer.toString('hex').
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What:     visit each byte in order.
    // Why:      one byte becomes the two characters the stand-in's hex uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of bytes) text += byte.toString(16).padStart(2, '0');
    // ```
    for byte in bytes {
        // What:     `{:02x}` writes the byte in lowercase hex padded to two digits.
        // Why:      Node's `toString('hex')` uses the same spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += byte.toString(16).padStart(2, '0');
        // ```
        text.push_str(format!("{byte:02x}").as_str());
    }
    // What:     return the collected hexadecimal text.
    // Why:      tests compare it with the stand-in's reported line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// Read the value after a named `key=` line in the stand-in's report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportValue(report: string, key: string): string { ... }
/// ```
fn report_value(
    report: &str,
    key: &str,
) -> String {
    // What:     the prefix that names this report line.
    // Why:      only the line carrying this key is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${key}=`;
    // ```
    let prefix: String = format!("{key}=");
    // What:     find the first line that starts with the prefix.
    // Why:      the stand-in writes each named value on one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = report.split('\n').find(line => line.startsWith(prefix));
    // ```
    for line in report.lines() {
        if let Some(value) = line.strip_prefix(prefix.as_str()) {
            // `value` is this line's text after `key=`.
            return value.to_owned();
        }
    }
    // What:     panic when the report lacks the asked line.
    // Why:      a missing line means the stand-in did not receive what the test asks about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`no ${key}= line in report`);
    // ```
    panic!("no {key}= line in the stand-in report:\n{report}");
}

/// Check that a refusal printed one message,
/// named its missing piece and wrote no standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectOneRefusal(output: Output, pieces: string[]): void { ... }
/// ```
fn expect_one_refusal(
    output: &Output,
    pieces: &[&str],
) {
    // What:     the exit status, absent when a signal ended the child.
    // Why:      a refusal is a normal exit with status 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.status !== 1) throw new Error(`expected status 1, got ${output.status}`);
    // ```
    assert_eq!(
        output.status.code(),
        Some(REFUSAL_STATUS),
        "a refusal must end with status {REFUSAL_STATUS}"
    );
    // What:     standard output must hold no byte.
    // Why:      the wrapper prints nothing of its own before a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.stdout.length !== 0) throw new Error('refusal wrote stdout');
    // ```
    assert!(
        output.stdout.is_empty(),
        "a refusal must write no standard output: {:?}",
        String::from_utf8_lossy(output.stdout.as_slice())
    );
    // What:     decode standard error as lossy text for message checks.
    // Why:      the refusal message is UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = output.stderr.toString('utf8');
    // ```
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    // What:     strip the one trailing newline `eprintln!` writes.
    // Why:      the message itself must be one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = said.trimEnd();
    // ```
    let line: &str = said.trim_end_matches('\n');
    assert!(
        !line.contains('\n'),
        "a refusal must be one message, got: {said:?}"
    );
    // What:     each expected piece must appear in the one message.
    // Why:      the reader is told what was looked for, where, and what to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const piece of pieces) expect(said).toContain(piece);
    // ```
    for piece in pieces {
        assert!(
            line.contains(piece),
            "the refusal {line:?} must name {piece:?}"
        );
    }
}

/// Parse a `pid=` line's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportPid(report: string): number { return Number(reportValue(report, 'pid')); }
/// ```
fn report_pid(report: &str) -> u32 {
    // What:     read and parse the process number the stand-in printed.
    // Why:      comparing it with the child's number proves `exec` kept the same process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(reportValue(report, 'pid'));
    // ```
    return report_value(report, "pid")
        .parse::<u32>()
        .expect("the stand-in's pid line must be a number");
}

/// All hand-over properties pass through one real invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands every argument, stream, folder, variable and status over unchanged', () => { ... });
/// ```
#[test]
fn hands_arguments_streams_folder_environment_and_status_over() {
    // What:     create the disposable checkout.
    // Why:      the built `mvm` copy runs against this checkout's stand-in `cli.ts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = fakeCheckout('hand-over-');
    // ```
    let checkout: FakeCheckout = fake_checkout("hand-over-");
    // What:     locate this machine's Node so a one-entry PATH can point at it.
    // Why:      the wrapper resolves `node` on PATH exactly as today's shim does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const node = nodeOnPath();
    // ```
    let node: PathBuf = node_on_path();
    // What:     the folder holding the only PATH entry.
    // Why:      the stand-in can print the exact PATH to check environment preservation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binaryFolder = nodeBinFolder(node, checkout.root.path());
    // ```
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), checkout.root.path());
    // What:     the working folder the child must inherit.
    // Why:      the stand-in prints `process.cwd()` for the test to compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingFolder = join(checkout.root.path(), 'work', 'sub');
    // ```
    let working_folder: PathBuf = checkout.root.path().join("work/sub");
    fs::create_dir_all(working_folder.as_path()).expect("the working folder must be creatable");
    // What:     a copy of the working folder's canonical path.
    // Why:      `process.cwd()` reports the resolved physical path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedCwd = realpathSync(workingFolder);
    // ```
    let expected_cwd: PathBuf =
        fs::canonicalize(working_folder.as_path()).expect("the working folder must be resolvable");
    // What:     the long argument's bytes.
    // Why:      a long word must arrive whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longArgument = Buffer.alloc(LONG_ARGUMENT_BYTES, 0x6c);
    // ```
    let long_argument: Vec<u8> = vec![b'l'; LONG_ARGUMENT_BYTES];
    // What:     every argument the stand-in must see, in order.
    // Why:      empty, non-UTF-8, long and option-like words all test the pass-through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsList = ['', 'plain', '--dash', 'foo\xff\xfe', longArgument];
    // ```
    let arguments: Vec<std::ffi::OsString> = vec![
        // What:     the empty word.
        // Why:      an empty argument must not disappear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ''
        // ```
        std::ffi::OsString::from(""),
        // A plain word checks order and spelling.
        std::ffi::OsString::from("plain"),
        // An option-like word must not be consumed by the wrapper.
        std::ffi::OsString::from("--dash"),
        // Bytes outside UTF-8 must survive unchanged.
        std::ffi::OsString::from_vec(NON_UTF8_ARGUMENT.to_vec()),
        // The very long word must arrive whole.
        std::ffi::OsString::from_vec(long_argument.clone()),
    ];
    // What:     build the child command with its chosen environment and streams.
    // Why:      the wrapper must pass all of these through without seeing its own changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnSync(checkout.mvm, argumentsList, { ... });
    // ```
    let mut command = Command::new(checkout.mvm.as_path());
    // What:     pass every argument through the command builder.
    // Why:      the wrapper receives them as `OsString`s, non-UTF-8 included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(argumentsList);
    // ```
    command.args(arguments.as_slice());
    // What:     set the child's working folder.
    // Why:      the stand-in's reported cwd proves it was inherited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.cwd(workingFolder);
    // ```
    command.current_dir(working_folder.as_path());
    // What:     clear inherited variables before setting the test's own.
    // Why:      the stand-in then reports exactly what the wrapper passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.envClear();
    // ```
    command.env_clear();
    // What:     set the one-entry PATH.
    // Why:      the wrapper finds Node there, and the stand-in prints the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env('PATH', binaryFolder);
    // ```
    command.env("PATH", binary_folder.as_os_str());
    // The stand-in's mode is report.
    command.env("MVM_FIXTURE_MODE", "report");
    // The selected marker variable proves environment pass-through.
    command.env("MVM_FIXTURE_MARKER", "marker-value");
    // Ask the stand-in to report the PATH it received.
    command.env("MVM_CAPTURE_PATH", "1");
    // Ask the stand-in to write these exact bytes to stderr.
    command.env(
        "MVM_FIXTURE_STDERR_HEX",
        hex_of(STANDARD_ERROR_BYTES).as_str(),
    );
    // Ask the stand-in to exit with the chosen status.
    command.env(
        "MVM_FIXTURE_EXIT_CODE",
        FIXTURE_EXIT_STATUS.to_string().as_str(),
    );
    // Wire standard input, output and error to pipes the test reads and writes.
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What:     start the copied `mvm` and take handles to its streams.
    // Why:      a child is needed to write stdin and read the result after it exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(checkout.mvm, argumentsList, { ... });
    // ```
    let mut child = command.spawn().expect("the copied mvm must start");
    // What:     remember the child's own process number before waiting.
    // Why:      `exec` keeps this number, and the stand-in prints it to prove that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedPid = child.pid;
    // ```
    let started_pid: u32 = child.id();
    // What:     write the chosen bytes to the child's standard input.
    // Why:      the stand-in reads them back for comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.write(STANDARD_INPUT_BYTES);
    // ```
    let mut stdin = child.stdin.take().expect("the child's stdin must be piped");
    stdin
        .write_all(STANDARD_INPUT_BYTES)
        .expect("standard input must be writable");
    // What:     close standard input after writing.
    // Why:      the stand-in reads until end of file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.end();
    // ```
    drop(stdin);
    // What:     wait for the child and collect both outputs and its status.
    // Why:      every field is checked after the hand-over ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = child.waitWithOutput();
    // ```
    let output: Output = child
        .wait_with_output()
        .expect("the child must finish and its streams must be readable");
    // What:     the stand-in's own exit status must reach the caller.
    // Why:      the wrapper exits with exactly the handed-over program's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(FIXTURE_EXIT_STATUS);
    // ```
    assert_eq!(
        output.status.code(),
        Some(FIXTURE_EXIT_STATUS),
        "the caller must see the handed-over program's exit status"
    );
    // What:     standard error bytes must match exactly.
    // Why:      no byte may be added, lost or reordered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.stderr).toEqual(STANDARD_ERROR_BYTES);
    // ```
    assert_eq!(
        output.stderr.as_slice(),
        STANDARD_ERROR_BYTES,
        "standard error must arrive byte for byte"
    );
    // What:     decode the stand-in's report lines for assertions.
    // Why:      the report holds every observed value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = output.stdout.toString('utf8');
    // ```
    let report: String =
        String::from_utf8(output.stdout).expect("the stand-in's report must be UTF-8 text");
    // What:     check each reported argument in order.
    // Why:      count and order matter as much as bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reportedArgs).toEqual(argumentsList.map(hexOf));
    // ```
    let expected_arguments: Vec<String> = arguments
        .iter()
        .map(|argument| return hex_of(argument.as_encoded_bytes()))
        .collect();
    let reported_arguments: Vec<String> = report
        .lines()
        .filter_map(|line| return line.strip_prefix("arg="))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        reported_arguments, expected_arguments,
        "arguments must arrive in order and byte for byte"
    );
    // What:     standard input's bytes must have arrived unchanged.
    // Why:      the hand-over must not buffer, translate or drop input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reportValue(report, 'stdin')).toBe(hexOf(STANDARD_INPUT_BYTES));
    // ```
    assert_eq!(
        report_value(report.as_str(), "stdin"),
        hex_of(STANDARD_INPUT_BYTES),
        "standard input must arrive byte for byte"
    );
    // What:     the working folder must be the one the caller chose.
    // Why:      the wrapper must not change folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(realpathSync(reportValue(report, 'cwd'))).toBe(expectedCwd);
    // ```
    let reported_cwd: PathBuf = PathBuf::from(report_value(report.as_str(), "cwd"));
    assert_eq!(
        fs::canonicalize(reported_cwd.as_path()).expect("the reported folder must be resolvable"),
        expected_cwd,
        "the working folder must be inherited unchanged"
    );
    // What:     the selected environment variable must have arrived.
    // Why:      environment passes through unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reportValue(report, 'marker')).toBe('marker-value');
    // ```
    assert_eq!(
        report_value(report.as_str(), "marker"),
        "marker-value",
        "environment variables must be inherited unchanged"
    );
    // What:     PATH must be the exact value the caller set, with nothing added.
    // Why:      a test that names no host tool must still find none in the handed-over program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reportValue(report, 'path')).toBe(binaryFolder);
    // ```
    assert_eq!(
        report_value(report.as_str(), "path"),
        binary_folder.to_string_lossy(),
        "PATH must arrive unchanged"
    );
    // What:     the stand-in's process number must equal the child's own.
    // Why:      `exec` replaces the process instead of starting a second one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reportPid(report)).toBe(startedPid);
    // ```
    assert_eq!(
        report_pid(report.as_str()),
        started_pid,
        "exec must replace the process, keeping its process number"
    );
}

/// One Ctrl-C reaches the handed-over program once and its status passes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('delivers one SIGINT to the handed-over program once', () => { ... });
/// ```
#[test]
fn delivers_one_sigint_to_the_handed_over_program_once() {
    // What:     create a fake checkout whose stand-in waits for SIGINT.
    // Why:      the log records how many signal handler calls one signal produced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = fakeCheckout('hand-over-signal-');
    // ```
    let checkout: FakeCheckout = fake_checkout("hand-over-signal-");
    // What:     locate Node for the one-entry PATH.
    // Why:      the wrapper finds Node there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const node = nodeOnPath();
    // ```
    let node: PathBuf = node_on_path();
    // What:     the folder holding the only PATH entry.
    // Why:      the child needs Node to run the stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binaryFolder = nodeBinFolder(node, checkout.root.path());
    // ```
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), checkout.root.path());
    // What:     the file where the stand-in logs its start and signal handler calls.
    // Why:      the test reads it after the child exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = join(checkout.root.path(), 'signals.log');
    // ```
    let log_path: PathBuf = checkout.root.path().join("signals.log");
    // What:     build the signal-mode child with its log path and piped output.
    // Why:      the test must read "ready" before it can signal safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(checkout.mvm, [], { env: { PATH: binaryFolder, MVM_FIXTURE_MODE: 'signal', MVM_FIXTURE_LOG: logPath }, stdio: ['ignore', 'pipe', 'ignore'] });
    // ```
    let mut child = Command::new(checkout.mvm.as_path())
        // What: pass a call the wrapper hands over, so today's program is reached.
        // Why:  a call with no command is now refused by the wrapper itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .args(['--backend', 'libvirt', 'list'])
        // ```
        .args(["--backend", "libvirt", "list"])
        .current_dir(checkout.root.path())
        .env_clear()
        .env("PATH", binary_folder.as_os_str())
        .env("MVM_FIXTURE_MODE", "signal")
        .env("MVM_FIXTURE_LOG", log_path.as_os_str())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the copied mvm must start");
    // What:     the process number the operating system gave the child.
    // Why:      SIGINT is sent to this very process, which `exec` turned into Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const childPid = child.pid;
    // ```
    let child_pid: u32 = child.id();
    // What:     take the stdout pipe to read the ready line.
    // Why:      signaling before the handler is installed would reach Node's default action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = child.stdout;
    // ```
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be piped");
    // What:     wrap stdout in a buffered reader.
    // Why:      `read_line` waits for the newline the stand-in writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = createInterface({ input: stdout });
    // ```
    let mut reader = BufReader::new(stdout);
    // What:     hold the ready line the stand-in writes.
    // Why:      its process number also proves the stand-in is the child itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ready = '';
    // ```
    let mut ready: String = String::new();
    reader
        .read_line(&mut ready)
        .expect("the ready line must be readable");
    // What:     split "ready <pid>" into the word and number.
    // Why:      the number must equal the child's own process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [word, pidText] = ready.trim().split(' ');
    // ```
    let words: Vec<&str> = ready.split_whitespace().collect();
    assert_eq!(
        words.first().copied(),
        Some("ready"),
        "the child must be ready"
    );
    // What:     the process number the stand-in reported.
    // Why:      equality with `child_pid` shows `exec` kept the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readyPid = Number(pidText);
    // ```
    let ready_pid: u32 = words
        .get(1)
        .expect("the ready line must carry the child's process number")
        .parse()
        .expect("the ready line's process number must be a number");
    assert_eq!(
        ready_pid, child_pid,
        "the handed-over program must keep the child's process number"
    );
    // What:     send SIGINT to the child's process number.
    // Why:      one signal must reach the handed-over program once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(childPid, 'SIGINT');
    // ```
    let child_signal: i32 =
        i32::try_from(child_pid).expect("the process number must fit a C integer");
    // SAFETY: `child_signal` is the number returned by this test's own `spawn` call, and `kill` only sends a signal.
    let sent: i32 = unsafe { libc::kill(child_signal, libc::SIGINT) };
    assert_eq!(sent, 0, "sending SIGINT to the child must succeed");
    // What:     wait for the child to end and collect its status.
    // Why:      the signal handler exits zero after its short wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await child.wait();
    // ```
    let status = child.wait().expect("the child must be waited for");
    assert_eq!(
        status.code(),
        Some(0),
        "the signal handler's exit status must reach the caller"
    );
    // What:     wait for the handler's log line to appear, with a deadline.
    // Why:      the file write follows the signal by a moment on a busy machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (Date.now() < deadline) { text = readFileSync(logPath, 'utf8'); if (text.includes('signal 1')) break; }
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(SIGNAL_WAIT_SECONDS);
    // What:     hold the log text read so far.
    // Why:      assertions read it after the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What:     poll until the log holds the first signal line or the deadline passes.
    // Why:      the child may still be flushing its file when `wait` returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (Date.now() < deadline) { ... }
    // ```
    while Instant::now() < deadline {
        text = fs::read_to_string(log_path.as_path()).unwrap_or_default();
        if text.contains("signal 1") {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        text, "started\nsignal 1\n",
        "one SIGINT must reach the handed-over program exactly once"
    );
}

/// A missing checkout program is refused in one message naming what,
/// where and the fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses when the checkout has no package/mvm/cli/src/cli.ts', () => { ... });
/// ```
#[test]
fn refuses_when_the_checkout_holds_no_typescript_program() {
    // What:     create a temporary root with no TypeScript file anywhere above the binary.
    // Why:      the wrapper must say what it looked for and where.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(CARGO_TARGET_TMPDIR, 'hand-over-missing-program-'));
    // ```
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR"))
        .expect("Cargo's test temporary folder must be creatable");
    // `Builder::tempdir_in` makes the disposable root.
    let root: TempDir = Builder::new()
        .prefix("hand-over-missing-program-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the missing-program folder must be creatable");
    // What:     the target/debug folder inside the fake checkout.
    // Why:      copying mvm here gives it a checkout-shaped ancestor path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(root.path(), 'package/mvm/cli-rust/target/debug');
    // ```
    let folder: PathBuf = root.path().join("package/mvm/cli-rust/target/debug");
    fs::create_dir_all(folder.as_path()).expect("the fake target folder must be creatable");
    // What:     the copied program's path.
    // Why:      the test runs this copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mvm = join(folder, 'mvm');
    // ```
    let mvm: PathBuf = folder.join("mvm");
    fs::copy(BIN, mvm.as_path()).expect("the built mvm must be copyable");
    fs::set_permissions(mvm.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the copied mvm must be made executable");
    // What:     write this crate's manifest at the fake checkout root.
    // Why:      the wrapper stops at this checkout instead of walking up into the real repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root.path(), 'package/mvm/cli-rust/Cargo.toml'), '');
    // ```
    fs::write(
        root.path().join("package/mvm/cli-rust/Cargo.toml"),
        "[package]\nname = \"stand-in\"\n",
    )
    .expect("the fake crate manifest must be writable");
    // What:     locate Node so only the TypeScript file is missing.
    // Why:      the refusal must be about the program, not Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const node = nodeOnPath();
    // ```
    let node: PathBuf = node_on_path();
    // What:     the one-entry PATH folder.
    // Why:      Node is available so only the script lookup can fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binaryFolder = nodeBinFolder(node, root.path());
    // ```
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), root.path());
    // What:     run the copy with a PATH that holds Node.
    // Why:      the only missing piece is the TypeScript file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(mvm, [], { env: { PATH: binaryFolder } });
    // ```
    let output: Output = Command::new(mvm.as_path())
        // What: pass a call the wrapper hands over, so today's program is reached.
        // Why:  a call with no command is now refused by the wrapper itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .args(['--backend', 'libvirt', 'list'])
        // ```
        .args(["--backend", "libvirt", "list"])
        .current_dir(root.path())
        .env_clear()
        .env("PATH", binary_folder.as_os_str())
        .output()
        .expect("the copied mvm must start and finish");
    // What:     the expected executable path in the message.
    // Why:      the message names where it searched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = mvm;
    // ```
    let executable: String = mvm.to_string_lossy().into_owned();
    expect_one_refusal(
        &output,
        &[
            "package/mvm/cli/src/cli.ts",
            executable.as_str(),
            "pants --no-pantsd export-codegen //package/mvm/cli-rust:build",
        ],
    );
}

/// A missing Node is refused in one message naming `PATH`,
/// the parent check and the fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses when PATH has no node and the parent is not Node', () => { ... });
/// ```
#[test]
fn refuses_when_path_holds_no_node_and_the_parent_is_not_node() {
    // What:     create a fake checkout holding the TypeScript stand-in.
    // Why:      the script lookup succeeds, leaving Node as the only missing piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = fakeCheckout('hand-over-missing-node-');
    // ```
    let checkout: FakeCheckout = fake_checkout("hand-over-missing-node-");
    // What:     an empty folder used as the whole PATH.
    // Why:      no executable named node exists in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptyBin = join(checkout.root.path(), 'empty-bin');
    // ```
    let empty_bin: PathBuf = checkout.root.path().join("empty-bin");
    fs::create_dir_all(empty_bin.as_path()).expect("the empty PATH folder must be creatable");
    // What:     run the copied mvm with that empty PATH.
    // Why:      this test binary is not named node, so the parent fallback must fail too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(checkout.mvm, [], { env: { PATH: emptyBin, MVM_FIXTURE_MODE: 'report' } });
    // ```
    let output: Output = Command::new(checkout.mvm.as_path())
        // What: pass a call the wrapper hands over, so the Node refusal is reached.
        // Why:  a call with no command is now refused by the wrapper itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .args(['--backend', 'libvirt', 'list'])
        // ```
        .args(["--backend", "libvirt", "list"])
        .current_dir(checkout.root.path())
        .env_clear()
        .env("PATH", empty_bin.as_os_str())
        .env("MVM_FIXTURE_MODE", "report")
        .output()
        .expect("the copied mvm must start and finish");
    // What:     the empty folder's path in the refusal message.
    // Why:      the reader sees where the search looked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptyText = emptyBin;
    // ```
    let empty_text: String = empty_bin.to_string_lossy().into_owned();
    expect_one_refusal(
        &output,
        &[
            "`node` on PATH",
            empty_text.as_str(),
            "not Node",
            "put `node` on PATH",
        ],
    );
}

/// When PATH holds no node the wrapper uses the Node that started it,
/// without changing PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('falls back to the parent Node while PATH stays empty', () => { ... });
/// ```
#[test]
fn uses_the_parent_node_when_path_holds_no_node() {
    // What:     create a fake checkout for the report mode.
    // Why:      the reported marker shows the stand-in ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = fakeCheckout('hand-over-parent-node-');
    // ```
    let checkout: FakeCheckout = fake_checkout("hand-over-parent-node-");
    // What:     locate Node so the test can start the parent process itself.
    // Why:      the parent of the wrapper must be a real Node named node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const node = nodeOnPath();
    // ```
    let node: PathBuf = node_on_path();
    // What:     the Node script that starts the wrapper with an empty PATH.
    // Why:      its own executable becomes the wrapper's parent Node fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = "const { spawnSync } = require('node:child_process'); ...";
    // ```
    let script: &str = r#"
const { spawnSync } = require('node:child_process');
const program = process.argv[1];
const result = spawnSync(program, ["--backend", "libvirt", "list"], {
  cwd: process.argv[2],
  env: { PATH: '', MVM_FIXTURE_MODE: 'report', MVM_FIXTURE_MARKER: 'from-parent-node' },
  stdio: ['ignore', 'pipe', 'pipe'],
  encoding: 'utf8',
});
process.stdout.write(result.stdout || '');
process.stderr.write(result.stderr || '');
process.exit(result.status ?? 1);
"#;
    // What:     run Node with the wrapper path as its first positional argument.
    // Why:      that Node process is the one whose executable the fallback finds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(node, ['-e', script, checkout.mvm], { encoding: 'utf8' });
    // ```
    let output: Output = Command::new(node.as_os_str())
        .arg("-e")
        .arg(script)
        .arg(checkout.mvm.as_os_str())
        .arg(checkout.root.path().as_os_str())
        .output()
        .expect("Node must start and finish");
    // What:     the Node-script process's exit status.
    // Why:      it forwards the wrapper's status, which forwards the stand-in's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(0);
    // ```
    assert_eq!(
        output.status.code(),
        Some(0),
        "the fallback hand-over must succeed: stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What:     decode the stand-in report Node forwarded.
    // Why:      the marker and empty PATH prove the fallback ran without altering PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = output.stdout.toString('utf8');
    // ```
    let report: String =
        String::from_utf8(output.stdout).expect("the stand-in report must be UTF-8 text");
    assert_eq!(
        report_value(report.as_str(), "marker"),
        "from-parent-node",
        "the stand-in must run through the parent Node"
    );
    assert_eq!(
        report_value(report.as_str(), "path"),
        "",
        "the fallback must not change PATH for the handed-over program"
    );
}

/// The status today's `mvm run-commit` answers when no machine could be rented.
/// What:
///     `120` is the exit status the TypeScript program gives when it gives up
///     because no machine could be had,
/// before the command started.
///     Its siblings are `121` for a gone machine and `125` for a guest setup failure.
/// Why:
///     The wrapper test hands this status to the stand-in so the caller can see
///     it arrive unchanged through the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_MACHINE_EXIT_STATUS = 120;
/// ```
const NO_MACHINE_EXIT_STATUS: i32 = 120;

/// `mvm --backend beam run-commit` hands the no-machine status over unchanged.
/// What:
///     Spawns the copied `mvm` with a `run-commit` command line whose stand-in exits with `120`,
/// and checks the caller receives `120`.
/// Why:
///     The wrapper's promise for `run-commit` is that a status from today's program reaches the caller unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands a run-commit no-machine status over unchanged', () => { ... });
/// ```
#[test]
fn hands_a_run_commit_no_machine_status_over() {
    // What:     a disposable checkout holding the copied `mvm` and the stand-in.
    // Why:      the copied program finds the stand-in `cli.ts` by walking up from itself.
    let checkout: FakeCheckout = fake_checkout("run-commit-status-");
    // What:     this machine's Node executable.
    // Why:      the wrapper needs `node` on PATH and the test builds a one-entry PATH.
    let node: PathBuf = node_on_path();
    // What:     the folder that becomes the child's whole PATH.
    // Why:      it holds one `node` symlink and nothing else.
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), checkout.root.path());
    // What:     the child command for the copied program.
    // Why:      `Command` lets the test choose arguments, environment and streams.
    let mut command = Command::new(checkout.mvm.as_path());
    // What:     the words a caller types for a `run-commit` on Beam.
    // Why:      the wrapper must parse this call and hand it over without an answer of its own.
    command.args(["--backend", "beam", "run-commit", "--", "true"]);
    command.current_dir(checkout.root.path());
    // What:     drop every inherited variable.
    // Why:      the stand-in then sees exactly the test's variables.
    command.env_clear();
    // What:     point the child's PATH at the one-entry Node folder.
    // Why:      the wrapper resolves `node` on PATH exactly as the shell shim does.
    command.env("PATH", binary_folder.as_os_str());
    // What:     ask the stand-in to exit with the no-machine status.
    // Why:      only the stand-in's own status can put 120 on the caller's status.
    command.env(
        "MVM_FIXTURE_EXIT_CODE",
        NO_MACHINE_EXIT_STATUS.to_string().as_str(),
    );
    // What:     run the child to the end and collect its output and status.
    // Why:      `output` closes standard input and captures both streams.
    let output: Output = command
        .output()
        .expect("the copied mvm must start and finish");
    // What:     the status the caller receives.
    // Why:      it must be exactly the status today's program exited with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(NO_MACHINE_EXIT_STATUS);
    // ```
    assert_eq!(
        output.status.code(),
        Some(NO_MACHINE_EXIT_STATUS),
        "the caller must see the handed-over run-commit status: stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// The hand-over runs the TypeScript program of the checkout the caller stands in,
/// not the one that built the executable.
///
/// In TS you'd write (pseudocode):
/// 
#[test]
fn hands_over_to_the_typescript_program_of_the_callers_checkout() {
    let built: FakeCheckout = fake_checkout("hand-over-built-checkout-");
    let caller_root: TempDir = Builder::new()
        .prefix("hand-over-caller-checkout-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the caller checkout folder must be creatable");
    fs::create_dir_all(caller_root.path().join("package/mvm/cli-rust"))
        .expect("the fake crate folder must be creatable");
    fs::write(
        caller_root.path().join("package/mvm/cli-rust/Cargo.toml"),
        "[package]\nname = \"stand-in\"\n",
    )
    .expect("the fake crate manifest must be writable");
    let script_folder: PathBuf = caller_root.path().join("package/mvm/cli/src");
    fs::create_dir_all(script_folder.as_path()).expect("the fake script folder must be creatable");
    fs::write(
        script_folder.join("cli.ts"),
        "process.stdout.write('caller-checkout\\n');\n",
    )
    .expect("the caller stand-in must be writable");
    let node: PathBuf = node_on_path();
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), built.root.path());
    let output: Output = Command::new(built.mvm.as_path())
        .args(["--backend", "libvirt", "list"])
        .current_dir(caller_root.path())
        .env_clear()
        .env("PATH", binary_folder.as_os_str())
        .output()
        .expect("the copied mvm must start and finish");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).trim(),
        "caller-checkout",
        "the caller checkout's program must run"
    );
}

/// From `/`,
/// the hand-over runs the TypeScript program of the checkout
/// whose `.cache/mvm-bin` link started this program.
#[test]
fn hands_over_to_the_main_checkout_whose_cache_link_started_it() {
    // The installed program, outside every checkout.
    let installed_root: TempDir = Builder::new()
        .prefix("hand-over-installed-program-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the installed program folder must be creatable");
    let program_folder: PathBuf = installed_root.path().join("program/deadbeef");
    fs::create_dir_all(program_folder.as_path()).expect("the program folder must be creatable");
    let program: PathBuf = program_folder.join("mvm");
    fs::copy(BIN, program.as_path()).expect("the built mvm must be copyable");
    fs::set_permissions(program.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the copied mvm must be made executable");
    // The main checkout holding the `.cache/mvm-bin/mvm` link to it.
    let main_root: TempDir = Builder::new()
        .prefix("hand-over-main-checkout-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the main checkout folder must be creatable");
    fs::create_dir_all(main_root.path().join("package/mvm/cli-rust"))
        .expect("the fake crate folder must be creatable");
    fs::write(
        main_root.path().join("package/mvm/cli-rust/Cargo.toml"),
        "[package]\nname = \"stand-in\"\n",
    )
    .expect("the fake crate manifest must be writable");
    let script_folder: PathBuf = main_root.path().join("package/mvm/cli/src");
    fs::create_dir_all(script_folder.as_path()).expect("the fake script folder must be creatable");
    fs::write(
        script_folder.join("cli.ts"),
        "process.stdout.write('main-checkout\\n');\n",
    )
    .expect("the main stand-in must be writable");
    let link_folder: PathBuf = main_root.path().join(".cache/mvm-bin");
    fs::create_dir_all(link_folder.as_path()).expect("the link folder must be creatable");
    let link: PathBuf = link_folder.join("mvm");
    symlink(program.as_path(), link.as_path()).expect("the cache link must be creatable");
    let node: PathBuf = node_on_path();
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), main_root.path());
    let output: Output = Command::new(link.as_path())
        .args(["--backend", "libvirt", "list"])
        .current_dir("/")
        .env_clear()
        .env("PATH", binary_folder.as_os_str())
        .output()
        .expect("the linked mvm must start and finish");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).trim(),
        "main-checkout",
        "the main checkout's program must run"
    );
}

/// From `/`,
/// started by path with no link,
/// the hand-over runs the
/// TypeScript program of the checkout this executable was built in.
#[test]
fn hands_over_to_the_checkout_it_was_built_in_from_outside_any_checkout() {
    let installed_root: TempDir = Builder::new()
        .prefix("hand-over-built-in-program-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the installed program folder must be creatable");
    let program: PathBuf = installed_root.path().join("mvm");
    fs::copy(BIN, program.as_path()).expect("the built mvm must be copyable");
    fs::set_permissions(program.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the copied mvm must be made executable");
    let node: PathBuf = node_on_path();
    let binary_folder: PathBuf = node_bin_folder(node.as_path(), installed_root.path());
    let output: Output = Command::new(program.as_path())
        .args(["scan-a-branch", "--bogus"])
        .current_dir("/")
        .env("PATH", binary_folder.as_os_str())
        .output()
        .expect("the copied mvm must start and finish");
    assert_eq!(
        output.status.code(),
        Some(2),
        "the real TypeScript program must refuse the call: stdout={:?} stderr={:?}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        said.contains("mvm: Unknown option '--bogus'"),
        "the real TypeScript program's refusal must print: {said}"
    );
}

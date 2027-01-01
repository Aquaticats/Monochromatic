//! What:
//! Process-level tests of the output cap:
//! the same built `search-shadow` binary started through a symlink named `rg`,
//! with a stand-in "real" tool on `PATH` that prints a chosen number of bytes,
//! so the byte boundary,
//! the terminal exception,
//! the exit codes and the two ways an output can be lost are shown on real processes.
//! Why:
//! The unit tests prove the copy and the stop.
//! Only a real run shows that the shim reaches the cap at all,
//! that the caller's status is the one a script would see,
//! and that a terminal is never touched.
//! Every fixture here has its own `PATH` made of two temporary directories,
//! so nothing of this machine's shadows or tools takes part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-output-cap.integration.test.ts
//! const result = spawnSync(path.join(shadowDirectory, 'rg'), ['X', '.'], { env: { PATH } });
//! expect(result.status).toBe(124);
//! ```

use monochromatic_empty_home as _;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// Imports the file-system module (write scripts,
/// make links).
use std::fs;

/// Imports the owned operating-system text type,
/// the shape of an argument a process is started with.
use std::ffi::OsString;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Command` (start a program),
/// `Output` (its collected result) and `Stdio` (what its standard streams are attached to).
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Imports the cap,
/// the status a capped run ends with and the status of a run whose output could not be delivered,
/// so the tests name the shipped figures instead of a literal.
use search_shadow::constants::{
    CAPPED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
    OUTPUT_FAILED_EXIT_CODE,
};

/// Imports the two names a line gives a stream's cap,
/// so a case that says which stream passed the cap spells the tokens the way the crate does.
use search_shadow::output_cap::{
    OUTPUT_CAP_TOKEN,
    STANDARD_ERROR_CAP_TOKEN,
};

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` pastes in at compile time the path of the
/// freshly built binary.
/// Why:
/// The tests must run the real binary and not a stand-in for the shadow itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `fn write_script(directory: &Path, name: &str, body: &str)` writes an executable shell script into `directory`.
/// Why:
/// The stand-in real tool is a script whose body decides how many bytes it prints and how it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(directory: string, name: string, body: string): void
/// ```
fn write_script(
    directory: &Path,
    name: &str,
    body: &str,
) {
    // What:     A child process writes the program file: a write descriptor this process held would be inherited by a
    // child of another test thread, and the start would be refused with `ETXTBSY` (issue 6527).
    // Why:      These tests run as threads of one binary, so any process may fork at any moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeProgram(join(directory, name), bytes('#!/bin/sh\n' + body + '\n'));
    // ```
    crate::through_a_child_process::write_program(
        directory.join(name).as_path(),
        format!("#!/bin/sh\n{body}\n").as_bytes(),
    );
}

/// What:
/// `fn make_world() -> (tempfile::TempDir, String)` builds the two `PATH` directories:
/// one holding the `rg` shadow link and one holding the stand-in real tool.
/// It answers the temporary directory,
/// which the caller keeps alive so it is not deleted early,
/// and the `PATH` text.
/// Why:
/// Every case starts from the same arrangement,
/// and a fixture of its own is what keeps this machine's shadows out of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): { root: string; path: string }
/// ```
fn make_world() -> (tempfile::TempDir, String) {
    // What:     `tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))` makes a directory under the build directory, which
    // is the only place this repository lets a test write scratch.
    // Why:      A fixture under `/tmp` could sit on a tmpfs the test itself fills.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(process.env.CARGO_TARGET_TMPDIR));
    // ```
    let root: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory: PathBuf = root.path().join("shadow");
    let real_directory: PathBuf = root.path().join("real");
    fs::create_dir(&shadow_directory).expect("make the shadow directory");
    fs::create_dir(&real_directory).expect("make the real directory");
    for name in ["rg", "grep", "find", "ncdu"] {
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    // What:     The stand-in real tool prints its arguments, which is enough to show that a run under the cap reached
    // it and what it was given.
    // Why:      Each case that measures the cap overwrites this file with its own body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'rg', "printf 'REAL %s\\n' \"$*\"");
    // ```
    write_script(&real_directory, "rg", "printf 'REAL %s\\n' \"$*\"");
    write_script(&real_directory, "find", "printf 'REAL find %s\\n' \"$*\"");
    // What:     `format!("{}:{}:/usr/bin:/bin", ...)` is the `PATH` the child sees: the shadow's links first, then the
    // stand-in real tools, then the system's own directories for `head`, `tr` and `sh`.
    // Why:      The lookup finds the shadow's link by name, and the stand-in body's own tools must still be found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable = `${shadowDirectory}:${realDirectory}:/usr/bin:/bin`;
    // ```
    let path_variable: String = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// What:
/// `fn run_tool(root: &Path, name: &str, arguments: &[OsString], path_variable: &str) -> Output` runs the shadow link
/// of one tool with the given arguments and answers what the caller saw.
/// Why:
/// Every case differs in the arguments and in the stand-in's body,
/// and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTool(root: string, name: string, args: string[], pathVariable: string): SpawnSyncReturns<Buffer>
/// ```
fn run_tool(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    path_variable: &str,
) -> Output {
    let mut command: Command = Command::new(root.join("shadow").join(name));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    // What:     `command.output()` starts the child with its standard output and standard error on pipes, collects
    // both and waits; a pipe is not a terminal, so the cap is on.
    // Why:      This is the shape every search an agent starts has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(link, args, { cwd, env: { PATH, HOME } });
    // ```
    return command.output().expect("run the shadow");
}

/// What:
/// `fn texts(items: &[&str]) -> Vec<OsString>` turns borrowed text slices into the owned texts a command line holds.
/// Why:
/// `run_tool` takes arguments in the shape the process API gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]): string[] => items;
/// ```
fn texts(items: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// What:
/// `fn printing(bytes: u64) -> String` is a stand-in body that writes exactly that many `a` bytes on standard output.
/// Why:
/// The cap turns on an exact byte count,
/// so a case must choose the count rather than a size class,
/// and `a` survives every terminal between the tool and the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printing = (bytes: number): string => `head --bytes=${bytes} /dev/zero | tr '\\0' a`;
/// ```
fn printing(bytes: u64) -> String {
    return format!("head --bytes={bytes} /dev/zero | tr '\\0' a");
}

/// What:
/// `fn flooding_standard_error(bytes: u64) -> String` is a stand-in body that writes exactly that many `e` bytes on
/// standard error,
/// and nothing on standard output.
/// Why:
/// A flood of messages is the second stream's own runaway,
/// and the byte count must be chosen exactly as the output's is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const floodingStandardError = (bytes: number): string => `head --bytes=${bytes} /dev/zero | tr '\\0' e >&2`;
/// ```
fn flooding_standard_error(bytes: u64) -> String {
    return format!("head --bytes={bytes} /dev/zero | tr '\\0' e >&2");
}

/// What:
/// `const ORDINARY_ANSWER: &str` is the whole of what a stand-in prints on standard output beside a flood of messages.
/// Why:
/// The owner's answer gives up "a run whose standard output was ordinary" when standard error floods,
/// so a case has to say what that ordinary answer is to check that it arrived whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORDINARY_ANSWER = 'ordinary answer\n';
/// ```
const ORDINARY_ANSWER: &str = "ordinary answer\n";

/// An output of exactly the cap is not past it:
/// it arrives whole,
/// the run keeps the tool's own status and nothing is said on standard error.
#[test]
fn an_output_of_exactly_the_cap_arrives_whole() {
    let (root, path_variable) = make_world();
    write_script(&root.path().join("real"), "rg", &printing(MAX_OUTPUT_BYTES));

    let output: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);

    assert_eq!(
        output.stdout.len() as u64,
        MAX_OUTPUT_BYTES,
        "an output of exactly the cap must arrive whole"
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "a complete output needs no line: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// One byte past the cap is cut at the cap,
/// says so on standard error and ends the run with the capped-run status.
#[test]
fn one_byte_past_the_cap_is_cut_at_the_cap_and_named() {
    let (root, path_variable) = make_world();
    let real_rg: PathBuf = root.path().join("real").join("rg");
    write_script(
        &root.path().join("real"),
        "rg",
        &printing(MAX_OUTPUT_BYTES + 1),
    );

    let output: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(
        output.stdout.len() as u64,
        MAX_OUTPUT_BYTES,
        "the shadow passes the head and no more"
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{stderr}");
    assert!(stderr.contains("search-shadow: stopped"), "{stderr}");
    assert!(
        stderr.contains(&MAX_OUTPUT_BYTES.to_string()),
        "the line must name the cap: {stderr}"
    );
    assert!(
        stderr.contains("X ."),
        "the line must name the command: {stderr}"
    );
    assert!(
        stderr.contains(&real_rg.display().to_string()),
        "the line must name the real tool to read all of it: {stderr}"
    );
    assert!(
        stderr.contains("was dropped"),
        "the line must say what was cut: {stderr}"
    );
    assert!(
        stderr.contains("narrower path"),
        "the line must name a narrower search: {stderr}"
    );
    assert!(
        stderr.contains("send it to a file"),
        "the line must name a file as a way to keep the whole answer, after the count: {stderr}"
    );
    assert!(
        stderr.contains("wc --bytes"),
        "the line must say to count the output before a file: {stderr}"
    );
    assert!(
        stderr.contains("bytes of standard output"),
        "the line must say which stream passed the cap: {stderr}"
    );
    assert!(
        !stderr.contains(STANDARD_ERROR_CAP_TOKEN),
        "a cut on standard output must not name standard error's cap: {stderr}"
    );
}

/// A flood of standard error is cut at a cap of its own,
/// and the line says which stream passed.
#[test]
fn a_flood_of_standard_error_is_cut_at_its_own_cap_and_the_line_names_standard_error() {
    let (root, path_variable) = make_world();
    let real_rg: PathBuf = root.path().join("real").join("rg");
    // What:     The stand-in prints an ordinary answer on standard output first, then a flood of messages on standard
    // error that passes the cap, and exits 0.
    // Why:      This is the shape the owner's answer names: a flood of standard error ends a run whose standard output
    // was ordinary, so the answer has to be delivered and the messages have to be cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'rg', `printf 'ordinary answer\\n'\n${floodingStandardError(MAX_OUTPUT_BYTES + 65536)}\nexit 0`);
    // ```
    write_script(
        &root.path().join("real"),
        "rg",
        &format!(
            "printf '{ORDINARY_ANSWER}'\n{}\nexit 0",
            flooding_standard_error(MAX_OUTPUT_BYTES + 65_536)
        ),
    );

    let output: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);
    let stderr: &[u8] = output.stderr.as_slice();
    let line: String =
        String::from_utf8_lossy(&output.stderr[(MAX_OUTPUT_BYTES as usize).min(stderr.len())..])
            .to_string();

    assert_eq!(
        output.stdout,
        ORDINARY_ANSWER.as_bytes(),
        "the ordinary answer on standard output must arrive whole: {line}"
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{line}");
    assert!(
        stderr.len() as u64 > MAX_OUTPUT_BYTES,
        "the caller must receive the first bytes of the messages and then the line, and received {} bytes",
        stderr.len()
    );
    assert!(
        stderr[..(MAX_OUTPUT_BYTES as usize).min(stderr.len())]
            .iter()
            .all(|byte| {
                return *byte == b'e';
            }),
        "standard error must keep exactly its first bytes, and the line follows them"
    );
    assert!(
        line.contains("search-shadow: stopped"),
        "the line must say the run was stopped: {line}"
    );
    assert!(
        line.contains(&MAX_OUTPUT_BYTES.to_string()),
        "the line must name the cap: {line}"
    );
    assert!(
        line.contains("bytes of standard error"),
        "the line must say which stream passed the cap: {line}"
    );
    assert!(
        line.contains(STANDARD_ERROR_CAP_TOKEN),
        "the line must name the cap of the stream that passed: {line}"
    );
    assert!(
        line.contains(&real_rg.display().to_string()),
        "the line must name the real tool to read all of it: {line}"
    );
    assert!(
        !line.contains(OUTPUT_CAP_TOKEN),
        "a cut on standard error must not name standard output's cap: {line}"
    );
}

/// A run under the cap on both streams ends with its own status and delivers every byte of both streams,
/// in the order each stream had.
#[test]
fn a_run_under_the_cap_on_both_streams_keeps_its_status_and_every_byte_of_both() {
    // What:     `LINES` is how many answers and how many messages the stand-in writes, alternating, before it exits
    // with `STAND_IN_STATUS`.
    // Why:      Under the cap nothing may be reordered inside a stream, dropped, or replaced by a line of the shadow's,
    // and a status that is not the tool's own would tell a script that a run was cut when it was not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const LINES = 40; const STAND_IN_STATUS = 3;
    // ```
    const LINES: usize = 40;
    const STAND_IN_STATUS: i32 = 3;
    let (root, path_variable) = make_world();
    let body: String = format!(
        "line=0\nwhile [ \"$line\" -lt {LINES} ]; do\n  printf 'answer %s\\n' \"$line\"\n  printf 'message %s\\n' \"$line\" >&2\n  line=$((line+1))\ndone\nexit {STAND_IN_STATUS}"
    );
    write_script(&root.path().join("real"), "rg", &body);

    let output: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);
    let mut expected_answer: String = String::new();
    let mut expected_messages: String = String::new();
    for line in 0..LINES {
        expected_answer.push_str(&format!("answer {line}\n"));
        expected_messages.push_str(&format!("message {line}\n"));
    }

    assert_eq!(
        output.status.code(),
        Some(STAND_IN_STATUS),
        "the tool's own status must survive the cap"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        expected_answer,
        "every answer must arrive, in the order the tool wrote them"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        expected_messages,
        "every message must arrive, in the order the tool wrote them, and the shadow must add no line"
    );
}

/// What:
/// `fn run_with_both_streams_on_one_file(root, name, arguments, path_variable) -> (i32, Vec<u8>)` runs a shadow link
/// with its standard output and its standard error on one file,
/// the shape `> file 2>&1` gives,
/// and answers the status and the file's bytes.
/// Why:
/// A harness that captures a command merges its two streams into one file,
/// so a byte either stream wrote and the file does not hold is a byte a reader of the capture lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithBothStreamsOnOneFile(root, name, args, pathVariable): { code: number; bytes: Buffer }
/// ```
fn run_with_both_streams_on_one_file(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    path_variable: &str,
) -> (i32, Vec<u8>) {
    let merged_path: PathBuf = root.join("merged-capture.txt");
    let merged: fs::File = fs::File::create(&merged_path).expect("open the merged capture");
    let mut command: Command = Command::new(root.join("shadow").join(name));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    // What:     `merged.try_clone()` asks the system for a second handle on the same open file, which is what a shell's
    // `2>&1` hands a program: two descriptors onto one file, sharing one offset.
    // Why:      Two files would measure two captures and not the merged one a harness takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(mergedPath, 'w'); const second = dup(handle);
    // ```
    command.stdout(Stdio::from(
        merged.try_clone().expect("clone the merged capture"),
    ));
    command.stderr(Stdio::from(merged));
    let status: std::process::ExitStatus = command.status().expect("run the shadow");
    let bytes: Vec<u8> = fs::read(&merged_path).expect("read the merged capture");
    return (status.code().unwrap_or(-1), bytes);
}

/// A file that receives both streams and whose two streams stay under their caps holds every byte of both.
#[test]
fn a_merged_capture_under_the_caps_loses_no_byte() {
    // What:     The stand-in writes `ANSWERS` answers and `MESSAGES` messages, and both counts are far under the cap.
    // Why:      The claim is about bytes and not about order: a merged file may interleave two streams and may still
    // hold every byte, which is the promise this case holds the copy to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ANSWERS = 300; const MESSAGES = 300;
    // ```
    const ANSWERS: usize = 300;
    const MESSAGES: usize = 300;
    let (root, path_variable) = make_world();
    let body: String = format!(
        "line=0\nwhile [ \"$line\" -lt {ANSWERS} ]; do\n  printf 'answer %s\\n' \"$line\"\n  line=$((line+1))\ndone\nline=0\nwhile [ \"$line\" -lt {MESSAGES} ]; do\n  printf 'message %s\\n' \"$line\" >&2\n  line=$((line+1))\ndone\nexit 0"
    );
    write_script(&root.path().join("real"), "rg", &body);

    // The two streams taken apart, which is the bytes the merged file must hold between them.
    let separate: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);
    let (status, merged): (i32, Vec<u8>) =
        run_with_both_streams_on_one_file(root.path(), "rg", &texts(&["X", "."]), &path_variable);

    assert_eq!(
        status, 0,
        "a run under both caps keeps the tool's own status"
    );
    assert_eq!(
        separate.status.code(),
        Some(0),
        "the two-file run keeps it too"
    );
    assert_eq!(
        merged.len(),
        separate.stdout.len() + separate.stderr.len(),
        "the merged file must hold every byte of both streams and nothing else"
    );
    // What:     `sorted_bytes` copies each byte list and sorts it, so two lists with the same bytes in another order
    // compare equal; `sort_unstable` is the sort that needs no extra memory and does not care about equal items.
    // Why:      Order is what a merged capture is allowed to change and bytes are not,
    // so the comparison has to be over the bytes alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sameBytes = [...merged].sort().join() === [...separate.stdout, ...separate.stderr].sort().join();
    // ```
    let mut from_the_file: Vec<u8> = merged.clone();
    from_the_file.sort_unstable();
    let mut from_the_two_streams: Vec<u8> = separate.stdout.clone();
    from_the_two_streams.extend(separate.stderr.clone());
    from_the_two_streams.sort_unstable();
    assert_eq!(
        from_the_file, from_the_two_streams,
        "the merged file must hold exactly the bytes of the two streams"
    );
}

/// The cap belongs to the shadow and not to ripgrep:
/// any shadowed tool that prints past it is stopped the same way.
#[test]
fn every_shadowed_tool_is_capped_the_same_way() {
    let (root, path_variable) = make_world();
    write_script(
        &root.path().join("real"),
        "find",
        &printing(MAX_OUTPUT_BYTES * 2),
    );

    let output: Output = run_tool(
        root.path(),
        "find",
        &texts(&["x", "-name", "y"]),
        &path_variable,
    );

    assert_eq!(
        output.stdout.len() as u64,
        MAX_OUTPUT_BYTES,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE));
    assert!(String::from_utf8_lossy(&output.stderr).contains("search-shadow: stopped"));
}

/// A tool that acts while it prints is ended where it stood,
/// and the line says so.
#[test]
fn a_tool_that_acts_while_it_prints_is_stopped_partway_and_the_line_says_so() {
    // What:     `CHUNK_BYTES` is the output one action is worth and `CHUNKS` is how many actions the stand-in would do
    // if nothing stopped it; its body prints one chunk and appends one line to `action.txt` for each of them, which is
    // the shape of `find -fprintf FILE -print`.
    // Why:      Measured with the real tool on 2026-12-01T08:20:26-05:00, GNU find 4.11.0 over `/usr/share`:
    // `-fprintf FILE '%p\n' -print` made 237,584 actions run directly and 141,246 through the shadow, so the work of a
    // capped run really does stop with its output; this stands a fixture in front of the same shape without a copy of
    // a system tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const CHUNK_BYTES = 65_536; const CHUNKS = 512;
    // writeScript(real, 'find', `chunk=0; while [ $chunk -lt ${CHUNKS} ]; do printf '%${CHUNK_BYTES}s' a; echo chunk $chunk >> action.txt; chunk=$((chunk+1)); done`);
    // ```
    const CHUNK_BYTES: u64 = 65_536;
    const CHUNKS: u64 = 512;
    let (root, path_variable) = make_world();
    let body: String = format!(
        "chunk=0\nwhile [ \"$chunk\" -lt {CHUNKS} ]; do\n  printf '%{CHUNK_BYTES}s' a\n  printf 'chunk %s\\n' \"$chunk\" >> action.txt\n  chunk=$((chunk+1))\ndone"
    );
    write_script(&root.path().join("real"), "find", &body);

    let output: Output = run_tool(
        root.path(),
        "find",
        &texts(&["x", "-name", "y"]),
        &path_variable,
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    let actions: String =
        fs::read_to_string(root.path().join("action.txt")).expect("the stand-in's action file");

    assert_eq!(output.stdout.len() as u64, MAX_OUTPUT_BYTES, "{stderr}");
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains("was ended where it stood"),
        "the line must say the command was ended where it stood: {stderr}"
    );
    assert!(
        stderr.contains("its work is partial"),
        "the line must say the work is partial: {stderr}"
    );
    // What:     `action_lines` counts what the stand-in did before it was ended, and the two bounds are the stop's own
    // arithmetic: at least one action ran, and no action ran that the cap did not let through, with one chunk for the
    // bytes already in the pipe when the copy stopped.
    // Why:      The whole finding is that the actions stop where the output does; a fixture that did them all would show
    // the opposite of what the line says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actionLines = actions.split('\n').filter((l) => l !== '').length;
    // expect(actionLines).toBeLessThan(CHUNKS); expect(actionLines).toBeLessThanOrEqual(MAX_OUTPUT_BYTES / CHUNK_BYTES + 1);
    // ```
    let action_lines: u64 = actions.lines().count() as u64;
    assert!(
        action_lines > 0,
        "the stand-in must have begun its actions: {stderr}"
    );
    assert!(
        action_lines < CHUNKS,
        "the actions must stop with the output, and {action_lines} of {CHUNKS} ran"
    );
    assert!(
        action_lines <= MAX_OUTPUT_BYTES / CHUNK_BYTES + 1,
        "the actions ran past what the cap let through: {action_lines} chunks of {CHUNK_BYTES} bytes"
    );
}

/// A terminal shows the whole output:
/// the cap is for an output nothing is watching,
/// so with a terminal on standard output the shadow still replaces itself with the real tool and prints everything.
#[test]
fn an_output_a_terminal_shows_is_never_capped() {
    // What:     `Command::new("script").arg("--version")` asks whether util-linux `script` is on this machine; without
    // it the case cannot be shown at all, and it says so by returning.
    // Why:      A test that skipped silently would look green while proving nothing, so the skip is written as what it
    // is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (spawnSync('script', ['--version']).error) return;
    // ```
    if Command::new("script")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_err()
    {
        return;
    }
    let (root, path_variable) = make_world();
    let past_the_cap: u64 = MAX_OUTPUT_BYTES + 4096;
    write_script(&root.path().join("real"), "rg", &printing(past_the_cap));
    // What:     `script --quiet --return --command ... /dev/null` runs the shadow with a pseudo-terminal on its
    // standard output and hands its status back;
    // `SHADOW_RG` carries the link's path so the command is one word.
    // Why:      A terminal is the one case the cap must leave alone, and a pseudo-terminal is how a test has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('script', ['--quiet', '--return', '--command', `exec "$SHADOW_RG" X .`, '/dev/null'], env);
    // ```
    let mut command: Command = Command::new("script");
    command
        .arg("--quiet")
        .arg("--return")
        .arg("--command")
        .arg("exec \"$SHADOW_RG\" X .")
        .arg("/dev/null");
    command.current_dir(root.path());
    command.env_clear();
    // The shadow's own directories first, then this machine's PATH so `script` itself is found.
    command.env("PATH", format!("{path_variable}:{}", host_path()));
    command.env("HOME", root.path().join("home"));
    command.env("SHADOW_RG", root.path().join("shadow").join("rg"));
    command.stdin(Stdio::null());
    let output: Output = command.output().expect("run the shadow behind a terminal");

    assert_eq!(
        output.stdout.len() as u64,
        past_the_cap,
        "a terminal's output is not capped: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "no line is added to an output a terminal shows: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the real tool's own status is kept"
    );
}

/// A terminal on standard output keeps that stream whole while standard error,
/// which is not a terminal,
/// is capped:
/// the choice this crate makes for a run whose two streams reach two different destinations.
#[test]
fn a_terminal_on_standard_output_keeps_that_stream_and_caps_the_messages() {
    // What:     `Command::new("script").arg("--version")` asks whether util-linux `script` is on this machine; without
    // it the case cannot be shown at all, and it says so by returning.
    // Why:      Only a pseudo-terminal shows that a stream a person watches is left alone, and a test that skipped
    // silently would look green while proving nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (spawnSync('script', ['--version']).error) return;
    // ```
    if Command::new("script")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_err()
    {
        return;
    }
    let (root, path_variable) = make_world();
    let past_the_cap: u64 = MAX_OUTPUT_BYTES + 4096;
    // What:     The stand-in writes past the cap on standard output and past it on standard error, with the answer
    // first so the flood follows it.
    // Why:      One run then shows both decisions at once: the terminal's stream uncapped and the file's stream cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'rg', `${printing(pastTheCap)}\n${floodingStandardError(pastTheCap)}`);
    // ```
    write_script(
        &root.path().join("real"),
        "rg",
        &format!(
            "{}\n{}\nexit 0",
            printing(past_the_cap),
            flooding_standard_error(past_the_cap)
        ),
    );
    // What:     `script --quiet --return --command ... /dev/null` runs the shadow on a pseudo-terminal; the command
    // redirects the shadow's standard error to a file first, so standard output is the terminal and standard error is
    // a file.
    // Why:      That is the mixed shape the record does not decide: a terminal on one stream and a file on the other.
    // `script` gives the command a terminal on all three of its streams, so the redirection inside the command is what
    // makes one stream a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('script', ['--quiet', '--return', '--command', `exec "$SHADOW_RG" X . 2>"$SHADOW_ERR"`, '/dev/null'], env);
    // ```
    let messages_path: PathBuf = root.path().join("messages.txt");
    let mut command: Command = Command::new("script");
    command
        .arg("--quiet")
        .arg("--return")
        .arg("--command")
        .arg("exec \"$SHADOW_RG\" X . 2>\"$SHADOW_ERR\"")
        .arg("/dev/null");
    command.current_dir(root.path());
    command.env_clear();
    // The shadow's own directories first, then this machine's PATH so `script` itself is found.
    command.env("PATH", format!("{path_variable}:{}", host_path()));
    command.env("HOME", root.path().join("home"));
    command.env("SHADOW_RG", root.path().join("shadow").join("rg"));
    command.env("SHADOW_ERR", messages_path.display().to_string());
    command.stdin(Stdio::null());
    let output: Output = command
        .output()
        .expect("run the shadow behind a terminal on standard output");
    let messages: Vec<u8> =
        fs::read(&messages_path).expect("read the messages the run wrote to its file");
    let line: String =
        String::from_utf8_lossy(&messages[(MAX_OUTPUT_BYTES as usize).min(messages.len())..])
            .to_string();

    assert_eq!(
        output.stdout.len() as u64,
        past_the_cap,
        "a stream on a terminal is never capped, and the terminal's stream held {} bytes: {line}",
        output.stdout.len()
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{line}");
    assert!(
        line.contains("bytes of standard error"),
        "the line must name the stream that was capped: {line}"
    );
    assert_eq!(
        messages[..(MAX_OUTPUT_BYTES as usize).min(messages.len())].len() as u64,
        MAX_OUTPUT_BYTES,
        "standard error must keep exactly its first bytes before the line: {line}"
    );
}

/// A terminal on standard error keeps that stream whole while standard output,
/// which is a file,
/// is capped.
#[test]
fn a_terminal_on_standard_error_keeps_the_messages_and_caps_the_answer() {
    // What:     `script --version` asks whether util-linux `script` is on this machine; without it the case cannot be
    // shown, and it says so by returning.
    // Why:      The mirror of the case above is the other half of the choice: each stream decides its own cap, so a
    // terminal on the messages must leave them alone while the answer is counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (spawnSync('script', ['--version']).error) return;
    // ```
    if Command::new("script")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_err()
    {
        return;
    }
    let (root, path_variable) = make_world();
    let past_the_cap: u64 = MAX_OUTPUT_BYTES + 4096;
    write_script(
        &root.path().join("real"),
        "rg",
        &format!(
            "{}\n{}\nexit 0",
            printing(past_the_cap),
            flooding_standard_error(past_the_cap)
        ),
    );
    // What:     The command redirects the shadow's standard output to a file, so the answer is a file and the messages
    // stay on the pseudo-terminal `script` gave the command.
    // Why:      `script` puts a terminal on all three streams, so the redirection inside the command is what makes one
    // stream a file and the other a terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('script', ['--quiet', '--return', '--command', `exec "$SHADOW_RG" X . >"$SHADOW_OUT"`, '/dev/null'], env);
    // ```
    let answer_path: PathBuf = root.path().join("answer.txt");
    let mut command: Command = Command::new("script");
    command
        .arg("--quiet")
        .arg("--return")
        .arg("--command")
        .arg("exec \"$SHADOW_RG\" X . >\"$SHADOW_OUT\"")
        .arg("/dev/null");
    command.current_dir(root.path());
    command.env_clear();
    // The shadow's own directories first, then this machine's PATH so `script` itself is found.
    command.env("PATH", format!("{path_variable}:{}", host_path()));
    command.env("HOME", root.path().join("home"));
    command.env("SHADOW_RG", root.path().join("shadow").join("rg"));
    command.env("SHADOW_OUT", answer_path.display().to_string());
    command.stdin(Stdio::null());
    let output: Output = command
        .output()
        .expect("run the shadow behind a terminal on standard error");
    let answer: Vec<u8> =
        fs::read(&answer_path).expect("read the answer the run wrote to its file");
    // What:     `script` copies what the pseudo-terminal shows to its own standard output, and its own standard error is
    // where its diagnostics go, so the messages this run wrote to the terminal are `output.stdout`.
    // Why:      Reading `output.stderr` here finds `script`'s own complaints and never the stream under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const messages = output.stdout.toString();
    // ```
    let messages: String = String::from_utf8_lossy(&output.stdout).to_string();

    assert_eq!(
        answer.len() as u64,
        MAX_OUTPUT_BYTES,
        "a file on standard output is capped, and held {} bytes: {messages}",
        answer.len()
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{messages}");
    assert!(
        messages.len() as u64 >= past_the_cap,
        "a stream on a terminal is never capped, and the terminal's stream held {} bytes",
        messages.len()
    );
    // What:     The line the cap prints goes to the shadow's own standard error, which in this shape is the terminal the
    // caller gave it, and the tool's messages keep arriving there while it is given its five seconds.
    // Why:      A reader whose terminal shows the messages must still be told that the answer was cut, and the file the
    // answer went to holds no line at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(messages).toContain('search-shadow: stopped');
    // expect(messages.length).toBeGreaterThanOrEqual(pastTheCap);
    // expect(answer.includes('search-shadow: stopped')).toBe(false);
    // ```
    let line_at: usize = messages
        .find("search-shadow: stopped")
        .expect("the terminal must carry the line");
    assert!(
        messages[line_at..].contains("bytes of standard output"),
        "the line must name the stream that passed: {}",
        &messages[line_at..]
    );
    assert!(
        messages.len() as u64 >= past_the_cap,
        "every byte the tool wrote to the terminal must arrive: it held {} bytes and the tool wrote {past_the_cap}",
        messages.len()
    );
    assert!(
        !String::from_utf8_lossy(&answer).contains("search-shadow: stopped"),
        "the answer's file must hold the answer and no line of the shadow's"
    );
}

/// What:
/// `fn host_path() -> String` answers this test process's own `PATH`.
/// Why:
/// The case that needs a terminal asks `script` for one,
/// and `script` is looked up on the child's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostPath = (): string => process.env.PATH ?? '';
/// ```
fn host_path() -> String {
    return std::env::var("PATH").unwrap_or_default();
}

/// A search under the cap keeps the real tool's own exit code and its own output.
#[test]
fn a_search_under_the_cap_keeps_the_tools_own_exit_code() {
    let (root, path_variable) = make_world();
    write_script(
        &root.path().join("real"),
        "rg",
        "printf 'one match\\n'\nexit 5",
    );

    let output: Output = run_tool(root.path(), "rg", &texts(&["X", "."]), &path_variable);

    assert_eq!(String::from_utf8_lossy(&output.stdout), "one match\n");
    assert_eq!(
        output.status.code(),
        Some(5),
        "the tool's own failure code must reach the caller"
    );
    assert!(
        output.stderr.is_empty(),
        "a run under the cap adds no line: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// `fn run_with_an_early_close(program: &Path, root: &Path, path_variable: &str) -> (i32, String)` runs a program with
/// its standard output on a pipe,
/// reads one chunk,
/// closes the pipe and answers the status with the standard error.
/// Why:
/// `rg PATTERN | head` is the ordinary case of a reader that stops listening,
/// and only a real closed pipe shows what the tool's status and the shadow's own line are then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithAnEarlyClose(program: string, cwd: string, env): { code: number; stderr: string }
/// ```
fn run_with_an_early_close(
    program: &Path,
    root: &Path,
    path_variable: &str,
) -> (i32, String) {
    let mut command: Command = Command::new(program);
    command.arg("X").arg(".");
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What:     `spawn()` starts the program with the two pipes this process holds, and `child.stdout.take()` moves the
    // reading end out so it can be dropped.
    // Why:      Dropping that end is what makes the next write of the program fail with `EPIPE`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut child: Child = command.spawn().expect("start the program");
    if let Some(mut pipe) = child.stdout.take() {
        let mut one_chunk: [u8; 1024] = [0; 1024];
        // What:     `pipe.read(&mut one_chunk)` takes one chunk of the answer before the pipe is dropped, so the
        // program is running and writing when its reader goes away.
        // Why:      A program that had already finished would never see the closed pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readSync(pipe.fd, oneChunk);
        // ```
        let _ = std::io::Read::read(&mut pipe, &mut one_chunk);
    }
    let output: Output = child.wait_with_output().expect("wait for the program");
    let status: i32 = output.status.code().unwrap_or(0);
    return (status, String::from_utf8_lossy(&output.stderr).to_string());
}

/// A reader that stops listening is not the cap:
/// the run keeps the tool's own status and the shadow adds no line.
#[test]
fn a_reader_that_stops_listening_keeps_the_tools_own_status() {
    let (root, path_variable) = make_world();
    let real_rg: PathBuf = root.path().join("real").join("rg");
    write_script(
        &root.path().join("real"),
        "rg",
        &printing(MAX_OUTPUT_BYTES * 2),
    );

    // The control: the same stand-in, the same early close, without the shadow in between.
    let direct: (i32, String) = run_with_an_early_close(&real_rg, root.path(), &path_variable);
    let through_shadow: (i32, String) = run_with_an_early_close(
        &root.path().join("shadow").join("rg"),
        root.path(),
        &path_variable,
    );

    assert_eq!(
        through_shadow.0, direct.0,
        "the tool's own status must survive the shadow: {through_shadow:?} against {direct:?}"
    );
    assert!(
        !through_shadow.1.contains("search-shadow: stopped"),
        "a reader that left is not the cap: {through_shadow:?}"
    );
    assert_eq!(
        through_shadow.1, direct.1,
        "the shadow must add no line of its own"
    );
}

/// An output that cannot be delivered is not a complete answer:
/// the run fails,
/// says what it failed on,
/// and keeps the real tool's own failure when the tool reported one.
#[test]
fn an_output_that_cannot_be_delivered_fails_and_says_why() {
    let (root, path_variable) = make_world();
    let real_rg: PathBuf = root.path().join("real").join("rg");

    // A tool that reported a failure keeps that failure code, so a script branching on it is not misled.
    write_script(&root.path().join("real"), "rg", "printf 'first\\n'\nexit 5");
    let failed: Output = run_with_stdout_on_the_full_device(root.path(), &path_variable);
    let failed_stderr: String = String::from_utf8_lossy(&failed.stderr).to_string();
    assert_eq!(failed.status.code(), Some(5), "{failed_stderr}");
    assert!(failed_stderr.contains("search-shadow:"), "{failed_stderr}");
    assert!(
        failed_stderr.contains("No space left on device"),
        "the line must name what the output failed on: {failed_stderr}"
    );
    assert!(
        failed_stderr.contains(&real_rg.display().to_string()),
        "the line must name the real tool: {failed_stderr}"
    );

    // A tool that reported success cannot pass for one whose output arrived, so the shadow fails instead.
    write_script(&root.path().join("real"), "rg", "printf 'first\\n'\nexit 0");
    let silent: Output = run_with_stdout_on_the_full_device(root.path(), &path_variable);
    let silent_stderr: String = String::from_utf8_lossy(&silent.stderr).to_string();
    assert_eq!(
        silent.status.code(),
        Some(OUTPUT_FAILED_EXIT_CODE),
        "{silent_stderr}"
    );
    assert!(
        silent_stderr.contains("No space left on device"),
        "{silent_stderr}"
    );
}

/// What:
/// `fn run_with_stdout_on_the_full_device(root: &Path, path_variable: &str) -> Output` runs the `rg` shadow link with
/// its standard output on `/dev/full`,
/// a device every write fails on.
/// Why:
/// A disk that filled is a process this test can hold without filling anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithStdoutOnTheFullDevice(root: string, pathVariable: string): SpawnSyncReturns<Buffer>
/// ```
fn run_with_stdout_on_the_full_device(
    root: &Path,
    path_variable: &str,
) -> Output {
    // What:     `fs::OpenOptions::new().write(true).open("/dev/full")` opens the device every write to which fails with
    // `ENOSPC`.
    // Why:      The failure this case shows is a delivery failure, and a full disk is the ordinary reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = openSync('/dev/full', 'w');
    // ```
    let full: fs::File = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let mut command: Command = Command::new(root.join("shadow").join("rg"));
    command.args(texts(&["X", "."]));
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    // What:     `Stdio::from(full)` gives the child the opened device as its standard output, so its writes fail.
    // Why:      The shadow copies the tool's output onto that descriptor, which is where the failure appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdout = full;
    // ```
    command.stdout(Stdio::from(full));
    command.stderr(Stdio::piped());
    return command.output().expect("run the shadow");
}

/// A refused walk is refused before the cap:
/// the caller reads the refusal alone,
/// with the refusal's status and no line about an output.
#[test]
fn a_refused_walk_prints_its_refusal_and_never_the_cap() {
    let (root, path_variable) = make_world();
    let repository: PathBuf = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");
    write_script(
        &root.path().join("real"),
        "rg",
        &printing(MAX_OUTPUT_BYTES * 2),
    );

    let mut command: Command = Command::new(root.path().join("shadow").join("rg"));
    command.args(texts(&["--hidden", "X"]));
    command.current_dir(&repository);
    command.env_clear();
    command.env("PATH", &path_variable);
    command.env("HOME", root.path().join("home"));
    command.stdin(Stdio::null());
    let output: Output = command.output().expect("run the shadow");

    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "the real tool must not have run");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(stderr.contains("refused"), "{stderr}");
    assert!(
        !stderr.contains("search-shadow: stopped"),
        "a refusal is not a cap: {stderr}"
    );
}

/// What:
/// `fn start_standing_tool(root: &Path, path_variable: &str) -> (Child, PathBuf)` starts the `rg` shadow link with a
/// stand-in that writes its own process number and then sleeps,
/// with standard output on a file so the cap is on.
/// It answers the started shadow and the path of the file the stand-in writes its number into.
/// Why:
/// A signal can only be shown on a search that is still running,
/// and the tool's own process number is what proves the tool ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startStandingTool(root: string, pathVariable: string): { child: ChildProcess; pidFile: string }
/// ```
fn start_standing_tool(
    root: &Path,
    path_variable: &str,
) -> (Child, PathBuf) {
    let pid_file: PathBuf = root.join("tool-pid");
    let body: String = format!(
        "printf '%s\\n' \"$$\" > '{}'\nprintf 'x\\n'\nexec sleep 30",
        pid_file.display()
    );
    return start_in_its_own_group(root, path_variable, &body);
}

/// What:
/// `fn start_in_its_own_group(root: &Path, path_variable: &str, body: &str) -> (Child, PathBuf)` writes that stand-in
/// body as the real `rg`,
/// starts the shadow link as the leader of a process group of its own,
/// and answers the started shadow and the path of the file the stand-in writes its number into.
/// Why:
/// The two cases about `kill -9` send a signal to the whole group,
/// which no case can do to a group it does not lead,
/// and every other case shares the start with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startInItsOwnGroup(root: string, pathVariable: string, body: string): { child: ChildProcess; pidFile: string }
/// ```
fn start_in_its_own_group(
    root: &Path,
    path_variable: &str,
    body: &str,
) -> (Child, PathBuf) {
    use std::os::unix::process::CommandExt;

    let pid_file: PathBuf = root.join("tool-pid");
    write_script(&root.join("real"), "rg", body);
    // What:     `fs::File::create(root.join("search-output"))` is a file as standard output, which is not a terminal,
    // so the shadow takes the cap's path.
    // Why:      A terminal would take the other path and the shadow would replace itself, which is not what a script's
    // search does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = openSync(join(root, 'search-output'), 'w');
    // ```
    let out: fs::File = fs::File::create(root.join("search-output")).expect("make the output file");
    let mut command: Command = Command::new(root.join("shadow").join("rg"));
    command.args(texts(&["X", "."]));
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    command.stdout(Stdio::from(out));
    command.stderr(Stdio::piped());
    // What:     `command.process_group(0)` starts the shadow as the leader of a process group of its own, which is
    // what a shell with job control does for a foreground command and what this case needs to send the group a signal.
    // Why:      `kill -9 -- -<group>` reaches every process of the group, and the tool the shadow starts joins the
    // shadow's group because it is not moved anywhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.detached = true; // its own process group
    // ```
    command.process_group(0);
    // What:     `command.spawn()` answers the started shadow, whose process number is the one a caller of a search has.
    // Why:      That number is what the signal is sent to, and it is the number this process's own start returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { child: command.spawn(), pidFile };
    // ```
    let child: Child = command.spawn().expect("start the shadow");
    return (child, pid_file);
}

/// What:
/// `fn wait_for_the_tool(pid_file: &Path) -> Option<i32>` waits up to five seconds for the stand-in to write its process
/// number,
/// and answers it.
/// Why:
/// The signal must arrive while the search is running,
/// and the number is what the case checks afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheTool(pidFile: string): number | undefined
/// ```
fn wait_for_the_tool(pid_file: &Path) -> Option<i32> {
    let deadline: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(pid_file)
            && let Ok(number) = text.trim().parse::<i32>()
        {
            return Some(number);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    return None;
}

/// What:
/// `fn still_running(process_number: i32) -> bool` answers whether that process is still in the process table.
/// Why:
/// A tool that outlives the shadow is the defect the carried signal prevents,
/// and the process table is where that shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillRunning = (pid: number): boolean => existsSync(`/proc/${pid}`);
/// ```
fn still_running(process_number: i32) -> bool {
    return Path::new(&format!("/proc/{process_number}")).exists();
}

/// A signal sent to the search ends the tool with it,
/// and the run ends the way a direct run ends:
/// a death by that same signal,
/// which a shell reads as the code `128 + signal`.
#[test]
fn a_signal_sent_to_the_search_ends_the_tool_with_it() {
    use search_shadow::child_exit::shell_exit_code;
    use std::os::unix::process::ExitStatusExt;

    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGQUIT] {
        let (root, path_variable) = make_world();
        let (mut child, pid_file) = start_standing_tool(root.path(), &path_variable);
        let tool_number: i32 =
            wait_for_the_tool(&pid_file).expect("the stand-in must write its process number");
        // What:     The pause lets the stand-in reach `exec sleep 30`, so the number written is the one the signal must
        // reach rather than a shell in between.
        // Why:      `$$` is the shell's number and `exec` keeps it, but a race on the number before the exec would make
        // the case flaky.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(100);
        // ```
        std::thread::sleep(std::time::Duration::from_millis(100));
        // The shadow's process number is the one this start returned.
        let shadow_number: i32 = child.id() as i32;
        // What:     `libc::kill(...)` sends the signal to the shadow, which is what `kill <pid>` and `timeout` do.
        // Why:      The case is about the caller's stop, so it must be the caller's own call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(shadowNumber, signal);
        // ```
        unsafe {
            libc::kill(shadow_number, signal);
        }
        let status = child.wait().expect("wait for the shadow");
        assert_eq!(
            shell_exit_code(status),
            128 + signal,
            "a shell must read the code it prints for that signal"
        );
        assert_eq!(
            status.signal(),
            Some(signal),
            "the run must be ended by the caller's signal, so a parent that reads WIFSIGNALED sees what a direct run shows"
        );
        assert!(
            status.code().is_none(),
            "a run ended by a signal has no exit code, so the tool's own status cannot be kept for a signal the tool got"
        );
        // What:     The check waits up to five seconds for the tool to leave the process table, which it does in
        // milliseconds when the signal was carried; `SIGQUIT` dumps a core through `systemd-coredump`, which is the
        // slowest of the four.
        // Why:      A tool left behind would keep reading the disk with nobody watching its output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(await goneWithin(toolNumber, 2000)).toBe(true);
        // ```
        let deadline: std::time::Instant =
            std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::time::Instant::now() < deadline && still_running(tool_number) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            !still_running(tool_number),
            "the tool must not outlive the shadow (signal {signal})"
        );
    }
}

/// What:
/// `fn start_capped_and_quiet(root: &Path, path_variable: &str) -> (Child, PathBuf)` starts the shadow link with a
/// stand-in that writes its own process number,
/// prints one byte more than the cap,
/// and then sleeps.
/// Why:
/// The two cases about `kill -9` must catch a search the cap has already stopped passing output on,
/// and a tool that is then quiet is the shape the README calls out as keeping to read the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startCappedAndQuiet(root: string, pathVariable: string) { ... }
/// ```
fn start_capped_and_quiet(
    root: &Path,
    path_variable: &str,
) -> (Child, PathBuf) {
    // What:     Make this test process the adopting parent of the tool when the shadow dies.
    // Why:      A dead tool can keep a /proc entry until its new parent collects the status.
    // The container's first process can leave it there for the rest of the run.
    // SAFETY: PR_SET_CHILD_SUBREAPER takes a scalar long and accesses no pointer.
    let adopted = unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1 as libc::c_long) };
    assert_eq!(
        adopted,
        0,
        "adopt the tool: {}",
        std::io::Error::last_os_error()
    );
    // Write the number only once both sides of the printing pipeline have finished.
    // Then the signal can only reach the shadow and the stand-in whose status this test collects.
    let pid_file: PathBuf = root.join("tool-pid");
    let body: String = format!(
        "{}\nprintf '%s\\n' \"$$\" > '{}'\nexec sleep 30",
        printing(MAX_OUTPUT_BYTES + 1),
        pid_file.display()
    );
    return start_in_its_own_group(root, path_variable, &body);
}

/// What:
/// Collect the adopted tool's status if it has exited,
/// checking the signal that stopped it.
/// Why:
/// A wait on the tool's own number distinguishes a live process from a dead one awaiting collection.
/// The control that signals only the shadow must find the tool alive until its own cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = tryWaitForChild(tool);
/// if (status === undefined) return false;
/// expect(status.signal).toBe('SIGKILL');
/// return true;
/// ```
fn collected_killed_tool(tool: i32) -> bool {
    let mut status: libc::c_int = 0;
    // SAFETY: The number is the stand-in's own, and status is writable through the call.
    let waited = unsafe { libc::waitpid(tool, &raw mut status, libc::WNOHANG) };
    if waited == 0 {
        return false;
    }
    assert_eq!(
        waited,
        tool,
        "wait for tool {tool}: {}",
        std::io::Error::last_os_error()
    );
    assert!(
        libc::WIFSIGNALED(status),
        "tool {tool} exited with status {status}"
    );
    assert_eq!(libc::WTERMSIG(status), libc::SIGKILL, "tool {tool}");
    return true;
}

/// Wait for delivery within the same bound used to observe the tool's start.
/// A missing exit is a failure even on a system whose process table changes slowly.
fn collect_the_tool_after_the_group_signal(tool: i32) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !collected_killed_tool(tool) {
        assert!(
            std::time::Instant::now() < deadline,
            "the tool {tool} outlived a SIGKILL sent to the search's whole process group"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// A `kill -9` of the search alone leaves the tool it started running:
/// no program can handle that signal,
/// so the shadow ends without stopping the tool,
/// and a quiet tool keeps reading the disk with nobody watching its output.
#[test]
fn a_kill_of_the_search_alone_leaves_a_quiet_tool_running() {
    let (root, path_variable) = make_world();
    // What:     `start_capped_and_quiet` starts the stand-in that prints past the cap and then sleeps, so the cap
    // has fired and the tool is quiet when the signal arrives.
    // Why:      The measurement must be of a capped search, which is the case the README describes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { child, pidFile } = startCappedAndQuiet(root, pathVariable);
    // ```
    let (mut child, pid_file) = start_capped_and_quiet(root.path(), &path_variable);
    let tool_number: i32 =
        wait_for_the_tool(&pid_file).expect("the stand-in must write its process number");
    // The shadow's process number is the group number, because the start made it the group's leader.
    let group_number: i32 = child.id() as i32;
    // What:     `libc::kill(group_number, libc::SIGKILL)` is `kill -9 <shadow pid>`, the signal that only the shadow
    // receives.
    // Why:      The case is what a caller who knows only the search's number can do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(groupNumber, 'SIGKILL');
    // ```
    unsafe {
        libc::kill(group_number, libc::SIGKILL);
    }
    let _ = child.wait().expect("wait for the shadow");
    assert!(
        !collected_killed_tool(tool_number),
        "the tool must outlive a SIGKILL sent to the search alone, which is what the README states"
    );
    // End and collect the tool the control deliberately left running.
    unsafe {
        libc::kill(-group_number, libc::SIGKILL);
    }
    collect_the_tool_after_the_group_signal(tool_number);
}

/// A `kill -9` of the search's whole process group ends the tool too:
/// the tool joins the shadow's process group,
/// so a group signal reaches it as well.
#[test]
fn a_kill_of_the_searches_process_group_ends_the_tool_too() {
    let (root, path_variable) = make_world();
    let (mut child, pid_file) = start_capped_and_quiet(root.path(), &path_variable);
    let tool_number: i32 =
        wait_for_the_tool(&pid_file).expect("the stand-in must write its process number");
    let group_number: i32 = child.id() as i32;
    // What:     The negative process number is how `kill(2)` sends a signal to every process of a group, which is what
    // `kill -9 -- -<group>` does.
    // Why:      A reader whose caller signals a whole group must learn that the tool does not survive it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(-groupNumber, 'SIGKILL');
    // ```
    unsafe {
        libc::kill(-group_number, libc::SIGKILL);
    }
    let _ = child.wait().expect("wait for the shadow");
    collect_the_tool_after_the_group_signal(tool_number);
}

/// The control for a carried signal:
/// the same stand-in run directly,
/// stopped by the same signal,
/// gives the same shell code.
#[test]
fn the_same_signal_to_the_tool_alone_gives_the_same_shell_code() {
    use search_shadow::child_exit::shell_exit_code;

    let (root, path_variable) = make_world();
    let pid_file: PathBuf = root.path().join("tool-pid");
    let body: String = format!(
        "printf '%s\\n' \"$$\" > '{}'\nprintf 'x\\n'\nexec sleep 30",
        pid_file.display()
    );
    write_script(&root.path().join("real"), "rg", &body);
    let out: fs::File =
        fs::File::create(root.path().join("search-output")).expect("make the output file");
    let mut command: Command = Command::new(root.path().join("real").join("rg"));
    command.arg("X").arg(".");
    command.current_dir(root.path());
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.path().join("home"));
    command.stdin(Stdio::null());
    command.stdout(Stdio::from(out));
    command.stderr(Stdio::piped());
    let mut child: Child = command.spawn().expect("start the stand-in alone");
    let tool_number: i32 =
        wait_for_the_tool(&pid_file).expect("the stand-in must write its process number");
    std::thread::sleep(std::time::Duration::from_millis(100));
    let direct_number: i32 = tool_number;
    unsafe {
        libc::kill(direct_number, libc::SIGTERM);
    }
    let status = child.wait().expect("wait for the stand-in");
    assert_eq!(
        shell_exit_code(status),
        128 + libc::SIGTERM,
        "the control's own code"
    );
    assert_eq!(
        child.id() as i32,
        direct_number,
        "the stand-in kept its process number through `exec`"
    );
}

/// A search that a script of the family hands on is capped once,
/// by the shadow the caller started.
#[test]
fn a_search_the_grep_family_hands_on_is_capped_once() {
    let (root, path_variable) = make_world();
    // The stand-in `egrep` is GNU's shape: a script whose last line hands the search to `grep`, which here is the
    // shadow's own link. It prints past the cap, so a second cap would print a second line.
    let shadow_grep: PathBuf = root.path().join("shadow").join("grep");
    write_script(
        &root.path().join("real"),
        "egrep",
        &format!("exec '{}' X .", shadow_grep.display()),
    );
    write_script(
        &root.path().join("real"),
        "grep",
        &printing(MAX_OUTPUT_BYTES * 2),
    );
    std::os::unix::fs::symlink(SHADOW_EXECUTABLE, root.path().join("shadow").join("egrep"))
        .expect("make the egrep shadow link");

    let output: Output = run_tool(root.path(), "egrep", &texts(&["X", "."]), &path_variable);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(
        output.stdout.len() as u64,
        MAX_OUTPUT_BYTES,
        "the outer cap bounds what the family script hands on"
    );
    assert_eq!(output.status.code(), Some(CAPPED_EXIT_CODE), "{stderr}");
    let stops: usize = stderr.matches("search-shadow: stopped").count();
    assert_eq!(
        stops, 1,
        "the run must be capped once and not once per shadow: {stderr}"
    );
}

/// What:
/// `const A_STAND_INS_OWN_STATUS: i32 = 3;` is the status the two `ncdu` controls' stand-in ends with:
/// a failure code of its own that is neither a success nor the cap's `124`.
/// Why:
/// A run that arrives whole keeps the tool's own status,
/// and the status a run ends with is how a case tells the tool's own ending from the cap's:
/// `124` could only ever mean the cap,
/// and `0` could be a stand-in that said nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_INS_OWN_STATUS = 3;
/// ```
const A_STAND_INS_OWN_STATUS: i32 = 3;

/// What:
/// `fn printing_past_the_cap_and_ending_with_its_own_status() -> String` builds a stand-in body that writes twice the
/// cap's bytes on standard output and then ends with `A_STAND_INS_OWN_STATUS`.
/// Why:
/// Both controls need one output that is past the cap and one ending that is the tool's own,
/// so the only thing that differs between them is the name the shadow was started under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pastTheCap = (): string => `${printing(MAX_OUTPUT_BYTES * 2)}\nexit ${A_STAND_INS_OWN_STATUS}`;
/// ```
fn printing_past_the_cap_and_ending_with_its_own_status() -> String {
    // What:     `printing(MAX_OUTPUT_BYTES * 2)` is the crate's own stand-in body, which writes that many `a` bytes,
    // and the `exit` line after it makes the shell end with the stand-in's own code rather than the last writer's.
    // Why:      The size comes from the cap's named constant, so a case cannot drift from the shipped figure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${printing(MAX_OUTPUT_BYTES * 2)}\nexit ${A_STAND_INS_OWN_STATUS}`;
    // ```
    return format!(
        "{}\nexit {A_STAND_INS_OWN_STATUS}",
        printing(MAX_OUTPUT_BYTES * 2)
    );
}

/// What:
/// `fn run_tool_into_a_file(root: &Path, name: &str, arguments: &[OsString], path_variable: &str) -> (Output, PathBuf)`
/// runs the shadow link of one tool with its standard output on a file of the case's own,
/// and answers what the caller saw beside the path of that file.
/// Why:
/// The file is the second half of the exemption:
/// a run whose output is a file is the shape of an export
/// (`ncdu -o - DIR > share.json`),
/// and only a real file shows what arrived in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runToolIntoAFile(root: string, name: string, args: string[], pathVariable: string): { output: Output; file: string }
/// ```
fn run_tool_into_a_file(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    path_variable: &str,
) -> (Output, PathBuf) {
    // What:     `root.join(format!("{name}-output"))` names a file of this case's own inside its scratch directory,
    // and `fs::File::create` makes it empty and open for writing.
    // Why:      The case reads that file back, so it must be a path nothing else writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = join(root, `${name}-output`); const out = openSync(file, 'w');
    // ```
    let export: PathBuf = root.join(format!("{name}-output"));
    let file: fs::File = fs::File::create(&export).expect("make the output file");
    let mut command: Command = Command::new(root.join("shadow").join(name));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    // What:     `Stdio::from(file)` gives the child the made file as its standard output, which is not a terminal.
    // Why:      That is the arrangement the cap's decision reads as "nothing is watching this output".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdout = out;
    // ```
    command.stdout(Stdio::from(file));
    command.stderr(Stdio::piped());
    // What:     `command.output()` starts the shadow, waits and collects the two streams it does not own; the file's
    // bytes are read from the path afterwards.
    // Why:      The standard error is where a cap's line would appear, so it is collected rather than shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { output: spawnSync(link, args, { stdio: ['ignore', out, 'pipe'] }), file };
    // ```
    return (command.output().expect("run the shadow"), export);
}

/// A run of `ncdu` is never capped:
/// a stand-in named `ncdu` that writes twice the cap's bytes delivers every byte,
/// through a pipe and into a file,
/// keeps its own status and gets no stop line.
#[test]
fn an_ncdu_run_past_the_cap_arrives_whole_to_a_pipe_and_to_a_file() {
    let (root, path_variable) = make_world();
    // What:     `past_the_cap` is the number of bytes the stand-in writes, twice the shipped cap, so the run is past it
    // and the case can state the whole count it expects.
    // Why:      A run that is not past the cap would prove nothing about the exemption.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pastTheCap = MAX_OUTPUT_BYTES * 2;
    // ```
    let past_the_cap: u64 = MAX_OUTPUT_BYTES * 2;
    write_script(
        &root.path().join("real"),
        "ncdu",
        &printing_past_the_cap_and_ending_with_its_own_status(),
    );
    // What:     `texts(&["-o", "-", "fixture"])` is the export the decision names: the JSON document written to standard
    // output, and a path for it to scan.
    // Why:      The exemption covers every `ncdu` run, and this is the one a person pipes into `gzip`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments_ = ['-o', '-', 'fixture'];
    // ```
    let arguments_: Vec<OsString> = texts(&["-o", "-", "fixture"]);

    // The pipe: what an export to `gzip` or `wc` gets.
    let piped: Output = run_tool(root.path(), "ncdu", &arguments_, &path_variable);
    let piped_stderr: String = String::from_utf8_lossy(&piped.stderr).to_string();
    assert_eq!(
        piped.stdout.len() as u64,
        past_the_cap,
        "every byte of an ncdu export must arrive through a pipe: {piped_stderr}"
    );
    assert_eq!(
        piped.status.code(),
        Some(A_STAND_INS_OWN_STATUS),
        "an ncdu run must keep the tool's own status: {piped_stderr}"
    );
    assert!(
        !piped_stderr.contains("search-shadow:"),
        "an ncdu run must get no line from the shadow: {piped_stderr}"
    );

    // The file: what `ncdu -o - DIR > share.json` gets.
    let (filed, export): (Output, PathBuf) =
        run_tool_into_a_file(root.path(), "ncdu", &arguments_, &path_variable);
    let filed_stderr: String = String::from_utf8_lossy(&filed.stderr).to_string();
    let arrived: Vec<u8> = fs::read(&export).expect("read the export back");
    assert_eq!(
        arrived.len() as u64,
        past_the_cap,
        "every byte of an ncdu export must arrive in a file: {filed_stderr}"
    );
    assert_eq!(
        filed.status.code(),
        Some(A_STAND_INS_OWN_STATUS),
        "an ncdu run whose output is a file must keep the tool's own status: {filed_stderr}"
    );
    assert!(
        !filed_stderr.contains("search-shadow:"),
        "an ncdu run whose output is a file must get no line from the shadow: {filed_stderr}"
    );
    // What:     `.all(|byte| *byte == b'a')` asks whether every byte of the file is the stand-in's own byte, so the
    // file is the stand-in's whole answer and not a shadow's shorter one.
    // Why:      A file of the right length could still be the head of the answer in one place and something else in
    // another; the bytes are what says it is the answer, whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arrived.every((byte) => byte === 0x61)).toBe(true);
    // ```
    assert!(
        arrived.iter().all(|byte| return *byte == b'a'),
        "the file must hold the stand-in's own bytes and nothing else"
    );
}

/// The positive control of the case above:
/// the same stand-in,
/// writing the same bytes and ending with the same status,
/// is still cut at the cap with the cap's status and one stop line when the shadow is started under another name.
#[test]
fn the_same_output_from_a_tool_the_cap_can_stop_is_still_cut_at_the_cap() {
    let (root, path_variable) = make_world();
    write_script(
        &root.path().join("real"),
        "find",
        &printing_past_the_cap_and_ending_with_its_own_status(),
    );
    // What:     `texts(&["fixture", "-name", "x"])` is a `find` command line, which reaches the cap's path because
    // `find` is a name the cap applies to.
    // Why:      The same output must still be cut for every other tool, so the exemption cannot have widened the cap's
    // decision for the names beside `ncdu`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments_ = ['fixture', '-name', 'x'];
    // ```
    let arguments_: Vec<OsString> = texts(&["fixture", "-name", "x"]);

    let piped: Output = run_tool(root.path(), "find", &arguments_, &path_variable);
    let piped_stderr: String = String::from_utf8_lossy(&piped.stderr).to_string();
    assert_eq!(
        piped.stdout.len() as u64,
        MAX_OUTPUT_BYTES,
        "another tool's output past the cap must still be cut at it: {piped_stderr}"
    );
    assert_eq!(
        piped.status.code(),
        Some(CAPPED_EXIT_CODE),
        "the run must end with the cap's status: {piped_stderr}"
    );
    assert!(
        piped_stderr.contains("search-shadow: stopped"),
        "the run must say it was stopped: {piped_stderr}"
    );

    let (filed, output_file): (Output, PathBuf) =
        run_tool_into_a_file(root.path(), "find", &arguments_, &path_variable);
    let filed_stderr: String = String::from_utf8_lossy(&filed.stderr).to_string();
    let arrived: Vec<u8> = fs::read(&output_file).expect("read the cut output back");
    assert_eq!(
        arrived.len() as u64,
        MAX_OUTPUT_BYTES,
        "another tool's output into a file must still be cut at the cap: {filed_stderr}"
    );
    assert_eq!(
        filed.status.code(),
        Some(CAPPED_EXIT_CODE),
        "a run whose output is a file must end with the cap's status: {filed_stderr}"
    );
    assert!(
        filed_stderr.contains("search-shadow: stopped"),
        "a run whose output is a file must say it was stopped: {filed_stderr}"
    );
}

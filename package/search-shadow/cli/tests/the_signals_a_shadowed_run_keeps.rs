//! What:
//! Process-level tests of the signals a shadowed run keeps,
//! and of the signal that ends one:
//! the pipe signal a start that replaces the process hands the tool,
//! a signal the caller had ignored before the search started,
//! and how a parent sees the end of a search it stopped.
//! Why:
//! Each of the three is a promise the crate makes by not being there:
//! a direct run of the tool gives the tool the dispositions its caller's shell had,
//! and ends the way its own signals end it.
//! Only a real start shows what an `execve` handed the tool and what a parent reaped,
//! so every case here runs the built `search-shadow` and compares the two arms the same way.
//! What it rests on:
//! `package/search-shadow/cli/doc/signal-behaviour-of-a-shadowed-run-against-a-direct-run.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-signals-a-shadowed-run-keeps.integration.test.ts
//! describe('a shadowed run', () => {
//!   it('hands the tool the pipe signal a direct start gives it', () => { ... });
//! });
//! ```

use monochromatic_empty_home as _;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// `use std::fs;` imports the file-system module,
/// which these cases use to make the PATH directories and to read the marker a stand-in writes.
/// Why:
/// The fixture is a directory tree built for the case,
/// and the marker file says that the tool a case started is running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::io::Read;` imports the trait that gives a pipe a `.read(...)` method.
/// Why:
/// The case about a reader that leaves must take one chunk of the tool's output and then close the pipe,
/// and reading is how it takes the chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::io::Read;

/// What:
/// `use std::os::unix::process::{CommandExt, ExitStatusExt}` imports the two Unix-only traits:
/// `CommandExt` adds `pre_exec` and `process_group` to a command,
/// and `ExitStatusExt` adds `.signal()` to a finished child.
/// Why:
/// A case has to start a child with a signal already ignored (what `nohup` leaves),
/// start it in a process group of its own (what a terminal gives a foreground job),
/// and read whether a signal ended the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's spawn options carry `detached` and a signal disposition is not expressible at all.
/// ```
use std::os::unix::process::{
    CommandExt,
    ExitStatusExt,
};

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and the owned path types.
/// Why:
/// The fixture's directories are named once and passed around;
/// a temporary directory gives an owned path.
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
/// `use std::process::{Child, Command, ExitStatus, Output, Stdio};` imports what a case needs to start a
/// program and to see how it ended.
/// Why:
/// Every case starts one program,
/// waits for a marker file,
/// sends it a signal,
/// and then reads its status,
/// its standard output and its standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};

/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a point on the monotonic clock.
/// Why:
/// A case waits for a marker file and must stop waiting at a deadline,
/// so that a stand-in which never writes its marker fails the case instead of holding the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + 5_000;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use search_shadow::child_exit::shell_exit_code;` imports the conversion from how a child ended to
/// the code a shell prints for it.
/// Why:
/// The arms of a case are compared the way a shell compares them:
/// the direct run dies of `SIGPIPE` and a shell prints 141 for that,
/// which is one number whether the process was signalled or exited with 141.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellExitCode = (status) => status.signal !== null ? 128 + status.signal : status.code;
/// ```
use search_shadow::child_exit::shell_exit_code;

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` is the path of the binary,
/// pasted in at compile time.
/// Why:
/// A case must run the real binary and not a stand-in for the shadow itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `const MARKER_WAIT: Duration = Duration::from_secs(5);` is how long a case waits for a stand-in to write
/// the marker that says it is running.
/// Why:
/// A signal must be sent to a search that is running,
/// and five seconds is the wait the crate's other process tests already use for the same step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_WAIT = 5_000;
/// ```
const MARKER_WAIT: Duration = Duration::from_secs(5);

/// What:
/// `fn write_script(directory: &Path, name: &str, body: &str)` writes an executable `/bin/sh` script.
/// Why:
/// Every stand-in real tool in these cases is a script,
/// and a script is written by a child process so that no other test's `fork` inherits the descriptor
/// (issue 6527).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(directory: string, name: string, body: string): void { writeProgram(join(directory, name), `#!/bin/sh\n${body}\n`); }
/// ```
fn write_script(
    directory: &Path,
    name: &str,
    body: &str,
) {
    // `format!("#!/bin/sh\n{body}\n")` puts the interpreter line in front of the body and a newline after it;
    // `.as_bytes()` lends it as the bytes the writer takes.
    let content: String = format!("#!/bin/sh\n{body}\n");
    through_a_child_process::write_program(directory.join(name).as_path(), content.as_bytes());
}

/// What:
/// `fn world() -> (tempfile::TempDir, String)` builds the two `PATH` directories every case starts from:
/// one holding the shadow's links,
/// one holding the stand-in real tools.
/// Why:
/// A case must never find this machine's own shadows or the tools they shadow,
/// so the `PATH` is made of the fixture alone (plus `/usr/bin:/bin` for the shell and coreutils).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function world(): { root: string; pathVariable: string } { ... }
/// ```
fn world() -> (tempfile::TempDir, String) {
    // `tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))` makes a scratch directory under the build
    // directory, which is where this repository lets a test write.
    let root: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    // `root.path().join("shadow")` is the directory whose links stand in for the tools' names on PATH.
    let shadow_directory: PathBuf = root.path().join("shadow");
    // `root.path().join("real")` is the directory holding the stand-in real tools.
    let real_directory: PathBuf = root.path().join("real");
    fs::create_dir(&shadow_directory).expect("make the shadow directory");
    fs::create_dir(&real_directory).expect("make the real directory");
    for name in ["rg", "grep", "egrep"] {
        // `std::os::unix::fs::symlink(target, link)` makes a link named as the tool the shadow is reached under.
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    // `format!("{}:{}:/usr/bin:/bin", ...)` is the PATH a started child sees: the shadow's links first, then
    // the stand-in real tools, then the system's own directories for `/bin/sh`, `yes` and `bash`.
    let path_variable: String = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// What:
/// `fn command_for(program: &Path, root: &Path) -> Command` builds the start of one program with the
/// fixture's own environment:
/// the given `PATH`,
/// a `HOME` inside the fixture,
/// and no inherited variable.
/// Why:
/// Every case differs in which program it starts and in the two start options below,
/// and nothing else,
/// so the start itself lives here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandFor(program: string, root: string): ChildProcess { return spawn(program, [], { env: { PATH, HOME } }); }
/// ```
fn command_for(
    program: &Path,
    root: &Path,
    path_variable: &str,
) -> Command {
    let mut command: Command = Command::new(program);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", root.join("home"));
    command.stdin(Stdio::null());
    return command;
}

/// What:
/// `fn start_with_a_signal_ignored(program: &Path, root: &Path, path_variable: &str, marker: &Path) -> Child`
/// starts the program with `SIGHUP` ignored in the child and the tool's marker file in its environment,
/// its standard output and standard error on pipes.
/// Why:
/// `nohup rg PATTERN > out.txt &` leaves the search with `SIGHUP` ignored and no terminal,
/// which is the state this case must hand the shadow
/// (`pre_exec` runs in the child before the start,
/// so this test's own process is untouched).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithASignalIgnored(program, root, pathVariable, marker): Child { ... }
/// ```
fn start_with_a_signal_ignored(
    program: &Path,
    root: &Path,
    path_variable: &str,
    marker: &Path,
) -> Child {
    let mut command: Command = command_for(program, root, path_variable);
    command.arg("X").arg(".");
    // `command.env("MARKER", marker)` tells the stand-in where to write the file that says it is running.
    command.env("MARKER", marker);
    // `command.stdout(Stdio::piped())` puts the search's answer on a pipe, and a pipe is not a terminal, so
    // the cap is on, which is the path this case is about.
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // `pre_exec` runs in the child between `fork` and the start;
    // `libc::signal(libc::SIGHUP, libc::SIG_IGN)` sets the disposition `nohup` sets, and an ignored signal
    // stays ignored across the start.
    let set_the_ignored_disposition = || {
        unsafe {
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
        }
        // `return Ok(())` is the closure's answer: the child may go on to the start.
        return Ok(());
    };
    unsafe {
        command.pre_exec(set_the_ignored_disposition);
    }
    // `command.spawn()` answers the started program, whose process number the signal is sent to.
    return command.spawn().expect("start the search");
}

/// What:
/// `fn wait_for(path: &Path) -> bool` waits up to `MARKER_WAIT` for a file to appear,
/// and answers whether it did.
/// Why:
/// A signal sent before the search is running would test nothing,
/// and the wait must end so a stand-in that never writes its marker fails the case rather than holding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitFor(path: string): boolean { const deadline = Date.now() + MARKER_WAIT; while (Date.now() < deadline) { if (existsSync(path)) return true; sleep(5); } return false; }
/// ```
fn wait_for(path: &Path) -> bool {
    // `Instant::now() + MARKER_WAIT` is the moment the waiting ends, taken once from the monotonic clock.
    let deadline: Instant = Instant::now() + MARKER_WAIT;
    while Instant::now() < deadline {
        if path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return false;
}

/// What:
/// `fn send(signal: libc::c_int, process_number: i32)` sends one signal to one process number.
/// Why:
/// A case must send a signal to the program its own start returned,
/// which is the only process number it may signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function send(signal: number, processNumber: number): void { process.kill(processNumber, signal); }
/// ```
fn send(
    signal: libc::c_int,
    process_number: i32,
) {
    // What:     `libc::kill(number, signal)` is the system call a shell's `kill` makes;
    // a negative number would name a whole process group, and these cases use positive numbers.
    // Why:      The call is `unsafe` because a wrong number would signal a process this test did not start.
    // Gotcha:   The number must be the one `spawn` returned, never a number read from `$PPID` or a file,
    // because a number this test did not get back from its own start may name someone else's process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(processNumber, signal);
    // ```
    unsafe {
        libc::kill(process_number, signal);
    }
}

/// What:
/// `fn run_with_a_reader_that_leaves(program: &Path, root: &Path, path_variable: &str) -> (ExitStatus, String)`
/// runs one program with its output on a pipe,
/// takes one chunk of it,
/// closes the pipe,
/// and answers how the program ended and what it wrote on standard error.
/// Why:
/// `PATTERN | head -1` is a reader that stops listening,
/// and the tool's next write to a pipe nobody reads is where the pipe signal decides what happens:
/// a tool with the default action dies quietly of it,
/// and a tool with the signal ignored prints an error and keeps its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithAReaderThatLeaves(program, root, pathVariable): { status: number | null; signal: number | null; stderr: string }
/// ```
fn run_with_a_reader_that_leaves(
    program: &Path,
    root: &Path,
    path_variable: &str,
) -> (ExitStatus, String) {
    let mut command: Command = command_for(program, root, path_variable);
    command.arg("X").arg(".");
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child: Child = command.spawn().expect("start the program");
    // `child.stdout.take()` moves the reading end out of the child record, so it can be dropped below.
    if let Some(mut pipe) = child.stdout.take() {
        // `[0; 1024]` is a kilobyte of room for the one chunk this case takes.
        let mut one_chunk: [u8; 1024] = [0; 1024];
        // What:     `Read::read(&mut pipe, &mut one_chunk)` takes whatever is already there, which is enough to
        // know the program is writing, and the result is dropped because only the closed pipe matters.
        // Why:      The program must be running and writing when its reader goes away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readSync(pipe.fd, oneChunk);
        // ```
        let _ = pipe.read(&mut one_chunk);
    }
    // `wait_with_output()` reaps the program and collects the streams this test still holds, which is its
    // standard error now that standard output was dropped.
    let output: Output = child.wait_with_output().expect("wait for the program");
    // The tail is the two facts every arm of this case is compared on.
    return (
        output.status,
        String::from_utf8_lossy(&output.stderr).to_string(),
    );
}

/// A start that replaces the process hands the real tool the pipe signal a direct start gives it:
/// the tool a direct run of the shell's `egrep` file reaches dies silently of `SIGPIPE`
/// when its reader leaves,
/// and so does the same tool through the shadow,
/// with the same status a shell prints and the same (empty) standard error.
#[test]
fn a_replacing_start_hands_the_tool_the_pipe_signal_a_direct_start_gives() {
    let (root, path_variable) = world();
    // `root.path().join("real")` holds the stand-ins; `join("shadow")` holds the links.
    let real_directory: PathBuf = root.path().join("real");
    let shadow_directory: PathBuf = root.path().join("shadow");
    // What:     The stand-in real `grep` is coreutils `yes`: a program that writes without end and whose end
    // differs by the pipe signal (it dies of it quietly, or it prints `standard output: Broken pipe` and
    // keeps its own status).
    // Why:      The case needs a real program whose behaviour is decided by the disposition, and `yes` is one
    // this machine already has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'grep', 'exec yes "$@"');
    // ```
    write_script(&real_directory, "grep", "exec yes \"$@\"");
    // What:     The stand-in real `egrep` is GNU's own shape for that tool: a script that hands the search to
    // `grep`, which here is the shadow's link, so the shadow reaches its start that replaces the process with
    // a pipe on standard output.
    // Why:      `egrep PATTERN FILE | head -1` is the shape a person meets this in, and the replacing start is
    // the only path that skips the standard library's reset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'egrep', `exec '${join(shadowDirectory, 'grep')}' "$@"`);
    // ```
    write_script(
        &real_directory,
        "egrep",
        &format!("exec '{}' \"$@\"", shadow_directory.join("grep").display()),
    );

    // The control: the same stand-in, the same early close, without the shadow in between.
    let direct: (ExitStatus, String) =
        run_with_a_reader_that_leaves(&real_directory.join("grep"), root.path(), &path_variable);
    let through_shadow: (ExitStatus, String) =
        run_with_a_reader_that_leaves(&shadow_directory.join("egrep"), root.path(), &path_variable);

    assert_eq!(
        through_shadow.1, direct.1,
        "a shadowed run must say what a direct run says when the reader leaves: direct {direct:?} against shadowed {through_shadow:?}"
    );
    assert_eq!(
        shell_exit_code(through_shadow.0),
        shell_exit_code(direct.0),
        "a shadowed run must end as a direct run ends when the reader leaves: direct {direct:?} against shadowed {through_shadow:?}"
    );
    assert!(
        direct.1.is_empty(),
        "the direct arm's stand-in must write nothing when its reader leaves, or this case compares two noises: {direct:?}"
    );
}

/// A signal the caller had ignored before the search started stays ignored through the cap,
/// so a search a caller started the way `nohup` starts one survives a closing terminal,
/// as the same search run directly does.
#[test]
fn an_inherited_ignored_signal_stays_ignored_through_the_cap() {
    let (root, path_variable) = world();
    let real_directory: PathBuf = root.path().join("real");
    let shadow_directory: PathBuf = root.path().join("shadow");
    // What:     The stand-in writes the marker file that says it is running, waits a second, and then prints
    // `alive`, so a case can send the signal while it waits and read whether it lived.
    // Why:      A hangup arrives while the search runs, and a search that dies of it prints nothing after.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'rg', 'printf "%s\n" started > "$MARKER"\nsleep 1\nprintf "alive\n"');
    // ```
    write_script(
        &real_directory,
        "rg",
        "printf '%s\\n' started > \"$MARKER\"\nsleep 1\nprintf 'alive\\n'",
    );
    // The marker each arm writes: one file per arm, named for the arm, so no arm can read another's.
    let direct_marker: PathBuf = root.path().join("direct-started");
    let shadow_marker: PathBuf = root.path().join("shadow-started");

    // The control: the same stand-in, started with `SIGHUP` ignored, and the hangup sent to it.
    let mut direct: Child = start_with_a_signal_ignored(
        &real_directory.join("rg"),
        root.path(),
        &path_variable,
        &direct_marker,
    );
    let through_shadow: Output = start_the_same_and_hang_it_up(
        &shadow_directory.join("rg"),
        root.path(),
        &path_variable,
        (&shadow_marker, &direct_marker),
        &mut direct,
    );

    // What:     `direct.wait_with_output()` collects the direct arm's answer after the hangup, and `.stdout`
    // is the text it printed.
    // Why:      The case's whole question is whether the stand-in lived to print its line in each arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directOutput = collect(await waitWithOutput(direct));
    // ```
    let direct_output: Output = direct.wait_with_output().expect("wait for the direct arm");
    assert_eq!(
        String::from_utf8_lossy(&direct_output.stdout),
        "alive\n",
        "the direct arm must survive its caller's ignored signal, or this case proves nothing: {}",
        String::from_utf8_lossy(&direct_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&through_shadow.stdout),
        "alive\n",
        "a signal the caller had ignored must stay ignored through the shadow: {}",
        String::from_utf8_lossy(&through_shadow.stderr)
    );
    assert_eq!(
        shell_exit_code(through_shadow.status),
        shell_exit_code(direct_output.status),
        "a search that survives a hangup must end as the same search run directly ends"
    );
}

/// What:
/// `fn start_the_same_and_hang_it_up(program, root, path_variable, marker, direct) -> Output` starts the
/// shadowed arm with `SIGHUP` ignored,
/// sends the hangup once its stand-in is running,
/// and answers what the caller read;
/// the `direct` arm is ended at the same moment so both arms see one hangup.
/// Why:
/// The two arms must be stopped by the same signal at the same point of their run,
/// and the direct arm's start is already under way when this is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheSameAndHangItUp(...) { const child = startWithASignalIgnored(...); waitFor(marker); send(SIGHUP, child.pid); send(SIGHUP, direct.pid); return waitWithOutput(child); }
/// ```
fn start_the_same_and_hang_it_up(
    program: &Path,
    root: &Path,
    path_variable: &str,
    markers: (&Path, &Path),
    direct: &mut Child,
) -> Output {
    let (marker, direct_marker) = markers;
    let mut through_shadow: Child =
        start_with_a_signal_ignored(program, root, path_variable, marker);
    // What:     `wait_for(marker)` answers whether the stand-in reached the line that writes its marker.
    // Why:      A hangup sent before then would reach a search that has not started its tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!waitFor(marker)) { child.kill(); throw new Error('the stand-in never started'); }
    // ```
    if !wait_for(marker) || !wait_for(direct_marker) {
        through_shadow
            .kill()
            .expect("end a shadowed arm that never started");
        panic!("a stand-in never wrote its marker");
    }
    // `child.id() as i32` renames the unsigned process number `spawn` returned as the signed number a signal
    // is sent to.
    send(libc::SIGHUP, through_shadow.id() as i32);
    send(libc::SIGHUP, direct.id() as i32);
    return through_shadow
        .wait_with_output()
        .expect("wait for the shadowed arm");
}

/// A stop sent to the search alone ends the shadow by the same signal a direct run ends by:
/// a parent that reads `WIFSIGNALED` sees a death by `SIGINT`,
/// not an exit with the status 130.
#[test]
fn a_stop_sent_to_the_search_alone_ends_the_shadow_by_that_signal() {
    let (root, path_variable) = world();
    let real_directory: PathBuf = root.path().join("real");
    let shadow_directory: PathBuf = root.path().join("shadow");
    // What:     The stand-in writes the marker file and then waits, so the signal arrives while the search
    // runs and the tool has to be reached by the shadow.
    // Why:      A signal sent to the shadow must reach the tool, and the shadow must then end the way the tool
    // ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(realDirectory, 'rg', 'printf "%s\n" started > "$MARKER"\nexec sleep 30');
    // ```
    write_script(
        &real_directory,
        "rg",
        "printf '%s\\n' started > \"$MARKER\"\nexec sleep 30",
    );
    let direct_marker: PathBuf = root.path().join("direct-started");
    let shadow_marker: PathBuf = root.path().join("shadow-started");

    // The control: the same stand-in run alone, stopped by the same signal.
    let mut direct: Child = start_a_search(
        &real_directory.join("rg"),
        root.path(),
        &path_variable,
        &direct_marker,
    );
    assert!(
        wait_for(&direct_marker),
        "the direct arm's stand-in never wrote its marker"
    );
    send(libc::SIGINT, direct.id() as i32);
    let direct_status: ExitStatus = direct.wait().expect("wait for the direct arm");

    // The shadowed arm.
    let mut through_shadow: Child = start_a_search(
        &shadow_directory.join("rg"),
        root.path(),
        &path_variable,
        &shadow_marker,
    );
    assert!(
        wait_for(&shadow_marker),
        "the shadowed arm's stand-in never wrote its marker"
    );
    send(libc::SIGINT, through_shadow.id() as i32);
    let shadow_status: ExitStatus = through_shadow.wait().expect("wait for the shadowed arm");

    assert_eq!(
        direct_status.signal(),
        Some(libc::SIGINT),
        "the direct arm must be ended by the signal for this case to compare anything"
    );
    assert_eq!(
        shadow_status.signal(),
        Some(libc::SIGINT),
        "a parent must read a death by SIGINT through the shadow too, not an exit with a code: {shadow_status:?}"
    );
    assert!(
        shadow_status.code().is_none(),
        "a run ended by a signal has no exit code, and one printed as a code is what a script cannot tell from an ordinary failure"
    );
}

/// What:
/// `fn start_a_search(program, root, path_variable, marker) -> Child` starts one arm of the stop cases:
/// the program with its marker file in its environment,
/// its answer on a pipe (so the cap is on),
/// and its standard error on a pipe.
/// Why:
/// Both arms must be started the same way,
/// so a difference between them is the shadow's and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startASearch(program, root, pathVariable, marker): Child { ... }
/// ```
fn start_a_search(
    program: &Path,
    root: &Path,
    path_variable: &str,
    marker: &Path,
) -> Child {
    let mut command: Command = command_for(program, root, path_variable);
    command.arg("X").arg(".");
    command.env("MARKER", marker);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn().expect("start the search");
}

/// A Ctrl-C goes on to the script behind a shadowed search as it does not behind a direct one only while
/// the shadow reports the stop as a code:
/// with the mend,
/// the shell behind the search stops in both arms,
/// so its next line never runs.
#[test]
fn a_script_stops_at_a_ctrl_c_as_it_does_without_the_shadow() {
    let (root, path_variable) = world();
    let real_directory: PathBuf = root.path().join("real");
    let shadow_directory: PathBuf = root.path().join("shadow");
    write_script(
        &real_directory,
        "rg",
        "printf '%s\\n' started > \"$MARKER\"\nexec sleep 30",
    );
    // What:     The script is one search whose answer goes to a file and one line after it that writes a marker
    // of its own, and `SEARCH` and `OUT` come from the environment so the same file serves both arms.
    // Why:      A shell that read the search's end as a death by `SIGINT` does not run the line after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeScript(root, 'script.sh', '"$SEARCH" X . > "$OUT" 2> "$OUT.err"\nprintf "AFTER\n" > "$OUT.after"');
    // ```
    write_script(
        root.path(),
        "script.sh",
        "\"$SEARCH\" X . > \"$OUT\" 2> \"$OUT.err\"\nprintf 'AFTER\\n' > \"$OUT.after\"",
    );

    // The control: the same script around the same stand-in, stopped by one Ctrl-C of the whole group.
    let direct_after: PathBuf = root.path().join("direct-out.after");
    let direct_status: ExitStatus = run_the_script_in_its_own_group(
        &real_directory.join("rg"),
        root.path(),
        &path_variable,
        &root.path().join("direct-out"),
        &root.path().join("direct-started"),
    );
    let shadow_after: PathBuf = root.path().join("shadow-out.after");
    let shadow_status: ExitStatus = run_the_script_in_its_own_group(
        &shadow_directory.join("rg"),
        root.path(),
        &path_variable,
        &root.path().join("shadow-out"),
        &root.path().join("shadow-started"),
    );

    assert!(
        !direct_after.exists(),
        "the direct arm's script must not go on after the Ctrl-C, or this case proves nothing about the shadow"
    );
    let direct_signal: Option<i32> = direct_status.signal();
    assert_eq!(
        direct_signal,
        Some(libc::SIGINT),
        "the direct arm's shell must die of the signal for this case to compare anything: {direct_status:?}"
    );
    assert!(
        !shadow_after.exists(),
        "a script behind a shadowed search must stop at a Ctrl-C as it does behind a direct one"
    );
    assert_eq!(
        shadow_status.signal(),
        direct_signal,
        "the shell behind a shadowed search must see the same death the direct arm's shell sees: {shadow_status:?}"
    );
}

/// What:
/// `fn run_the_script_in_its_own_group(program, root, path_variable, output_stem, marker) -> ExitStatus`
/// starts `bash` on the fixture's script in a process group of its own,
/// sends `SIGINT` to that whole group once the search's stand-in is running,
/// and answers how the shell ended.
/// Why:
/// Ctrl-C reaches every process of the terminal's foreground group,
/// and only a group of its own lets a case send that without signalling anything else on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheScriptInItsOwnGroup(program, root, pathVariable, outputStem, marker): number { ... }
/// ```
fn run_the_script_in_its_own_group(
    program: &Path,
    root: &Path,
    path_variable: &str,
    output_stem: &Path,
    marker: &Path,
) -> ExitStatus {
    let script: PathBuf = root.join("script.sh");
    let mut command: Command = command_for(&script, root, path_variable);
    command.env("SEARCH", program);
    command.env("OUT", output_stem);
    command.env("MARKER", marker);
    command.stdout(Stdio::null());
    command.stderr(Stdio::piped());
    // What:     `command.process_group(0)` makes the shell the leader of a new process group, which is what a
    // shell with job control gives a foreground job.
    // Why:      The Ctrl-C below reaches every process of that group and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.detached = true;
    // ```
    command.process_group(0);
    let mut shell: Child = command.spawn().expect("start the script");
    if !wait_for(marker) {
        // The child's own standard error says why it never reached its search, so it is read before the case
        // fails.
        shell
            .kill()
            .expect("end a script that never reached its search");
        let failed: Output = shell
            .wait_with_output()
            .expect("collect the script that never started");
        panic!(
            "the script's search never started (search {}, output {}, marker {}): {}",
            program.display(),
            output_stem.display(),
            marker.display(),
            String::from_utf8_lossy(&failed.stderr)
        );
    }
    // What:     `-(shell.id() as i32)` is the negative number that names the whole process group the shell leads.
    // Why:      A Ctrl-C reaches the group, and the frame the signal must have is that group's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(-shell.pid, 'SIGINT');
    // ```
    unsafe {
        libc::kill(-(shell.id() as i32), libc::SIGINT);
    }
    return shell.wait().expect("wait for the script");
}

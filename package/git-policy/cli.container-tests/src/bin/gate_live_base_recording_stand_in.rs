//! What:
//!  A native recording stand-in for the gate live base controls.
//! Why:
//!  The captured TypeScript cases run `node -e` scripts,
//!  and the Rust controls must exercise real processes and the live layers without Node,
//!  shell scripts or any external service.
//!  It answers the recorded script shapes and leaves no files behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node -e '<the recorded script shape>'
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import rustix's signal call for the signal-ended child shape.
///
/// What:
///     `getpid`,
///     `kill_process`,
///     `Pid` and `Signal` send a signal to this process;
///     their sibling `std::process::abort` cannot produce a chosen terminating signal.
/// Why:
///     the captured signal case ends by `SIGTERM` with no exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM')
/// ```
use rustix::process::{
    Pid,
    Signal,
    getpid,
    kill_process,
};
/// Import `Write` for standard output and standard error bytes.
///
/// What:
///     `Write` writes whole byte strings to a stream;
///     its sibling `println!` panics on a closed pipe.
/// Why:
///     the helper writes captured fixtures and ignores a pipe the caller closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text)
/// ```
use std::io::Write;
/// Import process results for the helper's own return value.
///
/// What:
///     `ExitCode` carries a process's small exit status;
///     its sibling `std::process::exit` ends the process without unwinding.
/// Why:
///     every branch returns one status the test can observe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode
/// ```
use std::process::ExitCode;
/// Import thread sleeping for the held command shape.
///
/// What:
///     `thread::sleep` pauses this process;
///     its sibling a busy loop would consume host CPU.
/// Why:
///     the deadline cases need a child that waits without printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 60000)
/// ```
use std::thread;
/// Import `Duration` for the held wait and the signal-end sleep.
///
/// What:
///     `Duration` is a non-negative time span;
///     its sibling `Instant` is a clock reading.
/// Why:
///     both waits use a fixed long duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 60000
/// ```
use std::time::Duration;

/// The long wait used by the held and signaled shapes.
///
/// What:
///     `HOLD_SECONDS` is the number of seconds a held child sleeps;
///     its sibling `60000` would be milliseconds and easy to confuse with a duration.
/// Why:
///     the caller's deadline ends the child long before this finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLD_SECONDS = 600;
/// ```
const HOLD_SECONDS: u64 = 600;

/// Write bytes to one stream and ignore a broken pipe.
///
/// What:
///     `write_quietly` writes all bytes of one slice to the stream;
///     its sibling `write!` macro would return a formatting error.
/// Why:
///     a child stopped by its deadline may find its output pipe already closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { stream.write(bytes) } catch {}
/// ```
fn write_quietly(
    mut stream: impl Write,
    bytes: &[u8],
) {
    // What: ignores the write result because the caller may already have stopped this child.
    // Why:  A broken pipe must not turn the scripted output into a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.write(bytes); } catch {}
    // ```
    let _written: std::io::Result<()> = stream.write_all(bytes);
}

/// Hold this process without printing anything.
///
/// What:
///     `hold` sleeps in one long interval and then exits zero if it wakes;
///     its sibling a loop would show extra wakeups.
/// Why:
///     the deadline case stops this process from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 60000)
/// ```
fn hold() -> ExitCode {
    // What: sleeps for the long hold duration.
    // Why:  The caller's deadline is expected to end the process first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setTimeout(() => {}, 60000);
    // ```
    thread::sleep(Duration::from_secs(HOLD_SECONDS));
    // What: returns success after an unexpectedly completed hold.
    // Why:  The helper still ends cleanly if it is never stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return ExitCode::SUCCESS;
}

/// End this process by `SIGTERM` and wait for the signal to arrive.
///
/// What:
///     `end_by_term` sends `SIGTERM` to its own process and holds while the kernel ends it;
///     its sibling `hold` would end with an exit code instead of a signal.
/// Why:
///     the signal-ended capture checks the reported signal name and refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM')
/// ```
fn end_by_term() -> ExitCode {
    // What: converts the current process number into a rustix pid when it is valid.
    // Why:  `kill_process` takes a pid rather than a raw number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = process.pid;
    // ```
    if let Some(pid) = Pid::from_raw(getpid().as_raw_pid()) {
        // What: sends `SIGTERM` to this process.
        // Why:  The default signal action ends the helper without an exit code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(pid, 'SIGTERM');
        // ```
        let _sent: Result<(), rustix::io::Errno> = kill_process(pid, Signal::TERM);
    }
    // What: holds until the signal ends the process.
    // Why:  The caller must observe a signal ending rather than an exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setInterval(() => {}, 1000);
    // ```
    return hold();
}

/// Print the fixture marker and current directory separated by a bar.
///
/// What:
///     `print_marker_and_cwd` writes `LIVE_BASE_MARKER` or `<unset>` then `|` then the current directory;
///     its sibling printing every environment variable would leak host state.
/// Why:
///     the captured environment and working-directory cases read exactly these two facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write((process.env.LIVE_BASE_MARKER ?? '<unset>') + '|' + process.cwd())
/// ```
fn print_marker_and_cwd() -> ExitCode {
    // What: reads the one fixture environment variable or the literal `<unset>`.
    // Why:  The test proves whether the explicit environment carried this marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = process.env.LIVE_BASE_MARKER ?? '<unset>';
    // ```
    let marker: String = match std::env::var("LIVE_BASE_MARKER") {
        Ok(found) => found,
        Err(_error) => String::from("<unset>"),
    };
    // What: reads the process's current working directory.
    // Why:  The test proves the child inherited or received the requested directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = process.cwd();
    // ```
    let directory: String = match std::env::current_dir() {
        Ok(found) => found.to_string_lossy().into_owned(),
        Err(_error) => String::from("<no-cwd>"),
    };
    // What: joins the marker, a bar and the directory into one text.
    // Why:  One captured stdout line carries both facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = marker + '|' + cwd;
    // ```
    let text: String = format!("{marker}|{directory}");
    // What: writes that text to standard output.
    // Why:  The captured outcome reads it there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(text);
    // ```
    write_quietly(std::io::stdout(), text.as_bytes());
    // What: returns success.
    // Why:  The printed answer was the whole scripted behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(0);
    // ```
    return ExitCode::SUCCESS;
}

/// Print only the current working directory.
///
/// What:
///     `print_cwd` writes the process's current directory text;
///     its sibling `print_marker_and_cwd` adds the marker too.
/// Why:
///     the inherited working-directory case reads only the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(process.cwd())
/// ```
fn print_cwd() -> ExitCode {
    // What: `directory` is the current working directory text or a failure marker.
    // Why:  The case compares the child's directory with the parent's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.cwd();
    // ```
    let directory: String = match std::env::current_dir() {
        Ok(found) => found.to_string_lossy().into_owned(),
        Err(_error) => String::from("<no-cwd>"),
    };
    // What: writes the directory text to standard output.
    // Why:  The captured outcome reads it there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(directory);
    // ```
    write_quietly(std::io::stdout(), directory.as_bytes());
    // What: returns success.
    // Why:  The directory was the entire answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(0);
    // ```
    return ExitCode::SUCCESS;
}

/// Answer one recorded `node -e` script shape.
///
/// What:
///     matches the exact script string from the reference fixtures and runs its native equivalent;
///     its sibling a general JavaScript engine is outside this test helper's purpose.
/// Why:
///     real process control is exercised without adding Node to the Rust tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (script) { case 'process.exit(0)': ... }
/// ```
fn run_script(script: &str) -> ExitCode {
    // What: compares the recorded script with each fixture shape in turn.
    // Why:  An unknown script exits with a distinct failure code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (script) { ... }
    // ```
    match script {
        "process.stdout.write(\"answered\")" => {
            // What: writes the captured success output.
            // Why:  The success case expects `answered`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('answered');
            // ```
            write_quietly(std::io::stdout(), b"answered");
            // What: exits zero.
            // Why:  The command succeeded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(0);
            // ```
            return ExitCode::SUCCESS;
        }
        "process.stdout.write(\"out\"); process.stderr.write(\"err\"); process.exit(2)" => {
            // What: writes the captured standard output.
            // Why:  The nonzero case reads both streams.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('out');
            // ```
            write_quietly(std::io::stdout(), b"out");
            // What: writes the captured standard error.
            // Why:  The refusal quotes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('err');
            // ```
            write_quietly(std::io::stderr(), b"err");
            // What: exits with status two.
            // Why:  The outcome records a nonzero exit code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(2);
            // ```
            return ExitCode::from(2);
        }
        "process.stdout.write(\"out\\n\"); process.stderr.write(\"err\\n\"); process.exit(3)" => {
            // What: writes the captured standard output line.
            // Why:  The gate refusal quotes its last line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('out\n');
            // ```
            write_quietly(std::io::stdout(), b"out\n");
            // What: writes the captured standard error line.
            // Why:  The gate refusal quotes this line before stdout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('err\n');
            // ```
            write_quietly(std::io::stderr(), b"err\n");
            // What: exits with status three.
            // Why:  The refusal names status three.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(3);
            // ```
            return ExitCode::from(3);
        }
        "process.kill(process.pid, \"SIGTERM\")" => {
            // What: ends by `SIGTERM` rather than an exit code.
            // Why:  The signal cases check signal reporting and refusal text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.kill(process.pid, 'SIGTERM');
            // ```
            return end_by_term();
        }
        "setTimeout(() => {}, 60000)" => {
            // What: holds until the caller's deadline stops the process.
            // Why:  The deadline cases need a silent child that never answers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setTimeout(() => {}, 60000);
            // ```
            return hold();
        }
        "process.exit(0)" => {
            // What: exits zero without writing output.
            // Why:  The uncaptured-output case reads empty streams.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(0);
            // ```
            return ExitCode::SUCCESS;
        }
        "process.stdout.write((process.env.LIVE_BASE_MARKER ?? \"<unset>\") + \"|\" + process.cwd())" =>
        {
            // What: prints the marker and current directory together.
            // Why:  The environment and working-directory case reads both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write((process.env.LIVE_BASE_MARKER ?? '<unset>') + '|' + process.cwd());
            // ```
            return print_marker_and_cwd();
        }
        "process.stdout.write(process.cwd())" => {
            // What: prints the current working directory only.
            // Why:  The inherited-directory case compares it with the parent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(process.cwd());
            // ```
            return print_cwd();
        }
        _ => {
            // What: reports an unrecorded script shape on standard error.
            // Why:  A changed fixture must fail visibly instead of exiting zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('unknown gate_live_base stand-in script\n');
            // ```
            write_quietly(
                std::io::stderr(),
                b"unknown gate_live_base stand-in script\n",
            );
            // What: exits with status sixty-four.
            // Why:  This is not one of the fixture's expected exit codes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(64);
            // ```
            return ExitCode::from(64);
        }
    }
}

/// Run the stand-in from its command line words.
///
/// What:
///     reads the arguments after the program name,
///     expects `-e` followed by one script string,
///     and runs that recorded shape;
///     its sibling ignoring the arguments would make every case answer the same way.
/// Why:
///     the controls start it with the same `node -e` argument shape as the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [flag, script] = process.argv.slice(2);
/// ```
fn main() -> ExitCode {
    // What: `arguments` owns every word after the program name.
    // Why:  The helper reads the `-e` flag and script text there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What: a zero-argument invocation answers the signal-ended shape.
    // Why:  The edge control covers the gate layer's empty-argument problem sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args.length === 0) process.kill(process.pid, 'SIGTERM');
    // ```
    if arguments.is_empty() {
        // What: ends by `SIGTERM` without printing anything.
        // Why:  The live layer reports the signal outcome with a program-only name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(process.pid, 'SIGTERM');
        // ```
        return end_by_term();
    }
    // What: checks that the argument shape is exactly `-e` plus one script.
    // Why:  Any other invocation must fail visibly for the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args.length !== 2 || args[0] !== '-e') process.exit(64);
    // ```
    if arguments.first().map(String::as_str) != Some("-e") || arguments.len() != 2 {
        // What: writes the unsupported-shape sentence to standard error.
        // Why:  The test sees why the helper did not answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write('gate_live_base stand-in expects -e <script>\n');
        // ```
        write_quietly(
            std::io::stderr(),
            b"gate_live_base stand-in expects -e <script>\n",
        );
        // What: exits with status sixty-four.
        // Why:  A bad invocation is not a scripted outcome.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(64);
        // ```
        return ExitCode::from(64);
    }
    // What: borrows the script word after `-e`.
    // Why:  The match reads that recorded script text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = args[1];
    // ```
    let script: &String = &arguments[1];
    // What: returns the recorded script shape's answer.
    // Why:  The caller observes its status and streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runScript(script);
    // ```
    return run_script(script.as_str());
}

//! What:
//!  The disposable native stand-in program for the gate container run tests.
//! Why:
//!  The fixture cases need a scripted command program and a scripted podman without Node,
//!  shell scripts or a live container daemon;
//!  this helper answers from environment variables and exits or waits as asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a disposable Node program started first on PATH for each fixture case
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import rustix's self signal for the signal-ended command scenario.
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// Import filesystem append for the argument log.
use std::fs::OpenOptions;
/// Import input/output results of writes that a killed child may refuse.
use std::io;
/// Import output writing for the scripted command scenarios.
use std::io::Write;
/// Import spawning the helper's own descendant for the held-pipe case.
use std::process::Command;
/// Import process exit codes.
use std::process::ExitCode;
/// Import thread sleep for the waiting scenarios.
use std::time::Duration;

// What: The C library's signal function, used only to ignore `SIGTERM` in a stand-in.
// Why: The grace-then-kill path needs a child that does not end on the polite signal.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', () => {});
// ```
unsafe extern "C" {
    /// What:
    ///     `signal(signum, handler)` is the C library's call that sets the disposition of one signal,
    ///     where `handler` is either a function pointer or the special ignore value,
    ///     and answers the disposition that was there before.
    /// Why:
    ///     `ignore_sigterm` below needs the C library's ignore disposition,
    ///     which the standard library exposes no way to set for one signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.on('SIGTERM', () => {});
    /// ```
    // Set one signal's disposition and answer the previous one.
    fn signal(
        signum: i32,
        handler: usize,
    ) -> usize;
}

/// Ignore `SIGTERM` so the deadline's grace and kill are both exercised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => {});
/// ```
fn ignore_sigterm() {
    /// Linux's signal number for a termination request.
    const SIGTERM_NUMBER: i32 = 15;
    /// The C library's ignore disposition value.
    const SIG_IGN: usize = 1;
    // SAFETY: `signal` takes two integers and writes no memory of ours; the
    // helper is a disposable process and ignores only SIGTERM for its own life.
    let _previous: usize = unsafe { signal(SIGTERM_NUMBER, SIG_IGN) };
}

/// Sleep forever until the runner or a signal ends the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setInterval(() => {}, 1000);
/// ```
fn wait_forever() -> ExitCode {
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Write one stream and ignore a broken pipe after the runner ended the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(chunk);
/// ```
fn write_quietly(
    mut stream: impl Write,
    bytes: &[u8],
) {
    let _written: io::Result<()> = stream.write_all(bytes);
}

/// The scripted command scenario from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.GATE_CHILD_SCENARIO ?? '';
/// ```
fn scenario() -> String {
    return std::env::var("GATE_CHILD_SCENARIO").unwrap_or_default();
}

/// Append one JSON array of arguments to the stand-in podman's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(process.env.GATE_LOG, JSON.stringify(args) + '\n');
/// ```
fn append_argument_log(args: &[String]) {
    let log_path: String = match std::env::var("GATE_LOG") {
        Ok(found) => found,
        Err(_) => return,
    };
    let line: String = match serde_json::to_string(args) {
        Ok(serialized) => serialized,
        Err(_) => return,
    };
    let mut file = match OpenOptions::new().create(true).append(true).open(log_path) {
        Ok(found) => found,
        Err(_) => return,
    };
    let _written: io::Result<()> = file
        .write_all(line.as_bytes())
        .and_then(|_| return file.write_all(b"\n"));
}

/// The value after one option in an argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args[args.indexOf('--cidfile') + 1];
/// ```
fn option_value(
    args: &[String],
    name: &str,
) -> Option<String> {
    for (index, argument) in args.iter().enumerate() {
        if argument == name {
            return args.get(index + 1).cloned();
        }
    }
    return None;
}

/// Run the stand-in podman scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] === 'run') { ... } else if (args[0] === 'rm') { ... }
/// ```
fn podman_answer(args: &[String]) -> ExitCode {
    let is_run: bool = args.first().map(String::as_str) == Some("run");
    let is_remove: bool = args.first().map(String::as_str) == Some("rm");
    if is_run {
        if std::env::var("GATE_WRITE_EMPTY_ID").unwrap_or_default() == "1"
            && let Some(cid_file) = option_value(args, "--cidfile")
        {
            let _written: io::Result<()> = std::fs::write(cid_file, "  \n");
        } else if std::env::var("GATE_WRITE_ID").unwrap_or_else(|_| return "1".to_owned()) != "0"
            && let Some(cid_file) = option_value(args, "--cidfile")
        {
            let id: String = std::env::var("GATE_ID").unwrap_or_default();
            let _written: io::Result<()> = std::fs::write(cid_file, format!("{id}\n"));
        }
        if let Ok(text) = std::env::var("GATE_STDERR") {
            write_quietly(std::io::stderr(), text.as_bytes());
        }
        if let Ok(text) = std::env::var("GATE_STDOUT") {
            write_quietly(std::io::stdout(), text.as_bytes());
        }
        if std::env::var("GATE_IGNORE_TERM").unwrap_or_default() == "1" {
            ignore_sigterm();
        }
        if std::env::var("GATE_DESCENDANT").unwrap_or_default() == "1" {
            if let Ok(executable) = std::env::current_exe()
                && let Ok(child) = Command::new(executable)
                    .env("GATE_CHILD_DESCENDANT", "1")
                    .spawn()
            {
                // What:     `pid_file` names the file a test reads to find the descendant process number.
                // Why:      the parent exits at once, so the test needs another record of the child it left.
                // Gotcha:   `std::env::var` returns a `Result<String, VarError>`; `if let Ok` keeps the string.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const pidFile = process.env.GATE_CHILD_PID_FILE;
                // if (pidFile !== undefined) fs.writeFileSync(pidFile, String(child.pid));
                // ```
                if let Ok(pid_file) = std::env::var("GATE_CHILD_PID_FILE") {
                    // What:     `child_id` is the operating-system process number of the spawned descendant.
                    // Why:      the test reads it to tell this descendant from any other helper process.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const childId: number = child.pid;
                    // ```
                    let child_id: u32 = child.id();
                    // What:     `written` is the result of writing the descendant's process number to the named file.
                    // Why:      a refused write is ignored because the parent is a stand-in that must still exit.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const written: Promise<void> = fs.promises.writeFile(pidFile, `${childId}\n`);
                    // ```
                    let _written: io::Result<()> =
                        std::fs::write(pid_file, format!("{child_id}\n"));
                }
                // What:     `child` is the standard-library handle that owns no wait after this drop.
                // Why:      the parent exits on purpose and leaves the descendant running for the test to observe.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // child.unref();
                // ```
                drop(child);
            }
            return ExitCode::SUCCESS;
        }
        if std::env::var("GATE_OVERFLOW").unwrap_or_default() == "1" {
            let chunk: Vec<u8> = vec![b'a'; 1_048_576];
            for _ in 0..65 {
                write_quietly(std::io::stdout(), chunk.as_slice());
            }
            return wait_forever();
        }
        if std::env::var("GATE_HANG").unwrap_or_default() == "1"
            || std::env::var("GATE_IGNORE_TERM").unwrap_or_default() == "1"
        {
            return wait_forever();
        }
        if let Ok(code) = std::env::var("GATE_EXIT") {
            let parsed: u8 = code.parse().unwrap_or(0);
            return ExitCode::from(parsed);
        }
        return ExitCode::SUCCESS;
    }
    if is_remove {
        if std::env::var("GATE_RM_HANG").unwrap_or_default() == "1" {
            return wait_forever();
        }
        if let Ok(code) = std::env::var("GATE_RM_EXIT") {
            let parsed: u8 = code.parse().unwrap_or(0);
            return ExitCode::from(parsed);
        }
        return ExitCode::SUCCESS;
    }
    return ExitCode::SUCCESS;
}

/// Run the scripted command scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (scenario) { case 'print-stdout': ... }
/// ```
fn command_answer() -> ExitCode {
    let chosen: String = scenario();
    match chosen.as_str() {
        "print-stdout" => {
            write_quietly(std::io::stdout(), b"answered");
            return ExitCode::SUCCESS;
        }
        "print-stderr-exit-2" => {
            write_quietly(std::io::stderr(), b"refused\n");
            return ExitCode::from(2);
        }
        "hang" => return wait_forever(),
        "ignore-term-hang" => {
            ignore_sigterm();
            return wait_forever();
        }
        "signal-term" => {
            if let Some(pid) = rustix::process::Pid::from_raw(getpid().as_raw_pid()) {
                let _sent: Result<(), rustix::io::Errno> = kill_process(pid, Signal::TERM);
            }
            return wait_forever();
        }
        "print-lines-15-exit-3" => {
            let mut text: String = String::new();
            for line in 1..=15 {
                text.push_str(format!("line {line}\n").as_str());
            }
            write_quietly(std::io::stderr(), text.as_bytes());
            return ExitCode::from(3);
        }
        "both-streams-exit-2" => {
            write_quietly(std::io::stdout(), b"out\n");
            write_quietly(std::io::stderr(), b"err\n");
            return ExitCode::from(2);
        }
        "print-cwd" => {
            if let Ok(directory) = std::env::current_dir() {
                write_quietly(std::io::stdout(), directory.to_string_lossy().as_bytes());
            }
            return ExitCode::SUCCESS;
        }
        "print-env-marker" => {
            if let Ok(marker) = std::env::var("GATE_CHILD_MARKER") {
                write_quietly(std::io::stdout(), marker.as_bytes());
            }
            return ExitCode::SUCCESS;
        }
        "overflow-17mib" => {
            let chunk: Vec<u8> = vec![b'a'; 1_048_576];
            for _ in 0..17 {
                write_quietly(std::io::stdout(), chunk.as_slice());
            }
            return wait_forever();
        }
        _ => return ExitCode::SUCCESS,
    }
}

/// Start the stand-in in the role its environment names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// main();
/// ```
fn main() -> ExitCode {
    if std::env::var("GATE_CHILD_DESCENDANT").unwrap_or_default() == "1" {
        // What:     `GATE_CHILD_DESCENDANT_HOLD_MILLISECONDS` names how long a scripted descendant lives.
        // Why:      a test that proves the descendant was stopped can let a leaked one end by itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holdText = process.env.GATE_CHILD_DESCENDANT_HOLD_MILLISECONDS;
        // ```
        if let Ok(hold_text) = std::env::var("GATE_CHILD_DESCENDANT_HOLD_MILLISECONDS")
            // What:     `parse::<u64>()` reads unsigned 64-bit text; `u32` is its narrower sibling.
            // Why:      `std::thread::sleep` takes a `Duration` built from a broad millisecond count.
            // Gotcha:   the turbofish fixes the integer type; Rust has no implicit numeric coercion.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const milliseconds = Number(holdText);
            // ```
            && let Ok(milliseconds) = hold_text.parse::<u64>()
        {
            // What:     `from_millis` converts whole milliseconds into a `Duration` value.
            // Why:      the descendant stays alive long enough for a failing test to observe it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(milliseconds);
            // ```
            std::thread::sleep(Duration::from_millis(milliseconds));
            return ExitCode::SUCCESS;
        }
        return wait_forever();
    }
    if std::env::var("GATE_CHILD_PODMAN").unwrap_or_default() == "1" {
        let args: Vec<String> = std::env::args().skip(1).collect();
        append_argument_log(args.as_slice());
        return podman_answer(args.as_slice());
    }
    return command_answer();
}

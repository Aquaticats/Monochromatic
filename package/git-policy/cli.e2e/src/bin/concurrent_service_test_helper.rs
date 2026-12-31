//! What:
//!  A native stand-in for the commit service used by the concurrent scenario service controls.
//! Why:
//!  The real wrapper service is never run on this host;
//!  this helper accepts the same service mode words and options,
//!  records its launch in JSONL,
//!  writes the same stderr lines as the TypeScript capture,
//!  binds a Unix socket,
//!  and exits on `SIGTERM` or `SIGKILL`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the stand-in service fixture script used by the TypeScript reference capture
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser derive.
/// What:
///     `Parser` turns a struct's fields into a command-line parser (siblings `ValueEnum` and `Subcommand` describe values and modes).
/// Why:
///     The executable receives the three mode words and the four option pairs from one scenario service launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: process.argv.slice(2) });
/// ```
use clap::Parser;

/// Import the shared service constants.
/// What:
///     `FAULT_VARIABLE`,
/// `HELPER_FAIL_START_VARIABLE`,
/// `HELPER_NO_LISTEN_VARIABLE` and `HELPER_RECORD_DIRECTORY_VARIABLE` name the environment switches.
/// Why:
///     The helper reads the same names the lifecycle controls and captured fixture use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CLI_GIT_TEST_ONLY_SERVICE_FAULT
/// ```
use git_policy_cli_e2e::concurrent_service_model::{
    FAULT_VARIABLE,
    HELPER_FAIL_START_VARIABLE,
    HELPER_NO_LISTEN_VARIABLE,
    HELPER_RECORD_DIRECTORY_VARIABLE,
};

/// Import serde's Serialize derive for the JSONL event record.
/// What:
///     `Serialize` writes the fields of a struct in declaration order.
/// Why:
///     The captured event log has a fixed field order and field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ event, pid, words, journal, git, socket, instance, fault, env });
/// ```
use serde::Serialize;

/// Import filesystem append and removal calls.
/// What:
///     `OpenOptions` appends one JSONL line and `remove_file` takes over an old socket path.
/// Why:
///     A restart leaves the dead socket file behind and the new helper replaces it before binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(directory, 'events.jsonl'), line);
/// unlinkSync(socket);
/// ```
use std::fs::{
    OpenOptions,
    remove_file,
};

/// Import standard I/O writers.
/// What:
///     `Write` adds `writeln!` for stderr and the event file (siblings `Read` and `BufRead` read streams).
/// Why:
///     The started,
/// fault and refusal lines go to standard error for the service log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line + '\n');
/// ```
use std::io::{
    self,
    Write,
};

/// Import the Unix domain socket listener.
/// What:
///     `UnixListener` binds a filesystem socket and accepts connections (siblings `TcpListener` uses network addresses).
/// Why:
///     The `listening` probe connects to this socket path when checking that the helper started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createServer().listen(socket);
/// ```
use std::os::unix::net::UnixListener;

/// Import owned path buffers.
/// What:
///     `PathBuf` owns each parsed path option (siblings `Path` borrowed and `String` UTF-8 text).
/// Why:
///     Clap parses the journal,
/// Git and socket path options into owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journal = option('--journal');
/// ```
use std::path::PathBuf;

/// Import the exit status type.
/// What:
///     `ExitCode` is the process's final status value (siblings `i32` raw code and `()` no code).
/// Why:
///     A refusal exits with status 3 while a clean stop exits with success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(3);
/// ```
use std::process::ExitCode;

/// Import atomic flag operations for the signal handler and main loop.
/// What:
///     `AtomicBool` is a thread-safe boolean and `Ordering::SeqCst` synchronizes its reads and writes.
/// Why:
///     The `SIGTERM` handler only raises a flag and the main loop records the stop and exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => { stopping = true; });
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Import the pause between nonblocking accept or stop-flag looks.
/// What:
///     `Duration` is a time span (siblings `Instant` a clock mark and `u64` a plain count).
/// Why:
///     The helper polls its stop flag every five milliseconds so no thread is blocked for a signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, 5));
/// ```
use std::time::Duration;

/// Import the signal number type for the SIGTERM constant.
/// What:
///     `Signal::TERM` names the stop signal the fixture sends before a forced kill.
/// Why:
///     The C signal function takes the raw OS signal number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', handler);
/// ```
use rustix::process::Signal;

/// What:
///  The signal number of `SIGTERM` from the operating system constants.
/// Why:
///  The handler installation uses the raw number and never a hard-coded platform value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGTERM = os.constants.signals.SIGTERM;
/// ```
const SIGTERM_NUMBER: i32 = Signal::TERM.as_raw();

/// What:
///  Whether the helper received `SIGTERM` and should record its stop and exit.
/// Why:
///  The signal handler may only touch an atomic and the main loop records the JSONL stop event safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stopRequested = false;
/// ```
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

// What: The C signal installation function linked from the platform C library.
// Why:  The standard library exposes no portable signal handler installer and no extra crate is in this manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', requestStop);
// ```
unsafe extern "C" {
    /// Install `handler` for `signal` and return the previous handler value.
    fn signal(
        signal_number: i32,
        handler: extern "C" fn(i32),
    ) -> usize;
}

/// What:
///  The `SIGTERM` signal handler.
/// Why:
///  It sets only the atomic flag;
///  all allocation and file writing stays in the main loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestStop() { stopRequested = true; }
/// ```
extern "C" fn request_stop(_signal_number: i32) {
    STOP_REQUESTED.store(true, Ordering::SeqCst);
}

/// What:
///  The parsed service mode words and options of one helper launch.
/// Why:
///  The same arguments the TypeScript fixture passes select the helper's socket,
///  journal,
///  Git path and instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arguments = { words: string[]; journal: string; git: string; socket: string; instance: string };
/// ```
#[derive(Parser)]
struct Arguments {
    /// The three leading service mode words.
    #[arg(value_name = "MODE_WORD", num_args = 3)]
    mode_words: Vec<String>,
    /// Journal directory option passed as `--journal`.
    #[arg(long)]
    journal: PathBuf,
    /// Git path option passed as `--git`.
    #[arg(long)]
    git: PathBuf,
    /// Unix socket path option passed as `--path`.
    #[arg(long)]
    path: PathBuf,
    /// Worktree instance option passed as `--instance`.
    #[arg(long)]
    instance: String,
}

/// What:
///  One JSONL event line recorded in the helper record directory.
/// Why:
///  Lifecycle tests compare the exact launch words,
///  paths,
///  fault and selected environment with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { event, pid, words, journal, git, socket, instance, fault, env }
/// ```
#[derive(Serialize)]
struct HelperEvent<'reference> {
    /// The event name:
    /// `start`,
    /// `listening` or `stop`.
    event: &'reference str,
    /// The helper process number.
    pid: u32,
    /// The three service mode words.
    words: &'reference [String],
    /// The journal directory text.
    journal: String,
    /// The Git path text.
    git: String,
    /// The socket path text.
    socket: String,
    /// The worktree instance name.
    instance: String,
    /// The armed fault point,
    /// absent when none is set.
    fault: Option<String>,
    /// Selected environment entries sorted by variable name.
    env: Vec<(String, String)>,
}

/// What:
///  Read one environment variable as text when it is set.
/// Why:
///  The helper records only selected variables and treats unset ones as absent rather than empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env[name] ?? null
/// ```
fn environment_text(name: &str) -> Option<String> {
    return std::env::var(name).ok();
}

/// What:
///  Whether a named environment switch equals `1`.
/// Why:
///  Startup-failure and no-listen controls use the same explicit switch spelling as the TypeScript stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env[name] === '1'
/// ```
fn environment_flag(name: &str) -> bool {
    // What: `std::env::var(name)` returns `Ok(String)` or `Err(VarError)`, and `is_ok_and` tests a present value.
    // Why:  An unset or non-UTF-8 switch leaves the helper in its normal mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env[name] === '1';
    // ```
    return std::env::var(name).is_ok_and(|value| return value == "1");
}

/// What:
///  Append one event line to `<record directory>/events.jsonl` when a record directory is set.
/// Why:
///  Captures and Rust controls read back launch order,
///  arguments,
///  fault and selected environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (directory) appendFileSync(join(directory, 'events.jsonl'), JSON.stringify(event) + '\n');
/// ```
fn record_event(
    event: &str,
    arguments: &Arguments,
    fault: Option<&str>,
) {
    let Some(directory) = environment_text(HELPER_RECORD_DIRECTORY_VARIABLE) else {
        return;
    };
    let selected_names: [&str; 4] = [
        HELPER_FAIL_START_VARIABLE,
        HELPER_RECORD_DIRECTORY_VARIABLE,
        "HOME",
        "PATH",
    ];
    let mut selected: Vec<(String, String)> = Vec::new();
    for name in selected_names {
        if let Some(value) = environment_text(name) {
            selected.push((name.to_owned(), value));
        }
    }
    selected.sort_by(|left, right| return left.0.cmp(&right.0));
    let record: HelperEvent<'_> = HelperEvent {
        event,
        pid: std::process::id(),
        words: &arguments.mode_words,
        journal: arguments.journal.to_string_lossy().into_owned(),
        git: arguments.git.to_string_lossy().into_owned(),
        socket: arguments.path.to_string_lossy().into_owned(),
        instance: arguments.instance.clone(),
        fault: fault.map(str::to_owned),
        env: selected,
    };
    let Ok(line) = serde_json::to_string(&record) else {
        return;
    };
    let path: PathBuf = PathBuf::from(directory).join("events.jsonl");
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    // What: `writeln!(file, "{line}")` writes the serialized JSON followed by a newline.
    // Why:  One JSON value per line lets controls read events in order without a JSON array wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(path, JSON.stringify(record) + '\n');
    // ```
    let _written: io::Result<()> = writeln!(file, "{line}");
}

/// What:
///  Write one diagnostic line to standard error and flush it.
/// Why:
///  The service log is captured from standard error and a startup failure must be readable before exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line + '\n');
/// ```
fn write_stderr_line(line: &str) {
    let mut stderr = io::stderr();
    let _written: io::Result<()> = writeln!(stderr, "{line}");
    let _flushed: io::Result<()> = stderr.flush();
}

/// What:
///  Install the SIGTERM handler that raises the stop flag.
/// Why:
///  The fixture's polite stop sends SIGTERM and records a stop event before the helper exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', requestStop);
/// ```
fn install_sigterm_handler() {
    // SAFETY:
    // `signal` receives a valid signal number and a function with the C calling convention that touches only an atomic.
    // The return value is the previous handler and is not used.
    let _previous: usize = unsafe { signal(SIGTERM_NUMBER, request_stop) };
}

/// What:
///  Wait for the next loop turn without blocking a signal handler.
/// Why:
///  The nonblocking listener and the stop flag are polled at the same five-millisecond cadence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, 5));
/// ```
fn pause_briefly() {
    std::thread::sleep(Duration::from_millis(5));
}

/// What:
///  Serve accepted connections by closing them and watch for the stop flag.
/// Why:
///  The `listening` probe connects and disconnects;
///  draining accepted connections keeps the backlog clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createServer((connection) => connection.end()).listen(socket);
/// ```
fn serve(
    listener: UnixListener,
    arguments: &Arguments,
    fault: Option<&str>,
) -> ExitCode {
    let _nonblocking: io::Result<()> = listener.set_nonblocking(true);
    record_event("listening", arguments, fault);
    loop {
        if STOP_REQUESTED.swap(false, Ordering::SeqCst) {
            record_event("stop", arguments, fault);
            return ExitCode::SUCCESS;
        }
        match listener.accept() {
            Ok((connection, _address)) => {
                // What: `drop(connection)` closes the accepted stream immediately.
                // Why:  The listening probe only checks the connection and then destroys its side.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // connection.end();
                // ```
                drop(connection);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => pause_briefly(),
            Err(_other) => pause_briefly(),
        }
    }
}

/// What:
///  Stay alive without binding a socket until the stop flag is raised.
/// Why:
///  The start-deadline control needs a live process that never listens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!stopping) await sleep(5);
/// ```
fn stay_without_listening(
    arguments: &Arguments,
    fault: Option<&str>,
) -> ExitCode {
    loop {
        if STOP_REQUESTED.swap(false, Ordering::SeqCst) {
            record_event("stop", arguments, fault);
            return ExitCode::SUCCESS;
        }
        pause_briefly();
    }
}

/// What:
///  Parse one service launch and run the helper's recorded behavior.
/// Why:
///  This is the executable entry point named `concurrent_service_test_helper`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level stand-in service script
/// ```
fn main() -> ExitCode {
    let arguments: Arguments = Arguments::parse();
    let fault: Option<String> = environment_text(FAULT_VARIABLE);
    record_event("start", &arguments, fault.as_deref());
    write_stderr_line(&format!(
        "context-service: started instance={} journal={} git={} socket={}",
        arguments.instance,
        arguments.journal.display(),
        arguments.git.display(),
        arguments.path.display()
    ));
    if let Some(point) = fault.as_deref() {
        write_stderr_line(&format!("context-service: fault={point}"));
    }
    if environment_flag(HELPER_FAIL_START_VARIABLE) {
        write_stderr_line("context-service: refusing start");
        return ExitCode::from(3);
    }
    install_sigterm_handler();
    if environment_flag(HELPER_NO_LISTEN_VARIABLE) {
        return stay_without_listening(&arguments, fault.as_deref());
    }
    if arguments.path.exists() {
        let _removed: io::Result<()> = remove_file(&arguments.path);
    }
    let listener: UnixListener = match UnixListener::bind(&arguments.path) {
        Ok(bound) => bound,
        Err(error) => {
            write_stderr_line(&format!("context-service: listen error {error}"));
            return ExitCode::from(3);
        }
    };
    return serve(listener, &arguments, fault.as_deref());
}

//! A private `speech-dispatcher` that records what a client asked it to say.
//!
//! Speech is captured for assertions without a sound card and without touching the host's
//!  speech server or configuration:
//!  each `SpeechCapture` owns a directory under `XDG_RUNTIME_DIR` with its own `speechd.conf`,
//!  an empty module directory,
//!  a private socket,
//!  and an event log written by the hidden recording module in this same binary.
//! Clients receive the server's `SPEECHD_ADDRESS`;
//!  [`SpeechCapture::read_since`] returns the recorded utterances after a sequence number once
//!  speech has been quiet for the requested time.
//!
//! `speech-dispatcher` runs under the hidden supervisor process because its AppArmor profile
//!  clears a parent-death signal at exec;
//!  the supervisor ends it when the session process dies,
//!  including on `SIGKILL`.
//! The recording module sets its own parent-death signal inside its process so it ends with
//!  `speech-dispatcher`.

/// Imports the standard child-process type for `speech-dispatcher`'s supervisor.
use std::process::{
    Child,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports owned paths for the private speech directory and its files.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the owned descriptor for the supervision pipe's write end.
use std::os::fd::OwnedFd;

/// Imports `PermissionsExt` for testing whether a helper path is executable.
use std::os::unix::fs::PermissionsExt;

/// Imports `DirBuilderExt` for the private mode of the session directory.
use std::os::unix::fs::DirBuilderExt;

/// Imports the sequences and shared file handle for concurrent readers and the module.
use std::fs::DirBuilder;

/// Imports `AtomicU64` for collision-free private directory names across tests.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Imports `HashMap` for assembling message events by sequence number.
use std::collections::HashMap;

/// Imports the duration and instant types for quiet waits and startup bounds.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports structured logging for helper shutdown warnings.
use tracing::{
    info,
    warn,
};

/// Imports the time-bounded startup constant.
use crate::bus_step_bound::BUS_STEP_BOUND;

/// Imports the shared helper supervisor entry points.
use crate::helper_process_lifetime::{
    SUPERVISOR_ARGUMENT,
    supervision_pipe,
    supervisor_program,
};

/// Imports the shared module configuration and hidden-mode marker.
use crate::{
    registry_daemon::{
        end_process,
        receive_helper_pid,
        stop_supervisor,
    },
    speech_record_log::{
        SpeechLogEvent,
        parse_event_line,
    },
    speech_recording_module::{
        HOLD_MILLISECONDS_PER_CHARACTER,
        MAXIMUM_HOLD_MILLISECONDS,
        MINIMUM_HOLD_MILLISECONDS,
        SPEECH_RECORDING_MODULE_VARIABLE,
        recording_module_configuration_text,
    },
};

/// The system speech server executable's name.
///
/// What:
///      `pub const SPEECH_DISPATCHER_NAME: &str = "speech-dispatcher";`.
/// Why:
///       Every startup failure names the helper the session could not start or lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_NAME = 'speech-dispatcher';
/// ```
pub const SPEECH_DISPATCHER_NAME: &str = "speech-dispatcher";

/// The hidden module's display name in errors and documentation.
///
/// What:
///      `pub const SPEECH_RECORDING_MODULE_NAME: &str = "speech recording module";`.
/// Why:
///       An exited module is reported by its role rather than only by a process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_RECORDING_MODULE_NAME = 'speech recording module';
/// ```
pub const SPEECH_RECORDING_MODULE_NAME: &str = "speech recording module";

/// Standard directories searched after `PATH` for `speech-dispatcher`.
///
/// What:
///      `const SPEECH_DISPATCHER_DIRECTORIES: [&str; 4] = [...]`.
///  The common Linux install locations for the server binary.
/// Why:
///       A service or test process may have a minimal `PATH` that omits `/usr/bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_DIRECTORIES = ['/usr/bin', '/usr/local/bin', '/usr/libexec', '/usr/lib'];
/// ```
const SPEECH_DISPATCHER_DIRECTORIES: [&str; 4] =
    ["/usr/bin", "/usr/local/bin", "/usr/libexec", "/usr/lib"];

/// How often startup and quiet checks poll their state.
///
/// What:
///      `const POLL_INTERVAL: Duration = Duration::from_millis(10);`.
/// Why:
///       Short enough that startup and quiet detection finish promptly without spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How much silence after a newer message's begin still counts as an interruption.
///
/// What:
///      `const INTERRUPTION_WINDOW: Duration = Duration::from_millis(500);`.
/// Why:
///       `speech-dispatcher` sends only `STOP` to an output module for both a replaced message
///  and a cancelled one;
///  the speak thread sends the replacing message immediately after the stop report,
///  so a new begin within this window identifies an interruption while a later unrelated
///  message remains a cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INTERRUPTION_WINDOW_MS = 500;
/// ```
const INTERRUPTION_WINDOW: Duration = Duration::from_millis(500);

/// Produces collision-free private speech directory names across concurrent tests.
static SPEECH_CAPTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// What happened to one recorded utterance.
///
/// What:
///      `pub enum SpeechOutcome { Spoken, Interrupted, Cancelled }`.
///  `Spoken` reached its natural end,
///  `Interrupted` was stopped while a newer utterance began right after,
///  and `Cancelled` was stopped without a replacement before the quiet window ended.
/// Why:
///       Tests distinguish a complete announcement from one cut short by a newer utterance
///  or by a cancel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechOutcome = 'spoken' | 'interrupted' | 'cancelled';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechOutcome {
    /// The utterance reached its natural end.
    Spoken,
    /// The utterance was stopped and another utterance began immediately after.
    Interrupted,
    /// The utterance was stopped and no utterance replaced it within the interruption window.
    Cancelled,
}

/// One recorded utterance as a caller reads it.
///
/// What:
///      `pub struct SpeechRecord { pub sequence: u64, pub text: String, pub outcome: SpeechOutcome }`.
/// Why:
///       A caller compares the spoken text and its fate against the expected screen-reader output,
///  and uses the sequence number to read only newer speech next time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechRecord = { sequence: number; text: string; outcome: SpeechOutcome };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRecord {
    /// Monotonic message number assigned by the recording module.
    pub sequence: u64,
    /// The text a client asked to speak,
    /// cleaned of speech-dispatcher markup.
    pub text: String,
    /// Whether the utterance finished,
    ///  was interrupted,
    ///  or was cancelled.
    pub outcome: SpeechOutcome,
}

/// One message's begin and optional end or stop from the event log.
///
/// What:
///      `struct CapturedMessage { ... }`.
///  Internal assembly record before it becomes a [`SpeechRecord`].
/// Why:
///       The module writes begin and end or stop as separate lines,
///  and the reader joins them by sequence number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedMessage = { sequence: number; text: string; startedMs: number; finish?: { kind: 'end' | 'stop'; atMs: number } };
/// ```
#[derive(Debug)]
struct CapturedMessage {
    /// Message number.
    sequence: u64,
    /// Spoken text.
    text: String,
    /// Wall-clock begin time in Unix milliseconds.
    started_ms: u64,
    /// Natural end or stop time,
    /// absent while the message is still active.
    finished: Option<MessageFinish>,
}

/// How a captured message stopped.
///
/// What:
///      `enum MessageFinish { End(u64), Stop(u64) }` with the stop time in Unix milliseconds.
/// Why:
///       The two endings have different outcome handling at read time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MessageFinish = { kind: 'end'; atMs: number } | { kind: 'stop'; atMs: number };
/// ```
#[derive(Debug)]
enum MessageFinish {
    /// Natural end at this Unix-millisecond time.
    End(u64),
    /// Stop at this Unix-millisecond time.
    Stop(u64),
}

/// A running private `speech-dispatcher` and its recording module.
///
/// What:
///      `pub struct SpeechCapture { ... }`.
///  Owns the private directory,
///  the supervised `speech-dispatcher` process,
///  the supervision pipe's write end,
///  and the process numbers of the server and module.
/// Why:
///       Dropping the value ends every helper and removes the private directory,
///  and while it lives it gives the client address and reads the recorded speech.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SpeechCapture {
///   directory: string; socketPath: string; recordFile: string; address: string;
///   supervisor: ChildProcess; control: FileDescriptor | null; dispatcherPid: number; modulePid: number;
/// }
/// ```
pub struct SpeechCapture {
    /// Private directory under `XDG_RUNTIME_DIR` holding the config,
    ///  socket,
    ///  logs,
    ///  and record file.
    directory: PathBuf,
    /// Private `speech-dispatcher` socket path.
    socket_path: PathBuf,
    /// Append-only event log written by the recording module.
    record_file: PathBuf,
    /// Value a client sets in `SPEECHD_ADDRESS`.
    address: String,
    /// Supervisor process that ends `speech-dispatcher` with the session.
    supervisor: Child,
    /// Write end of the supervision pipe;
    ///  closing it tells the supervisor to stop its helper.
    control: Option<OwnedFd>,
    /// Process number of the supervised `speech-dispatcher`.
    dispatcher_pid: u32,
    /// Process number of the recording module reported in the log's ready line.
    module_pid: u32,
    /// Whether cleanup already ran.
    stopped: bool,
}

/// Finding the host's `speech-dispatcher` executable.
///
/// What:
///      `pub fn find_speech_dispatcher() -> Result<PathBuf>`.
///  Searches each `PATH` directory and then the standard directories.
/// Why:
///       The server comes from the host,
///  as `dbus-daemon` and `at-spi2-registryd` do.
///
/// # Errors
///
/// Fails with a message naming `speech-dispatcher` when no executable is found.
pub fn find_speech_dispatcher() -> Result<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(search_path) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&search_path) {
            candidates.push(directory.join(SPEECH_DISPATCHER_NAME));
        }
    }
    for directory in SPEECH_DISPATCHER_DIRECTORIES {
        candidates.push(Path::new(directory).join(SPEECH_DISPATCHER_NAME));
    }
    for candidate in &candidates {
        if is_executable_file(candidate) {
            return Ok(candidate.clone());
        }
    }
    bail!(
        "{SPEECH_DISPATCHER_NAME} was not found on PATH or in {}",
        SPEECH_DISPATCHER_DIRECTORIES.join(", "),
    )
}

/// Answers whether `path` names an executable regular file.
///
/// What:
///      `fn is_executable_file(path: &Path) -> bool`.
/// Why:
///       A directory named like the helper is not runnable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   const info = statSync(path); return info.isFile() && (info.mode & 0o111) !== 0;
/// }
/// ```
fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    return metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0;
}

/// Returns the current wall-clock time in Unix milliseconds.
///
/// What:
///      `fn current_unix_milliseconds() -> u64`.
/// Why:
///       Event times in the log and quiet checks use the same cross-process clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowMs(): number { return Date.now(); }
/// ```
fn current_unix_milliseconds() -> u64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|_error| return Duration::ZERO);
    return u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX);
}

/// Quotes a path for a DotConf configuration value.
///
/// What:
///      `fn dotconf_quoted(text: &str) -> String`.
///  Wraps `text` in double quotes with backslashes and quotes escaped.
/// Why:
///       Configuration paths are separate from the configuration's syntax,
///  so an unusual runtime path must not split the line or start a new option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dotconfQuoted(text: string): string {
///   return '"' + text.replaceAll('\\\\', '\\\\\\\\').replaceAll('"', '\\\\"') + '"';
/// }
/// ```
fn dotconf_quoted(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    return format!("\"{escaped}\"");
}

/// Builds the private `speechd.conf` text.
///
/// What:
///      `fn speech_dispatcher_configuration(...) -> String`.
///  Names only the recording module,
///  the private socket,
///  the private log directory,
///  and no other module or include.
/// Why:
///       The server must never read the host's configuration,
///  start a host module,
///  or sound an audio device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function speechdConfig(paths): string { return `...`; }
/// ```
fn speech_dispatcher_configuration(
    socket_path: &Path,
    module_program: &Path,
    module_configuration: &Path,
    log_directory: &Path,
) -> String {
    return format!(
        "CommunicationMethod {communication}\n\
         SocketPath {socket}\n\
         DefaultModule {module_name}\n\
         AddModule {module_name} {module_program} {module_config}\n\
         LogDir {log_dir}\n\
         LogLevel 1\n\
         Timeout 0\n\
         DisableAutoSpawn\n",
        communication = dotconf_quoted("unix_socket"),
        socket = dotconf_quoted(&socket_path.display().to_string()),
        module_name = dotconf_quoted("recorder"),
        module_program = dotconf_quoted(&module_program.display().to_string()),
        module_config = dotconf_quoted(&module_configuration.display().to_string()),
        log_dir = dotconf_quoted(&log_directory.display().to_string()),
    );
}

/// Writes one text file with context naming its path.
///
/// What:
///      `fn write_text_file(path: &Path, text: &str) -> Result<()>`.
/// Why:
///       Configuration and log files share the same failure message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTextFile(path: string, text: string): void { writeFileSync(path, text); }
/// ```
fn write_text_file(
    path: &Path,
    text: &str,
) -> Result<()> {
    return std::fs::write(path, text)
        .with_context(|| format!("writing private speech file {}", path.display()));
}

/// Answers whether a process number names a live,
///  non-zombie process.
///
/// What:
///      `fn process_is_running(pid: u32) -> bool`.
/// Why:
///       A module that exited is an error that names it,
///  even if its parent has not reaped the zombie yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsRunning(pid: number): boolean {
///   const stat = readFileSync(`/proc/${pid}/stat`, 'utf8'); // catch -> false
///   return !/ Z /.test(stat); // state is the first field after the closing ') '
/// }
/// ```
fn process_is_running(pid: u32) -> bool {
    let path = format!("/proc/{pid}/stat");
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some((_name, rest)) = content.rsplit_once(") ") else {
        return false;
    };
    let state = rest.chars().next();
    return !matches!(state, Some('Z') | Some('X'));
}

/// Parses all complete lines of the event log.
///
/// What:
///      `fn parse_complete_events(content: &str) -> Result<Vec<SpeechLogEvent>>`.
///  A trailing partial line without a newline is ignored because the module may be mid-write.
/// Why:
///       The reader polls the file while the module appends,
///  so a half-written final line must not fail the read.
///
/// # Errors
///
/// Fails on a complete line that does not match the event format.
fn parse_complete_events(content: &str) -> Result<Vec<SpeechLogEvent>> {
    let Some(last_newline) = content.rfind('\n') else {
        return Ok(Vec::new());
    };
    let complete = &content[..=last_newline];
    let mut events = Vec::new();
    for line in complete.lines() {
        let event = parse_event_line(line)
            .map_err(|message| anyhow::anyhow!("parsing speech record log: {message}"))?;
        events.push(event);
    }
    return Ok(events);
}

/// Reads and parses the complete event lines currently in the log file.
///
/// What:
///      `fn read_log_events(path: &Path) -> Result<Vec<SpeechLogEvent>>`.
/// Why:
///       Startup and quiet polling both read the same append-only file.
///
/// # Errors
///
/// Fails when the file cannot be read or a complete line is malformed.
fn read_log_events(path: &Path) -> Result<Vec<SpeechLogEvent>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("reading speech record log {}", path.display()))?;
    return parse_complete_events(&content);
}

/// Joins begin,
///  end,
///  and stop events into messages sorted by sequence number.
///
/// What:
///      `fn assemble_messages(events: &[SpeechLogEvent]) -> Result<Vec<CapturedMessage>>`.
/// Why:
///       The outcome calculation needs each message's text,
///  start time,
///  and stop time together.
///
/// # Errors
///
/// Fails on an end or stop without a matching begin.
fn assemble_messages(events: &[SpeechLogEvent]) -> Result<Vec<CapturedMessage>> {
    let mut by_sequence: HashMap<u64, CapturedMessage> = HashMap::new();
    for event in events {
        match event {
            SpeechLogEvent::Ready {
                ..
            } => {}
            SpeechLogEvent::Begin {
                sequence,
                at_ms,
                text,
            } => {
                by_sequence.insert(
                    *sequence,
                    CapturedMessage {
                        sequence: *sequence,
                        text: text.clone(),
                        started_ms: *at_ms,
                        finished: None,
                    },
                );
            }
            SpeechLogEvent::End {
                sequence,
                at_ms,
            } => {
                let message = by_sequence
                    .get_mut(sequence)
                    .with_context(|| format!("speech log end for unknown sequence {sequence}"))?;
                message.finished = Some(MessageFinish::End(*at_ms));
            }
            SpeechLogEvent::Stop {
                sequence,
                at_ms,
            } => {
                let message = by_sequence
                    .get_mut(sequence)
                    .with_context(|| format!("speech log stop for unknown sequence {sequence}"))?;
                message.finished = Some(MessageFinish::Stop(*at_ms));
            }
        }
    }
    let mut messages: Vec<CapturedMessage> = by_sequence.into_values().collect();
    messages.sort_by_key(|message| return message.sequence);
    return Ok(messages);
}

/// Builds public records for messages after `after_sequence` and reports whether any is active.
///
/// What:
///      `fn records_from_messages(messages: &[CapturedMessage], after_sequence: u64) -> (Vec<SpeechRecord>, bool)`.
/// Why:
///       A stopped message becomes `Interrupted` when a newer message starts within
///  [`INTERRUPTION_WINDOW`],
///  and `Cancelled` otherwise;
///  an unterminated message keeps the read from reporting quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordsFromMessages(messages, after): [SpeechRecord[], boolean] { ... }
/// ```
fn records_from_messages(
    messages: &[CapturedMessage],
    after_sequence: u64,
) -> (Vec<SpeechRecord>, bool) {
    let mut records = Vec::new();
    let mut active = false;
    for (index, message) in messages.iter().enumerate() {
        let outcome = match message.finished {
            None => {
                active = true;
                continue;
            }
            Some(MessageFinish::End(_at_ms)) => SpeechOutcome::Spoken,
            Some(MessageFinish::Stop(at_ms)) => {
                let replaced_in_time = messages
                    .iter()
                    .skip(index + 1)
                    .find(|candidate| return candidate.sequence > message.sequence)
                    .is_some_and(|next| {
                        let gap = next.started_ms.saturating_sub(at_ms);
                        return next.started_ms >= at_ms
                            && gap <= INTERRUPTION_WINDOW.as_millis() as u64;
                    });
                if replaced_in_time {
                    SpeechOutcome::Interrupted
                } else {
                    SpeechOutcome::Cancelled
                }
            }
        };
        if message.sequence <= after_sequence {
            continue;
        }
        records.push(SpeechRecord {
            sequence: message.sequence,
            text: message.text.clone(),
            outcome,
        });
    }
    return (records, active);
}

/// Starting,
/// checking,
/// and stopping the private speech server.
impl SpeechCapture {
    /// Starts a private `speech-dispatcher` found on this host.
    ///
    /// What:
    ///      `pub fn start() -> Result<Self>`.
    ///  Finds `speech-dispatcher` and this binary's hidden recording module,
    ///  then starts the private server.
    /// Why:
    ///       This is the entry point a session or test calls.
    ///
    /// # Errors
    ///
    /// Fails when either helper is missing or the private server does not become ready.
    pub fn start() -> Result<Self> {
        let dispatcher = find_speech_dispatcher()?;
        let module_program =
            supervisor_program().context("locating the speech recording module executable")?;
        return Self::start_with_programs(&dispatcher, &module_program);
    }

    /// Starts the private server with the given helper programs.
    ///
    /// What:
    ///      `pub(crate) fn start_with_programs(dispatcher_program: &Path, module_program: &Path) -> Result<Self>`.
    ///  Tests pass a missing or immediately exiting program to check each error names its helper.
    /// Why:
    ///       Keeps the test seam beside the production start without exposing it in the CLI.
    ///
    /// # Errors
    ///
    /// Fails when a program is missing or not executable,
    ///  when creating the private directory or files fails,
    ///  or when the server or module does not report ready.
    pub(crate) fn start_with_programs(
        dispatcher_program: &Path,
        module_program: &Path,
    ) -> Result<Self> {
        if !is_executable_file(dispatcher_program) {
            bail!(
                "{SPEECH_DISPATCHER_NAME} was not found or is not executable at {}",
                dispatcher_program.display(),
            );
        }
        if !is_executable_file(module_program) {
            bail!(
                "the {SPEECH_RECORDING_MODULE_NAME} executable was not found or is not executable at {}",
                module_program.display(),
            );
        }
        let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).context(
            "XDG_RUNTIME_DIR is not set; the private speech socket needs the per-user runtime directory",
        )?;
        let sequence = SPEECH_CAPTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let directory = runtime_directory.join(format!(
            "monochromatic-nested-wayland-session-speech-{}-{sequence}",
            std::process::id(),
        ));
        DirBuilder::new()
            .mode(0o700)
            .create(&directory)
            .with_context(|| {
                return format!("creating private speech directory {}", directory.display());
            })?;
        let result = Self::start_in_directory(&directory, dispatcher_program, module_program);
        if result.is_err()
            && let Err(error) = std::fs::remove_dir_all(&directory)
        {
            warn!(
                %error,
                path = %directory.display(),
                "failed to remove the private speech directory after a startup error",
            );
        }
        return result;
    }

    /// Prepares the private files,
    ///  spawns the supervised server,
    ///  and waits for the module and socket.
    ///
    /// What:
    ///      `fn start_in_directory(directory: &Path, dispatcher_program: &Path, module_program: &Path) -> Result<Self>`.
    /// Why:
    ///       Keeps all startup steps in one place so a single error path cleans the directory.
    ///
    /// # Errors
    ///
    /// Fails on file creation,
    ///  spawning the supervisor,
    ///  reading its process-number line,
    ///  or waiting for readiness.
    fn start_in_directory(
        directory: &Path,
        dispatcher_program: &Path,
        module_program: &Path,
    ) -> Result<Self> {
        let config_directory = directory.join("config");
        let config_home = directory.join("config-home");
        let data_home = directory.join("data");
        let cache_home = directory.join("cache");
        let state_home = directory.join("state");
        let home = directory.join("home");
        let log_directory = directory.join("log");
        let module_directory = directory.join("no-modules");
        let runtime_directory = directory.join("runtime");
        for path in [
            &config_directory,
            &config_home,
            &data_home,
            &cache_home,
            &state_home,
            &home,
            &log_directory,
            &module_directory,
            &runtime_directory,
        ] {
            std::fs::create_dir_all(path).with_context(|| {
                return format!("creating private speech subdirectory {}", path.display());
            })?;
        }
        // speech-dispatcher 0.12.1 always adds fallback modules named sd_espeak-ng and sd_dummy
        // even when AddModule is configured, and sends INIT to them before ignoring SIGPIPE.
        // A missing fallback closes its pipe at once and can kill the server with SIGPIPE 141;
        // symlinks to cat keep each fallback pipe open long enough for the load to fail cleanly.
        // See doc/troubleshooting/speech-dispatcher-output-module-has-no-cancel-and-forces-fallback-modules.md.
        for fallback_name in ["sd_espeak-ng", "sd_dummy"] {
            let fallback_path = module_directory.join(fallback_name);
            std::os::unix::fs::symlink("/bin/cat", &fallback_path).with_context(|| {
                return format!(
                    "creating the fallback module symlink {}",
                    fallback_path.display(),
                );
            })?;
        }
        let socket_path = directory.join("speechd.sock");
        let record_file = directory.join("records.log");
        write_text_file(&record_file, "")?;
        let module_configuration = directory.join("recorder.conf");
        write_text_file(
            &module_configuration,
            &recording_module_configuration_text(
                &record_file,
                MINIMUM_HOLD_MILLISECONDS,
                HOLD_MILLISECONDS_PER_CHARACTER,
                MAXIMUM_HOLD_MILLISECONDS,
            ),
        )?;
        let dispatcher_configuration = config_directory.join("speechd.conf");
        write_text_file(
            &dispatcher_configuration,
            &speech_dispatcher_configuration(
                &socket_path,
                module_program,
                &module_configuration,
                &log_directory,
            ),
        )?;
        let (read_end, write_end) = supervision_pipe()?;
        let supervisor_executable = supervisor_program()
            .context("locating the session executable for the speech-dispatcher supervisor")?;
        let mut command = Command::new(&supervisor_executable);
        command
            .arg(SUPERVISOR_ARGUMENT)
            .arg(dispatcher_program)
            .arg("--run-single")
            .arg("--config-dir")
            .arg(&config_directory)
            .arg("--module-dir")
            .arg(&module_directory)
            .arg("--socket-path")
            .arg(&socket_path)
            .arg("--log-dir")
            .arg(&log_directory)
            .arg("--log-level")
            .arg("1")
            .arg("--timeout")
            .arg("0")
            .arg("--pid-file")
            .arg(directory.join("speech-dispatcher.pid"))
            .env("XDG_RUNTIME_DIR", &runtime_directory)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &config_home)
            .env("XDG_DATA_HOME", &data_home)
            .env("XDG_CACHE_HOME", &cache_home)
            .env("XDG_STATE_HOME", &state_home)
            .env_remove("SPEECHD_ADDRESS")
            .env_remove("SPEECHD_PORT")
            .env(SPEECH_RECORDING_MODULE_VARIABLE, "1")
            .stdin(Stdio::from(read_end))
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut supervisor = command.spawn().with_context(|| {
            return format!(
                "starting the supervisor for {SPEECH_DISPATCHER_NAME} from {}",
                dispatcher_program.display(),
            );
        })?;
        let stdout: ChildStdout = supervisor
            .stdout
            .take()
            .context("the speech-dispatcher supervisor did not expose its stdout")?;
        let address = format!("unix_socket:{}", socket_path.display());
        let mut capture = Self {
            directory: directory.to_path_buf(),
            socket_path,
            record_file,
            address,
            supervisor,
            control: Some(write_end),
            dispatcher_pid: 0,
            module_pid: 0,
            stopped: false,
        };
        let dispatcher_pid = receive_helper_pid(
            stdout,
            &mut capture.supervisor,
            &mut capture.control,
            SPEECH_DISPATCHER_NAME,
        )
        .with_context(|| {
            return format!(
                "starting {SPEECH_DISPATCHER_NAME} from {}",
                dispatcher_program.display(),
            );
        })?;
        capture.dispatcher_pid = dispatcher_pid;
        let deadline = Instant::now() + BUS_STEP_BOUND;
        loop {
            let exited = capture
                .supervisor
                .try_wait()
                .context("checking the speech-dispatcher supervisor")?;
            if let Some(status) = exited {
                bail!(
                    "{SPEECH_DISPATCHER_NAME} exited before the {SPEECH_RECORDING_MODULE_NAME} at {} reported ready: {status}",
                    module_program.display(),
                );
            }
            let module_pid = read_log_events(&capture.record_file)?
                .into_iter()
                .find_map(|event| match event {
                    SpeechLogEvent::Ready {
                        pid,
                        ..
                    } => return Some(pid),
                    _ => return None,
                });
            if let Some(pid) = module_pid
                && capture.socket_path.exists()
            {
                if !process_is_running(pid) {
                    bail!("{SPEECH_RECORDING_MODULE_NAME} process {pid} exited during startup");
                }
                capture.module_pid = pid;
                info!(
                    dispatcher = %dispatcher_program.display(),
                    dispatcher_pid,
                    module_pid = pid,
                    address = %capture.address,
                    "started the private speech-dispatcher and its recording module",
                );
                return Ok(capture);
            }
            if Instant::now() >= deadline {
                bail!(
                    "{SPEECH_DISPATCHER_NAME} did not serve {} with a ready {SPEECH_RECORDING_MODULE_NAME} within {BUS_STEP_BOUND:?}",
                    capture.socket_path.display(),
                );
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// The private server address a client receives as `SPEECHD_ADDRESS`.
    ///
    /// What:
    ///      `pub fn address(&self) -> &str`.
    /// Why:
    ///       `spd-say` and `libspeechd` read this `unix_socket:path` value.
    #[must_use]
    pub fn address(&self) -> &str {
        return self.address.as_str();
    }

    /// The private directory under `XDG_RUNTIME_DIR` holding the server's files.
    ///
    /// What:
    ///      `pub fn directory(&self) -> &Path`.
    /// Why:
    ///       Tests and diagnostics can inspect the config and logs and check no host path is used.
    #[must_use]
    pub fn directory(&self) -> &Path {
        return self.directory.as_path();
    }

    /// The private socket path.
    ///
    /// What:
    ///      `pub fn socket_path(&self) -> &Path`.
    /// Why:
    ///       A client or test can confirm the socket lives under the private directory.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        return self.socket_path.as_path();
    }

    /// The process number of the supervised `speech-dispatcher`.
    ///
    /// What:
    ///      `pub fn dispatcher_process_id(&self) -> u32`.
    /// Why:
    ///       Tests kill or check the server process this session owns.
    #[must_use]
    pub fn dispatcher_process_id(&self) -> u32 {
        return self.dispatcher_pid;
    }

    /// The process number of the recording module.
    ///
    /// What:
    ///      `pub fn module_process_id(&self) -> u32`.
    /// Why:
    ///       Tests kill or check the module process this server owns.
    #[must_use]
    pub fn module_process_id(&self) -> u32 {
        return self.module_pid;
    }

    /// The process number of the supervisor that ends `speech-dispatcher`.
    ///
    /// What:
    ///      `pub fn supervisor_process_id(&self) -> u32`.
    /// Why:
    ///       Tests confirm the supervisor also ends with the session.
    #[must_use]
    pub fn supervisor_process_id(&self) -> u32 {
        return self.supervisor.id();
    }

    /// Fails when the server or the recording module has exited.
    ///
    /// What:
    ///      `pub fn ensure_running(&mut self) -> Result<()>`.
    /// Why:
    ///       A missing or exiting helper is an error that names it,
    ///  instead of a read that looks like silence.
    ///
    /// # Errors
    ///
    /// Fails with the exited helper's name and status.
    pub fn ensure_running(&mut self) -> Result<()> {
        match self
            .supervisor
            .try_wait()
            .context("checking the speech-dispatcher supervisor")?
        {
            None => {}
            Some(status) => bail!("{SPEECH_DISPATCHER_NAME} exited: {status}"),
        }
        if !process_is_running(self.module_pid) {
            // The module ends with its dispatcher parent. Give the supervisor one poll
            // interval to reap the dispatcher so a killed dispatcher is reported by its name.
            let grace = Instant::now() + Duration::from_millis(100);
            while Instant::now() < grace {
                if let Some(status) = self
                    .supervisor
                    .try_wait()
                    .context("checking the speech-dispatcher supervisor")?
                {
                    bail!("{SPEECH_DISPATCHER_NAME} exited: {status}");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            bail!(
                "{SPEECH_RECORDING_MODULE_NAME} (process {}) exited",
                self.module_pid,
            );
        }
        return Ok(());
    }

    /// Reads records after `after_sequence` once speech has been quiet for `quiet`.
    ///
    /// What:
    ///      `pub fn read_since(&mut self, after_sequence: u64, quiet: Duration, timeout: Duration) -> Result<Vec<SpeechRecord>>`.
    ///  Waits at least `quiet` from the call,
    ///  requires no active message and no new event for `quiet`,
    ///  and returns records whose sequence is greater than `after_sequence`.
    ///  Fails at `timeout` when quiet is not reached.
    /// Why:
    ///       A caller acts through the app or Orca and then reads the new speech;
    ///  waiting a minimum time catches speech that starts just after the call,
    ///  and a quiet period catches a follow-up utterance or interruption.
    ///
    /// # Errors
    ///
    /// Fails when a helper exited,
    ///  when the event log is unreadable,
    ///  or when the quiet period is not reached within `timeout`.
    pub fn read_since(
        &mut self,
        after_sequence: u64,
        quiet: Duration,
        timeout: Duration,
    ) -> Result<Vec<SpeechRecord>> {
        let start = Instant::now();
        loop {
            if let Some(records) = self.poll_since(after_sequence, quiet, start, timeout)? {
                return Ok(records);
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// Polls once whether the quiet read has ended,
    ///  without sleeping.
    ///
    /// What:
    ///      `pub fn poll_since(&mut self, after_sequence: u64, quiet: Duration, start: Instant, timeout: Duration) -> Result<Option<Vec<SpeechRecord>>>`.
    ///  Returns `Some(records)` when at least `quiet` has passed since `start`,
    ///  no message is active,
    ///  and no event arrived for `quiet`;
    ///  `None` while waiting;
    ///  and an error when a helper exited or `start + timeout` passed.
    /// Why:
    ///       The control socket's speech read runs on the compositor event loop timer,
    ///  which must not block while it waits for quiet.
    ///
    /// # Errors
    ///
    /// Fails when a helper exited,
    ///  when the event log is unreadable,
    ///  when the timeout is too large,
    ///  or when the quiet period is not reached within `timeout`.
    pub fn poll_since(
        &mut self,
        after_sequence: u64,
        quiet: Duration,
        start: Instant,
        timeout: Duration,
    ) -> Result<Option<Vec<SpeechRecord>>> {
        let deadline = start
            .checked_add(timeout)
            .context("the speech read timeout is too large")?;
        let quiet_milliseconds = u64::try_from(quiet.as_millis()).unwrap_or(u64::MAX);
        self.ensure_running()?;
        let events = read_log_events(&self.record_file)?;
        let messages = assemble_messages(&events)?;
        let (records, active) = records_from_messages(&messages, after_sequence);
        let last_activity_ms = events
            .iter()
            .filter_map(|event| match event {
                SpeechLogEvent::Ready {
                    ..
                } => return None,
                SpeechLogEvent::Begin {
                    at_ms,
                    ..
                }
                | SpeechLogEvent::End {
                    at_ms,
                    ..
                }
                | SpeechLogEvent::Stop {
                    at_ms,
                    ..
                } => return Some(*at_ms),
            })
            .max();
        let now_ms = current_unix_milliseconds();
        let quiet_since_event = last_activity_ms.is_none_or(|last| {
            return now_ms.saturating_sub(last) >= quiet_milliseconds;
        });
        let waited_minimum = start.elapsed() >= quiet;
        if !active && quiet_since_event && waited_minimum {
            return Ok(Some(records));
        }
        let now = Instant::now();
        if now >= deadline {
            bail!(
                "speech read after sequence {after_sequence} timed out after {timeout:?}: active={active}, quiet={quiet:?}, last_activity_ms={last_activity_ms:?}",
            );
        }
        return Ok(None);
    }

    /// Stops the server,
    ///  its module,
    ///  and the supervisor,
    ///  and removes the private directory.
    ///
    /// What:
    ///      `fn stop(&mut self)`.
    /// Why:
    ///       No helper may outlive the session,
    ///  both on normal drop and when the process is killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stop(): void {
    ///   close(control);
    ///   waitForSupervisor(); killSupervisor(); killDispatcher(); killModule(); waitSupervisor();
    ///   rmSync(directory, { recursive: true, force: true });
    /// }
    /// ```
    fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        // What: `self.control.take()` moves the pipe's write end out and drops it here.
        // Why:  Closing it gives the supervisor end of file, its normal stop signal.
        self.control.take();
        stop_supervisor(&mut self.supervisor);
        if self.dispatcher_pid != 0 {
            end_process(self.dispatcher_pid);
        }
        if self.module_pid != 0 {
            end_process(self.module_pid);
        }
        if let Err(error) = self.supervisor.wait() {
            warn!(%error, "failed to reap the speech-dispatcher supervisor");
        }
        let deadline = Instant::now() + BUS_STEP_BOUND;
        while (self.dispatcher_pid != 0 && process_is_running(self.dispatcher_pid))
            || (self.module_pid != 0 && process_is_running(self.module_pid))
        {
            if Instant::now() >= deadline {
                warn!(
                    dispatcher_pid = self.dispatcher_pid,
                    module_pid = self.module_pid,
                    "speech helpers did not disappear within the stop bound",
                );
                break;
            }
            std::thread::sleep(POLL_INTERVAL);
        }
        if let Err(error) = std::fs::remove_dir_all(&self.directory) {
            warn!(
                %error,
                path = %self.directory.display(),
                "failed to remove the private speech directory",
            );
        }
    }
}

/// Drop stops the server and its module and removes the private directory.
impl Drop for SpeechCapture {
    /// Runs the cleanup that ordinary returns and panics reach.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Unit tests for the private speech server and its recording module.
#[cfg(test)]
#[path = "speech_capture_tests.rs"]
mod tests;

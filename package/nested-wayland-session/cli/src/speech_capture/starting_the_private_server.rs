//! Starts the private `speech-dispatcher` server and prepares its private files.
//!
//! Creates the private directory and configuration,
//!  spawns the supervisor,
//!  and waits for the server socket and the recording module's ready line.

/// Imports the standard child-process types for the private `speech-dispatcher`'s supervised command and its stdout.
use std::process::{
    ChildStdout,
    Command,
    Stdio,
};

/// Imports owned paths for the private speech directory.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `DirBuilderExt` for the private mode of the session directory.
use std::os::unix::fs::DirBuilderExt;

/// Imports `DirBuilder` for creating the private session directory with mode 0700.
use std::fs::DirBuilder;

/// Imports `AtomicU64` for collision-free private directory names across tests.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Imports `Instant` for the startup readiness deadline.
use std::time::Instant;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports structured logging for startup info and cleanup warnings.
use tracing::{
    info,
    warn,
};

/// Imports the time-bounded startup constant.
use crate::bus_step_bound::BUS_STEP_BOUND;

/// Imports the shared helper supervisor entry points.
use crate::helper_process_lifetime::{
    HELPER_IGNORE_BROKEN_PIPE_VARIABLE,
    SUPERVISOR_ARGUMENT,
    supervision_pipe,
    supervisor_program,
};

/// Imports the helper that reads a supervised helper's process number.
use crate::registry_daemon::receive_helper_pid;

/// Imports the event type the log reader parses while waiting for readiness.
use crate::speech_record_log::SpeechLogEvent;

/// Imports the shared module configuration and hidden-mode marker.
use crate::speech_recording_module::{
    HOLD_MILLISECONDS_PER_CHARACTER,
    MAXIMUM_HOLD_MILLISECONDS,
    MINIMUM_HOLD_MILLISECONDS,
    SPEECH_RECORDING_MODULE_VARIABLE,
    recording_module_configuration_text,
};

/// Imports the private speech file and process helpers shared with the other server parts.
use super::configuration_files_and_process_checks::{
    process_is_running,
    speech_dispatcher_configuration,
    write_text_file,
};

/// Imports the server type,
///  its constants,
///  and the log reader from the module root.
use super::{
    POLL_INTERVAL,
    SPEECH_DISPATCHER_NAME,
    SPEECH_RECORDING_MODULE_NAME,
    SpeechCapture,
    error_message_from_events,
    find_speech_dispatcher,
    is_executable_file,
    read_log_events,
};

/// Produces collision-free private speech directory names across concurrent tests.
static SPEECH_CAPTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Starts the private `speech-dispatcher` server and its process number.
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

    /// Starts the private server with the given helper programs and no audible voice.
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
        return Self::start_with_programs_and_audible_service(
            dispatcher_program,
            module_program,
            None,
        );
    }

    /// Starts the private server with the given helpers and optional audible service address.
    ///
    /// What:
    ///      `pub(crate) fn start_with_programs_and_audible_service(dispatcher_program: &Path, module_program: &Path, audible_service: Option<&str>) -> Result<Self>`.
    ///  Tests pass an explicit private target address so they never resolve or touch the desktop's service.
    /// Why:
    ///       Keeps the test seam beside the production start while carrying the audible setting.
    ///
    /// # Errors
    ///
    /// Fails as [`SpeechCapture::start_with_programs`] does,
    ///  or when the user's speech service cannot be reached.
    pub(crate) fn start_with_programs_and_audible_service(
        dispatcher_program: &Path,
        module_program: &Path,
        audible_service: Option<&str>,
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
        let result = Self::start_in_directory(
            &directory,
            dispatcher_program,
            module_program,
            audible_service,
        );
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
    ///      `fn start_in_directory(directory: &Path, dispatcher_program: &Path, module_program: &Path, audible_service: Option<&str>) -> Result<Self>`.
    /// Why:
    ///       Keeps all startup steps in one place so a single error path cleans the directory.
    ///
    /// # Errors
    ///
    /// Fails on file creation,
    ///  spawning the supervisor,
    ///  reading its process-number line,
    ///  a forwarding error,
    ///  or waiting for readiness.
    fn start_in_directory(
        directory: &Path,
        dispatcher_program: &Path,
        module_program: &Path,
        audible_service: Option<&str>,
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
                audible_service,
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
            // speech-dispatcher 0.12.1 always adds two fallback modules that the empty module
            // directory cannot start, and writes to them before it ignores SIGPIPE itself.
            // See doc/troubleshooting/speech-dispatcher-output-module-has-no-cancel-and-forces-fallback-modules.md.
            .env(HELPER_IGNORE_BROKEN_PIPE_VARIABLE, "1")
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
            let events = read_log_events(&capture.record_file)?;
            if let Some(message) = error_message_from_events(&events) {
                bail!("{message}");
            }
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
            let module_pid = events.into_iter().find_map(|event| match event {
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
}

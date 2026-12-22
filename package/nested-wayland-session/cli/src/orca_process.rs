//! Finds the host's Orca and `bubblewrap`,
//!  checks for a running Orca,
//!  and starts and stops the supervised Orca sandbox process.

/// Imports `OwnedFd` for the supervision pipe.
use std::os::fd::OwnedFd;

/// Imports the Unix mode check for executable paths.
use std::os::unix::fs::PermissionsExt;

/// Imports owned paths for program search and executable validation.
use std::path::{
    Path,
    PathBuf,
};

/// Imports process construction,
///  the piped stdout type,
///  and standard streams.
use std::process::{
    Child,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports timeouts for stopping the helper.
use std::time::{
    Duration,
    Instant,
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports structured logging for lifecycle messages.
use tracing::{
    info,
    warn,
};

/// Imports the supervisor helpers and the shared stop helpers.
use crate::{
    helper_process_lifetime::{
        HELPER_STDERR_FILE_VARIABLE,
        SUPERVISOR_ARGUMENT,
        supervision_pipe,
        supervisor_program,
    },
    orca_sandbox::build_bubblewrap_arguments,
    registry_daemon::{
        end_process,
        receive_helper_pid,
        stop_supervisor,
    },
};

/// The exported Orca program name searched on this host.
///
/// What:
///      `pub const ORCA_NAME: &str = "orca"`.
/// Why:
///       Every failure message names this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORCA_NAME = "orca";
/// ```
pub const ORCA_NAME: &str = "orca";

/// The sandbox program name searched on this host.
///
/// What:
///      `pub const BUBBLEWRAP_NAME: &str = "bubblewrap"`.
/// Why:
///       The host's executable is `bwrap`; the package name in errors names what to install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUBBLEWRAP_NAME = "bubblewrap";
/// ```
pub const BUBBLEWRAP_NAME: &str = "bubblewrap";

/// The host's bubblewrap executable name.
///
/// What:
///      `const BUBBLEWRAP_PROGRAM: &str = "bwrap"`.
/// Why:
///       The executable is `bwrap`, while the package and user-facing name is bubblewrap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUBBLEWRAP_PROGRAM = "bwrap";
/// ```
const BUBBLEWRAP_PROGRAM: &str = "bwrap";

/// The process-name checker used to find a running desktop or other-session Orca.
///
/// What:
///      `const PGREP_NAME: &str = "pgrep"`.
/// Why:
///       Orca's own one-instance check is `pgrep -u <uid> -x orca`;
///  the session runs the same check on the host before starting its sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PGREP_NAME = "pgrep";
/// ```
const PGREP_NAME: &str = "pgrep";

/// Standard directories searched after `PATH` for Orca.
const ORCA_DIRECTORIES: [&str; 2] = ["/usr/bin", "/usr/local/bin"];

/// Standard directories searched after `PATH` for `bwrap`.
const BUBBLEWRAP_DIRECTORIES: [&str; 2] = ["/usr/bin", "/usr/local/bin"];

/// Standard directories searched after `PATH` for `pgrep`.
const PGREP_DIRECTORIES: [&str; 3] = ["/usr/bin", "/usr/local/bin", "/bin"];

/// How long the session waits for Orca to register its listeners.
///
/// What:
///      `pub const ORCA_READY_BOUND: Duration = Duration::from_secs(20)`.
/// Why:
///       On this host Orca 51.2 registered its listeners 0.77 s after launch in a headless session;
///  the 20 s bound leaves room for a loaded host and the 2-CPU test container,
///  and still ends a stalled screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORCA_READY_BOUND_MS = 20000;
/// ```
pub const ORCA_READY_BOUND: Duration = Duration::from_secs(20);

/// How often stopping and checking wait between process observations.
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How long stopping waits for the bwrap helper pid to disappear.
const HELPER_EXIT_BOUND: Duration = Duration::from_secs(5);

/// The programs one Orca sandbox start uses.
///
/// What:
///      `pub struct OrcaPrograms { ... }`.
///  Owns the resolved paths of Orca,
///  bubblewrap,
///  and `pgrep`.
/// Why:
///       A test seam can pass missing or immediately failing programs to check each error names
///  the broken part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrcaPrograms = { orca: string; bubblewrap: string; pgrep: string };
/// ```
pub struct OrcaPrograms {
    /// Path of the host's `orca` executable.
    pub orca: PathBuf,
    /// Path of the host's `bwrap` executable.
    pub bubblewrap: PathBuf,
    /// Path of the host's `pgrep` executable.
    pub pgrep: PathBuf,
}

/// Answers whether `path` is an executable regular file.
fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    return metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0;
}

/// Finds an executable named `name` on `PATH` or in `directories`.
///
/// What:
///      `fn find_program(name: &str, directories: &[&str]) -> Result<PathBuf>`.
/// Why:
///       Orca,
///  bubblewrap,
///  and `pgrep` come from the host and are found at run time like `dbus-daemon`.
///
/// # Errors
///
/// Fails with a message naming the missing program and every directory searched.
fn find_program(
    name: &str,
    directories: &[&str],
) -> Result<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(search_path) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&search_path) {
            candidates.push(directory.join(name));
        }
    }
    for directory in directories {
        candidates.push(Path::new(directory).join(name));
    }
    for candidate in &candidates {
        if is_executable_file(candidate) {
            return Ok(candidate.clone());
        }
    }
    bail!(
        "{name} was not found on PATH or in {}",
        directories.join(", "),
    )
}

/// Finds every program a screen reader session needs.
///
/// What:
///      `pub fn find_programs() -> Result<OrcaPrograms>`.
/// Why:
///       Startup resolves all three before it creates helpers or starts a process.
///
/// # Errors
///
/// Fails naming the first missing program.
pub fn find_programs() -> Result<OrcaPrograms> {
    let orca = find_program(ORCA_NAME, &ORCA_DIRECTORIES)?;
    let bubblewrap = find_program(BUBBLEWRAP_PROGRAM, &BUBBLEWRAP_DIRECTORIES)
        .with_context(|| return format!("{BUBBLEWRAP_NAME} was not found"))?;
    let pgrep = find_program(PGREP_NAME, &PGREP_DIRECTORIES)?;
    return Ok(OrcaPrograms {
        orca,
        bubblewrap,
        pgrep,
    });
}

/// Fails when another Orca for this user is already running.
///
/// What:
///      `pub fn check_no_running_orca(pgrep_program: &Path) -> Result<()>`.
///  Runs `pgrep -u <uid> -x orca`,
///  accepts exit status 1 with no output as "none running",
///  and refuses with the process numbers when one is running.
/// Why:
///       The session must never stop an Orca it did not start;
///  it reports the running process and lets the caller decide.
///
/// # Errors
///
/// Fails when an Orca is running,
///  when `pgrep` cannot be started,
///  or when `pgrep` exits with an unexpected status.
pub fn check_no_running_orca(pgrep_program: &Path) -> Result<()> {
    // What: `unsafe { libc::getuid() }` reads this process's numeric user id from the C library.
    // Why:  Orca's own check limits the search to the current user, so other users' Orcas do not block it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = process.getuid();
    // ```
    let uid = unsafe { libc::getuid() };
    let output = Command::new(pgrep_program)
        .arg("-u")
        .arg(uid.to_string())
        .arg("-x")
        .arg(ORCA_NAME)
        .output()
        .with_context(|| {
            return format!(
                "running {PGREP_NAME} at {} to check for a running Orca",
                pgrep_program.display(),
            );
        })?;
    if output.status.code() == Some(1) {
        return Ok(());
    }
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "{PGREP_NAME} failed while checking for a running Orca: exited with {}: {}",
            output.status,
            stderr.trim(),
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let pids: Vec<&str> = stdout
        .split_whitespace()
        .filter(|token| return token.chars().all(|character| return character.is_ascii_digit()))
        .collect();
    if pids.is_empty() {
        return Ok(());
    }
    bail!(
        "an Orca screen reader is already running (pid {}); this session will not start a second Orca \
         and will not stop the one it did not start",
        pids.join(" "),
    );
}

/// Answers whether a process number names a live non-zombie process.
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

/// Reads the tail of a diagnostic file for an error message.
fn diagnostic_tail(path: &Path) -> String {
    let Ok(content) = std::fs::read_to_string(path) else {
        return "no diagnostic output".to_string();
    };
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return "no diagnostic output".to_string();
    }
    let mut lines: Vec<&str> = trimmed.lines().collect();
    if lines.len() > 12 {
        lines = lines.split_off(lines.len() - 12);
    }
    return lines.join(" | ");
}

/// The supervised `bwrap` process that runs Orca in its own namespace.
///
/// What:
///      `pub struct OrcaProcess { ... }`.
///  Owns the supervisor child,
///  the supervision pipe's write end,
///  the bwrap process number,
///  and the diagnostic log paths.
/// Why:
///       Dropping the value stops Orca and its sandbox even when the session is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OrcaProcess { supervisor: ChildProcess; control: FileDescriptor | null; helperPid: number; debugLog: string; stderrLog: string; }
/// ```
pub struct OrcaProcess {
    /// Supervisor process that ends `bwrap` when the session ends.
    supervisor: Child,
    /// Write end of the supervision pipe.
    control: Option<OwnedFd>,
    /// Process number of the supervised `bwrap` process.
    helper_pid: u32,
    /// Orca's debug log file, kept for diagnosis.
    debug_log: PathBuf,
    /// The stderr log receiving `bwrap` and Orca errors.
    stderr_log: PathBuf,
    /// Whether cleanup already ran.
    stopped: bool,
}

/// Starting and stopping the sandboxed Orca process.
impl OrcaProcess {
    /// Validates the programs,
    ///  refuses a running Orca,
    ///  and starts `bubblewrap` under a supervisor.
    ///
    /// What:
    ///      `pub fn start(context: &OrcaSandboxContext, programs: &OrcaPrograms) -> Result<Self>`.
    ///  Checks the three executables,
    ///  runs `pgrep` for a running Orca,
    ///  builds the sandbox arguments,
    ///  and spawns the hidden helper supervisor around `bwrap`.
    /// Why:
    ///       The session starts Orca only after every missing part is reported by name and no
    ///  unrelated Orca can be stopped by its one-instance check.
    ///
    /// # Errors
    ///
    /// Fails naming a missing executable,
    ///  a running Orca,
    ///  or the supervisor start failure.
    pub fn start(
        context: &crate::orca_sandbox::OrcaSandboxContext<'_>,
        programs: &OrcaPrograms,
    ) -> Result<Self> {
        if !is_executable_file(&programs.orca) {
            bail!(
                "{ORCA_NAME} was not found or is not executable at {}",
                programs.orca.display(),
            );
        }
        if !is_executable_file(&programs.bubblewrap) {
            bail!(
                "{BUBBLEWRAP_NAME} was not found or is not executable at {}",
                programs.bubblewrap.display(),
            );
        }
        if !is_executable_file(&programs.pgrep) {
            bail!(
                "{PGREP_NAME} was not found or is not executable at {}",
                programs.pgrep.display(),
            );
        }
        check_no_running_orca(&programs.pgrep)?;
        let with_proc = build_bubblewrap_arguments(context, &programs.orca, true);
        let arguments = if crate::orca_sandbox::bubblewrap_can_mount_proc(
            &programs.bubblewrap,
            &with_proc,
        ) {
            with_proc
        } else {
            info!(
                bubblewrap = %programs.bubblewrap.display(),
                "bubblewrap cannot mount a private /proc here; Orca keeps its process namespace without /proc",
            );
            build_bubblewrap_arguments(context, &programs.orca, false)
        };
        let (read_end, write_end) = supervision_pipe()?;
        let supervisor_executable = supervisor_program()
            .context("locating the session executable for the Orca supervisor")?;
        let mut command = Command::new(&supervisor_executable);
        command
            .arg(SUPERVISOR_ARGUMENT)
            .arg(&programs.bubblewrap)
            .args(&arguments)
            .env(HELPER_STDERR_FILE_VARIABLE, context.layout.stderr_log())
            .stdin(Stdio::from(read_end))
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut supervisor = command.spawn().with_context(|| {
            return format!(
                "starting the supervisor for {BUBBLEWRAP_NAME} ({ORCA_NAME}) from {}",
                programs.bubblewrap.display(),
            );
        })?;
        let stdout: ChildStdout = supervisor
            .stdout
            .take()
            .context("the Orca supervisor did not expose its stdout")?;
        let mut process = Self {
            supervisor,
            control: Some(write_end),
            helper_pid: 0,
            debug_log: context.layout.debug_log().to_path_buf(),
            stderr_log: context.layout.stderr_log().to_path_buf(),
            stopped: false,
        };
        let helper_pid = receive_helper_pid(
            stdout,
            &mut process.supervisor,
            &mut process.control,
            BUBBLEWRAP_NAME,
        )
        .with_context(|| {
            return format!(
                "starting {BUBBLEWRAP_NAME} for {ORCA_NAME} from {}",
                programs.bubblewrap.display(),
            );
        })?;
        process.helper_pid = helper_pid;
        info!(
            helper_pid,
            orca = %programs.orca.display(),
            bubblewrap = %programs.bubblewrap.display(),
            debug_log = %process.debug_log.display(),
            stderr_log = %process.stderr_log.display(),
            "started Orca inside bubblewrap",
        );
        return Ok(process);
    }

    /// Fails when `bwrap` or Orca exited.
    ///
    /// What:
    ///      `pub fn ensure_running(&mut self) -> Result<()>`.
    ///  Reads the supervisor status and reports the debug log path and stderr tail when it ended.
    /// Why:
    ///       A dead screen reader is a broken part that must be named,
    ///  not a silent speech read.
    ///
    /// # Errors
    ///
    /// Fails with the exit status and diagnostic text when Orca or bubblewrap exited.
    pub fn ensure_running(&mut self) -> Result<()> {
        let exited = match self.supervisor.try_wait() {
            Ok(status) => status,
            Err(error) => {
                return Err(anyhow::Error::new(error))
                    .context("checking the Orca supervisor process");
            }
        };
        let Some(status) = exited else {
            return Ok(());
        };
        let stderr_text = diagnostic_tail(&self.stderr_log);
        if stderr_text.starts_with("bwrap:") || stderr_text.contains(" | bwrap:") {
            bail!(
                "{BUBBLEWRAP_NAME} failed while running {ORCA_NAME}: {status}: {stderr_text}; debug log: {}",
                self.debug_log.display(),
            );
        }
        bail!(
            "{ORCA_NAME} exited: {status}; stderr: {stderr_text}; debug log: {}",
            self.debug_log.display(),
        );
    }

    /// Stops the supervisor,
    ///  the sandbox,
    ///  and its Orca process.
    ///
    /// What:
    ///      `fn stop(&mut self)`.
    ///  Closes the supervision pipe so the supervisor kills `bwrap`,
    ///  waits for the supervisor,
    ///  and kills `bwrap` directly if the supervisor overran its bound.
    /// Why:
    ///       No helper process may outlive the session,
    ///  also when the session process is killed with `SIGKILL`.
    fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        self.control.take();
        stop_supervisor(&mut self.supervisor);
        if self.helper_pid != 0 {
            end_process(self.helper_pid);
            let deadline = Instant::now() + HELPER_EXIT_BOUND;
            while process_is_running(self.helper_pid) && Instant::now() < deadline {
                std::thread::sleep(PROCESS_POLL_INTERVAL);
            }
        }
        if let Err(error) = self.supervisor.wait() {
            warn!(%error, "failed to reap the Orca supervisor");
        }
    }
}

/// Stops the Orca sandbox when the value goes away.
impl Drop for OrcaProcess {
    /// Stops the supervisor and its sandboxed Orca.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Unit tests for program discovery and the running-Orca check.
#[cfg(test)]
#[path = "orca_process_tests.rs"]
mod tests;

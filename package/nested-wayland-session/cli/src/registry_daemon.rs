//! Starting and supervising the system's `at-spi2-registryd` on the private accessibility bus.
//!
//! The host's `at-spi2-registryd` runs under an AppArmor profile,
//!  so the kernel clears a parent-death signal at its `exec`.
//! It therefore runs under a supervisor process of this binary that ends it when the
//!  session process dies (`helper_process_lifetime`).
//! The registry daemon owns `org.a11y.atspi.Registry` on the private accessibility bus and
//!  answers the tree reader's `GetChildren` call on the desktop root.

/// Imports buffered reads of the helper process number from the supervisor's stdout.
use std::io::{
    BufRead,
    BufReader,
};

/// Imports `OwnedFd` (an owned file descriptor,
/// sibling of raw `i32`) for the pipe's write end.
use std::os::fd::OwnedFd;

/// Imports `PermissionsExt` for the Unix mode bits that mark an executable file.
use std::os::unix::fs::PermissionsExt;

/// Imports owned paths for the helper and its search directories.
use std::path::{
    Path,
    PathBuf,
};

/// Imports process construction,
/// the piped stdout type,
/// and standard streams.
use std::process::{
    Child,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports the bounded channel that carries the helper process number from its reader thread.
use std::sync::mpsc;

/// Imports the duration and instant types used by the poll deadlines.
use std::time::{
    Duration,
    Instant,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports structured logging macros.
use tracing::{
    info,
    warn,
};

/// Imports `Connection` for checking the registry's bus name.
use zbus::Connection;

/// Imports the time-bounded bus step and driver proxy.
use crate::{
    bus_step_bound::{
        BUS_STEP_BOUND,
        block_on_bounded,
    },
    helper_process_lifetime::{
        SUPERVISOR_ARGUMENT,
        supervision_pipe,
        supervisor_program,
    },
    lazy_error_text::with_message,
};

/// The helper executable's name.
///
/// What:
///      `pub const REGISTRYD_NAME: &str = "at-spi2-registryd";`.
/// Why:
///       Every failure message names the helper the session could not start or lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGISTRYD_NAME = 'at-spi2-registryd';
/// ```
pub const REGISTRYD_NAME: &str = "at-spi2-registryd";

/// Well-known name the registry daemon owns on the private accessibility bus.
///
/// What:
///      `pub const REGISTRY_NAME: &str = "org.a11y.atspi.Registry";`.
/// Why:
///       Applications register with this name and the tree reader asks it for applications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGISTRY_NAME = 'org.a11y.atspi.Registry';
/// ```
pub const REGISTRY_NAME: &str = "org.a11y.atspi.Registry";

/// Standard directories searched after `PATH` for the system helper.
///
/// What:
///      `const REGISTRYD_DIRECTORIES: [&str; 4] = [...]`.
///  The four directories Linux distributions install `at-spi2-registryd` into.
/// Why:
///       The helper is not on `PATH` on this host (`/usr/lib/at-spi2-registryd`),
///  while other distributions use `/usr/libexec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGISTRYD_DIRECTORIES = ['/usr/libexec', '/usr/lib', '/usr/local/libexec', '/usr/local/lib'];
/// ```
const REGISTRYD_DIRECTORIES: [&str; 4] = [
    "/usr/libexec",
    "/usr/lib",
    "/usr/local/libexec",
    "/usr/local/lib",
];

/// How long the startup wait sleeps between name-owner checks.
///
/// What:
///      `const NAME_POLL_INTERVAL: Duration = Duration::from_millis(10);`.
/// Why:
///       The registry daemon takes a few milliseconds to own its name,
///  so a short interval makes startup fast without spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_POLL_INTERVAL = 10;
/// ```
const NAME_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How long stopping the supervisor waits before killing it.
///
/// What:
///      `const STOP_WAIT_INTERVAL: Duration = Duration::from_millis(10);`.
/// Why:
///       The supervisor polls its pipe every 25 milliseconds,
///  so a short wait lets it clean up without blocking a session shutdown long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_WAIT_INTERVAL = 10;
/// ```
const STOP_WAIT_INTERVAL: Duration = Duration::from_millis(10);

/// Finds the system's `at-spi2-registryd` executable.
///
/// What:
///      `pub fn find_registryd() -> Result<PathBuf>`.
///  Searches each `PATH` directory and then the standard system directories.
/// Why:
///       The helper comes from the host,
///  found at run time as `dbus-daemon` already is.
///
/// # Errors
///
/// Fails with a message naming `at-spi2-registryd` when no executable is found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRegistryd(): string {
///   for (const dir of [...pathDirs(), ...REGISTRYD_DIRECTORIES]) {
///     const candidate = join(dir, REGISTRYD_NAME);
///     if (isExecutable(candidate)) return candidate;
///   }
///   throw new Error(`${REGISTRYD_NAME} was not found`);
/// }
/// ```
pub fn find_registryd() -> Result<PathBuf> {
    // What:     `let mut candidates: Vec<PathBuf> = Vec::new()` starts an owned list of paths
    //           (siblings: borrowed slices of paths, and fixed-size arrays).
    // Why:      The search order is built before checking any path so the error can name it.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(search_path) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&search_path) {
            candidates.push(directory.join(REGISTRYD_NAME));
        }
    }
    for directory in REGISTRYD_DIRECTORIES {
        candidates.push(Path::new(directory).join(REGISTRYD_NAME));
    }
    for candidate in &candidates {
        if is_executable_file(candidate) {
            return Ok(candidate.clone());
        }
    }
    // What:     `bail!(...)` returns an error naming the missing helper and every directory
    //           searched.
    // Why:      "A missing helper is an error that names it" lets a caller tell what to install.
    bail!(
        "{REGISTRYD_NAME} was not found on PATH or in {}",
        REGISTRYD_DIRECTORIES.join(", "),
    )
}

/// Answers whether `path` is an executable regular file.
///
/// What:
///      `fn is_executable_file(path: &Path) -> bool`.
/// Why:
///       A directory named like the helper is not runnable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   const info = statSync(path);
///   return info.isFile() && (info.mode & 0o111) !== 0;
/// }
/// ```
fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    return metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0;
}

/// A running `at-spi2-registryd` under its supervisor process.
///
/// What:
///      `pub struct RegistryDaemon { supervisor: Child, control: Option<OwnedFd>, registryd_pid: u32, stopped: bool }`.
/// Why:
///       The supervisor ends the helper when the session dies,
///  and the session keeps the pipe's write end open to tell the supervisor when to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RegistryDaemon {
///   supervisor: ChildProcess;
///   control: FileDescriptor | null;
///   registrydPid: number;
///   stopped: boolean;
/// }
/// ```
pub struct RegistryDaemon {
    /// Supervisor process of this binary.
    supervisor: Child,
    /// Write end of the supervision pipe;
    ///  closing it tells the supervisor to stop the helper.
    control: Option<OwnedFd>,
    /// Process number of the supervised `at-spi2-registryd`.
    registryd_pid: u32,
    /// Whether `stop` already ran.
    stopped: bool,
}

/// Starting,
/// checking,
/// and stopping the supervised registry daemon.
impl RegistryDaemon {
    /// Starts `program` under a supervisor on the bus at `address` and waits until it serves its name.
    ///
    /// What:
    ///      `pub fn start(address: &str, program: &Path, connection: &Connection) -> Result<Self>`.
    /// Why:
    ///       `org.a11y.Bus` must answer with a bus whose registry already owns
    ///  `org.a11y.atspi.Registry` before the session serves the address to toolkits.
    ///
    /// # Errors
    ///
    /// Fails when the supervisor cannot be started,
    ///  when the helper exits,
    ///  or when its name does not appear within `BUS_STEP_BOUND`.
    pub fn start(
        address: &str,
        program: &Path,
        connection: &Connection,
    ) -> Result<Self> {
        // What:     `let (read_end, write_end) = supervision_pipe()?` makes the pipe whose read
        //           end goes to the supervisor and whose write end the session keeps.
        // Why:      End of file on the read end is the session-death signal for the supervisor.
        let (read_end, write_end) = supervision_pipe()?;
        // What:     `supervisor_program()?` locates the running binary for the hidden
        //           supervisor argument.
        // Why:      The supervisor is not a separate shipped program.
        let supervisor_program = supervisor_program()?;
        // What:     `let mut command = Command::new(&supervisor_program)` builds the command
        //           for the supervisor process.
        // Why:      The supervisor gets the helper path, the accessibility bus address, and the
        //           pipe's read end.
        let mut command = Command::new(&supervisor_program);
        command
            .arg(SUPERVISOR_ARGUMENT)
            .arg(program)
            .env("AT_SPI_BUS_ADDRESS", address)
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env_remove("DBUS_STARTER_ADDRESS")
            .env_remove("DBUS_STARTER_BUS_TYPE")
            .stdin(Stdio::from(read_end))
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // What:     `with_message(command.spawn(), ...)` starts the supervisor and names the
        //           helper when it fails.
        // Why:      A missing binary or an unreadable path becomes a clear error.
        let mut supervisor = with_message(
            command.spawn(),
            format_args!(
                "starting the supervisor for {REGISTRYD_NAME} from {}",
                program.display(),
            ),
        )?;
        let stdout = supervisor
            .stdout
            .take()
            .context("the helper supervisor did not expose its stdout")?;
        // What:     `let mut daemon = Self { ... }` owns the supervisor and the pipe's write end
        //           before the helper process number is known.
        // Why:      An error while reading that number then drops this value, which closes the
        //           pipe and stops the supervisor and its helper.
        let mut daemon = Self {
            supervisor,
            control: Some(write_end),
            registryd_pid: 0,
            stopped: false,
        };
        // What:     `with_message(receive_helper_pid(...), ...)` reads the helper process number
        //           and adds the helper path to a failure.
        // Why:      The session's error must name both the helper and the program it tried.
        let registryd_pid = with_message(
            receive_helper_pid(
                stdout,
                &mut daemon.supervisor,
                &mut daemon.control,
                REGISTRYD_NAME,
            ),
            format_args!("starting {REGISTRYD_NAME} from {}", program.display()),
        )?;
        daemon.registryd_pid = registryd_pid;
        // What:     `block_on_bounded(..., zbus::fdo::DBusProxy::new(connection))?` opens the
        //           bus driver proxy of the accessibility bus.
        // Why:      Its `name_has_owner` method reports whether the registry daemon finished
        //           registering.
        let bus_proxy = block_on_bounded(
            "opening the accessibility bus driver",
            zbus::fdo::DBusProxy::new(connection),
        )?;
        // What:     `BusName::from_static_str(REGISTRY_NAME)` builds the validated bus name
        //           once; `?` turns a validation failure into an error.
        // Why:      `name_has_owner` takes a validated name rather than a plain string.
        let registry_bus_name = zbus::names::BusName::from_static_str(REGISTRY_NAME)
            .context("validating the AT-SPI registry bus name")?;
        let deadline = Instant::now() + BUS_STEP_BOUND;
        // What:     `loop { ... }` polls until the helper owns its name, exits, or the deadline
        //           passes.
        // Why:      A helper may take a few milliseconds to claim its name after its exec.
        loop {
            let exited = daemon
                .supervisor
                .try_wait()
                .context("checking the helper supervisor process")?;
            if let Some(status) = exited {
                bail!(
                    "{REGISTRYD_NAME} exited before serving {REGISTRY_NAME} on the accessibility bus: {status}",
                );
            }
            let owned = block_on_bounded(
                "asking the accessibility bus whether at-spi2-registryd owns its name",
                bus_proxy.name_has_owner(registry_bus_name.clone()),
            )?;
            if owned {
                info!(
                    program = %program.display(),
                    pid = daemon.registryd_pid,
                    "started at-spi2-registryd on the private accessibility bus",
                );
                return Ok(daemon);
            }
            if Instant::now() >= deadline {
                bail!(
                    "{REGISTRYD_NAME} did not serve {REGISTRY_NAME} on the accessibility bus within {BUS_STEP_BOUND:?}",
                );
            }
            std::thread::sleep(NAME_POLL_INTERVAL);
        }
    }

    /// Fails when the supervised helper process has exited.
    ///
    /// What:
    ///      `pub fn ensure_running(&mut self) -> Result<()>`.
    /// Why:
    ///       The session reports a lost helper with its name instead of serving an empty tree.
    ///
    /// # Errors
    ///
    /// Fails with the helper's name and exit status when it is gone.
    pub fn ensure_running(&mut self) -> Result<()> {
        match self
            .supervisor
            .try_wait()
            .context("checking the at-spi2-registryd supervisor")?
        {
            None => return Ok(()),
            Some(status) => bail!("{REGISTRYD_NAME} exited: {status}"),
        }
    }

    /// The supervised helper's process number.
    ///
    /// What:
    ///      `pub fn registryd_process_id(&self) -> u32`.
    /// Why:
    ///       Tests and diagnostics can name the helper process the session owns.
    #[must_use]
    pub fn registryd_process_id(&self) -> u32 {
        return self.registryd_pid;
    }

    /// The supervisor process's number.
    ///
    /// What:
    ///      `pub fn supervisor_process_id(&self) -> u32`.
    /// Why:
    ///       Tests confirm the supervisor also ends with the session.
    #[must_use]
    pub fn supervisor_process_id(&self) -> u32 {
        return self.supervisor.id();
    }

    /// Stops the supervisor and its helper,
    /// and reaps the supervisor.
    ///
    /// What:
    ///      `fn stop(&mut self)`.
    ///  Closes the pipe's write end,
    ///  waits for the supervisor to end the helper and exit,
    ///  and kills both if the wait passes its deadline.
    /// Why:
    ///       No helper process may outlive the session,
    ///  whether the session ends normally or is killed.
    fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        // What:     `self.control.take()` moves the pipe's write end out and drops it at the end
        //           of the statement.
        // Why:      Closing it gives the supervisor end of file, its normal stop signal.
        self.control.take();
        let deadline = Instant::now() + BUS_STEP_BOUND;
        loop {
            match self.supervisor.try_wait() {
                Ok(Some(_status)) => {
                    return;
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        break;
                    }
                    std::thread::sleep(STOP_WAIT_INTERVAL);
                }
                Err(error) => {
                    warn!(%error, "failed to inspect the helper supervisor status");
                    break;
                }
            }
        }
        // What:     `self.supervisor.kill()` sends SIGKILL when the supervisor did not stop in time.
        // Why:      A stuck supervisor must not keep the session from ending.
        if let Err(error) = self.supervisor.kill() {
            warn!(%error, "failed to stop the helper supervisor");
        }
        // What:     `if self.registryd_pid != 0 { end_process(self.registryd_pid); }` kills the
        //           helper directly as a fallback.
        // Why:      A supervisor killed before it cleaned up could otherwise leave its helper
        //           alive; zero means startup failed before the helper number was known.
        if self.registryd_pid != 0 {
            end_process(self.registryd_pid);
        }
        if let Err(error) = self.supervisor.wait() {
            warn!(%error, "failed to reap the helper supervisor");
        }
    }
}

/// Drop stops a running supervisor and its helper.
impl Drop for RegistryDaemon {
    /// Stops the helper and reaps its supervisor.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Reads the helper process number from the supervisor's stdout with a bound.
///
/// What:
///      `pub(crate) fn receive_helper_pid(stdout: ChildStdout, supervisor: &mut Child, control: &mut Option<OwnedFd>, helper_name: &str) -> Result<u32>`.
///  Runs the line read on a helper thread and waits up to `BUS_STEP_BOUND`.
/// Why:
///       A supervisor that never answers must not block session startup forever,
///  and the same read serves every supervised helper.
///
/// # Errors
///
/// Fails when the reader thread cannot be started or panics,
///  when no line arrives in time,
///  or when the line is not a decimal process number.
pub(crate) fn receive_helper_pid(
    stdout: ChildStdout,
    supervisor: &mut Child,
    control: &mut Option<OwnedFd>,
    helper_name: &str,
) -> Result<u32> {
    // What:     `mpsc::sync_channel(1)` creates a bounded channel holding one result.
    // Why:      The reader thread sends exactly one line or error.
    let (sender, receiver) = mpsc::sync_channel(1);
    let reader = std::thread::Builder::new()
        .name("helper-process-number".to_owned())
        .spawn(move || {
            let mut line = String::new();
            let read = BufReader::new(stdout).read_line(&mut line);
            let sent = match read {
                Ok(_bytes) => sender.send(Ok(line)),
                Err(error) => sender.send(Err(error)),
            };
            if sent.is_err() {
                warn!("the helper process-number receiver ended before the reader");
            }
        })
        .context("starting the helper process-number reader")?;
    let received = receiver.recv_timeout(BUS_STEP_BOUND);
    if let Err(error) = &received {
        // What:     `control.take()` closes the supervision pipe's write end.
        // Why:      End of file tells the supervisor to end its helper and exit.
        control.take();
        stop_supervisor(supervisor);
        if reader.join().is_err() {
            warn!("the helper process-number reader panicked during cleanup");
        }
        bail!("{helper_name} did not report its process number in time: {error}")
    }
    let read_result = received.context("receiving the helper process number")?;
    if reader.join().is_err() {
        bail!("the helper process-number reader panicked")
    }
    let process_number_line = read_result.context("reading the helper process number")?;
    let trimmed = process_number_line.trim();
    // What:     `trimmed.parse::<u32>()` converts the decimal text to an unsigned 32-bit
    //           number (siblings: `u64`, `i64`, `usize`).
    // Why:      Process numbers are positive 32-bit integers on Linux.
    return match trimmed.parse::<u32>() {
        Ok(pid) => Ok(pid),
        Err(error) => bail!("no {helper_name} process number in {trimmed:?}: {error}"),
    };
}

/// Stops a supervisor started before the `RegistryDaemon` value exists.
///
/// What:
///      `pub(crate) fn stop_supervisor(supervisor: &mut Child)`.
/// Why:
///       Error paths during startup must not leave the supervisor or its helper running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopSupervisor(supervisor: ChildProcess) {
///   supervisor.kill('SIGKILL');
///   supervisor.wait();
/// }
/// ```
pub(crate) fn stop_supervisor(supervisor: &mut Child) {
    let deadline = Instant::now() + BUS_STEP_BOUND;
    loop {
        match supervisor.try_wait() {
            Ok(Some(_status)) => return,
            Ok(None) => {
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(STOP_WAIT_INTERVAL);
            }
            Err(error) => {
                warn!(%error, "failed to inspect the helper supervisor during startup");
                return;
            }
        }
    }
    if let Err(error) = supervisor.kill() {
        warn!(%error, "failed to stop the helper supervisor during startup");
    }
    if let Err(error) = supervisor.wait() {
        warn!(%error, "failed to reap the helper supervisor during startup");
    }
}

/// Sends `SIGKILL` to a process number,
/// ignoring a process that already ended.
///
/// What:
///      `pub(crate) fn end_process(pid: u32)`.
/// Why:
///       The fallback path kills the helper directly when its supervisor was stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endProcess(pid: number) {
///   try { process.kill(pid, 'SIGKILL'); } catch (e) { /* already gone */ }
/// }
/// ```
pub(crate) fn end_process(pid: u32) {
    // What:     `unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) }` sends SIGKILL; it is
    //           unsafe because a process number could name any process the owner controls.
    // Why:      This number was reported by our own supervisor for the helper it started.
    let sent = unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    if sent != 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            warn!(%error, pid, "failed to end a helper process directly");
        }
    }
}

//! The screen reader a session hosts beside the hosted application.
//!
//! `--screen-reader orca` brings together the pieces one screen reader session needs:
//!  the private accessibility bus started by `--accessibility`,
//!  the private speech capture,
//!  an isolated `bubblewrap` Orca process with a temporary home and keyfile settings,
//!  and a monitor proving its event listeners are registered before the hosted command starts.
//! Any missing or exiting part is an error naming it,
//!  and dropping this value stops every part the screen reader started.
//!
//! Startup is split in two steps:
//!  [`ScreenReader::start`] starts the helpers and Orca and returns at once,
//!  while [`ScreenReader::poll_ready`] returns `Ok(false)` until Orca's registration is
//!  observed.
//! The compositor event loop runs during that wait,
//!  so Orca's Gdk startup roundtrip on the nested Wayland socket is answered.

/// Imports the shared accessibility service owner and synchronization types.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
};

/// Imports the duration and instant types for the readiness wait.
use std::time::{
    Duration,
    Instant,
};

/// Imports the owned path types for the socket and log paths.
use std::path::{
    Path,
    PathBuf,
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports structured logging for the started session details.
use tracing::info;

/// Imports the accessibility service.
use crate::a11y_service::A11yService;

/// Imports the Orca command type used by the control command.
use crate::protocol::OrcaCommand;

/// Imports the readiness monitor,
///  the Orca layout and process,
///  the sandbox context,
///  the keyboard monitor,
///  the Orca command client,
///  and the speech capture.
use crate::{
    orca_control::OrcaControl,
    orca_keyboard_monitor::{
        AllowedOrcaRoots,
        KeyEventData,
        OrcaKeyboardMonitor,
    },
    orca_layout::OrcaLayout,
    orca_process::{
        ORCA_READY_BOUND,
        OrcaProcess,
        find_programs,
    },
    orca_readiness::OrcaReadinessMonitor,
    orca_sandbox::OrcaSandboxContext,
    speech_capture::{
        SpeechCapture,
        SpeechRecord,
    },
};

/// Starts a screen reader beside the hosted application.
///
/// What:
///      `pub struct ScreenReaderStart<'a> { ... }`.
///  Borrows the runtime directory,
///  the nested Wayland socket path,
///  the private session bus directory and address,
///  and the optional Orca settings file,
///  and shares the accessibility service.
/// Why:
///       One grouped input keeps the session wiring readable while every path stays borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenReaderStart = {
///   runtimeDirectory: string; waylandSocket: string; sessionBusDirectory: string; sessionBusAddress: string;
///   accessibility: SharedAccessibilityService; settingsFile?: string;
/// };
/// ```
pub struct ScreenReaderStart<'a> {
    /// `XDG_RUNTIME_DIR` holding the session sockets and temporary directories.
    pub runtime_directory: &'a Path,
    /// Path of the nested compositor's Wayland socket.
    pub wayland_socket: &'a Path,
    /// Directory holding the private session bus socket.
    pub session_bus_directory: &'a Path,
    /// Address hosted clients and Orca use as `DBUS_SESSION_BUS_ADDRESS`.
    pub session_bus_address: &'a str,
    /// The running private accessibility service shared with the compositor state.
    pub accessibility: Arc<Mutex<A11yService>>,
    /// Optional Orca GSettings keyfile loaded over the defaults.
    pub settings_file: Option<&'a Path>,
    /// Whether each recorded utterance is forwarded to the user's speech service.
    pub audible_voice: bool,
}

/// Locks the shared accessibility service,
/// recovering from a panic in an earlier holder.
fn lock_accessibility(accessibility: &Mutex<A11yService>) -> MutexGuard<'_, A11yService> {
    return accessibility.lock().unwrap_or_else(PoisonError::into_inner);
}

/// The running private speech capture and isolated Orca of a screen reader session.
///
/// What:
///      `pub struct ScreenReader { ... }`.
///  Owns the Orca process first so dropping it stops Orca before the temporary home is removed,
///  then the readiness monitor,
///  the speech capture,
///  the Orca layout with its kept log directory,
///  and the state of its listener registration.
/// Why:
///       A session keeps the value alive until it ends;
///  its drop order and the process supervisors guarantee no helper outlives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenReader {
///   orca: OrcaProcess; monitor: OrcaReadinessMonitor; speech: SpeechCapture; layout: OrcaLayout;
///   orcaBusName?: string; readyDeadline: Instant;
/// }
/// ```
pub struct ScreenReader {
    /// Isolated Orca inside bubblewrap.
    orca: OrcaProcess,
    /// Monitor that observes Orca's listener registration.
    monitor: OrcaReadinessMonitor,
    /// Private speech-dispatcher recording Orca's speech.
    speech: SpeechCapture,
    /// Keyboard monitor service on the private session bus.
    keyboard_monitor: OrcaKeyboardMonitor,
    /// Client for Orca's D-Bus command interface.
    orca_control: OrcaControl,
    /// Temporary home and kept diagnostic logs.
    layout: OrcaLayout,
    /// The unique bus name of the completed listener registration,
    /// once ready.
    orca_bus_name: Option<String>,
    /// Instant after which an unready Orca fails startup with a timeout error.
    ready_deadline: Instant,
}

/// Starting the screen reader and reading what it recorded.
impl ScreenReader {
    /// Starts the speech capture,
    ///  the readiness monitor,
    ///  and isolated Orca,
    ///  and returns before Orca has registered its listeners.
    ///
    /// What:
    ///      `pub fn start(start: ScreenReaderStart<'_>) -> Result<Self>`.
    ///  Finds the host programs,
    ///  creates the temporary home and keyfile,
    ///  starts the speech-dispatcher capture and the monitor,
    ///  and starts the sandboxed Orca.
    ///  Readiness is checked later by [`ScreenReader::poll_ready`] while the event loop runs.
    /// Why:
    ///       Orca's Gdk import connects to the nested Wayland display and waits for a
    ///  roundtrip,
    ///  which the compositor can answer only while its event loop is running.
    ///
    /// # Errors
    ///
    /// Fails naming the missing or broken part:
    ///  a host program,
    ///  the settings file,
    ///  the speech capture,
    ///  the monitor,
    ///  or Orca's start.
    pub fn start(start: ScreenReaderStart<'_>) -> Result<Self> {
        let programs =
            find_programs().context("finding the programs for the Orca screen reader")?;
        let layout = OrcaLayout::create(start.runtime_directory, start.settings_file)
            .context("creating the temporary Orca home and settings")?;
        let speech = if start.audible_voice {
            SpeechCapture::start_with_audible_voice()
                .context("starting the private speech capture for Orca with audible voice")?
        } else {
            SpeechCapture::start().context("starting the private speech capture for Orca")?
        };
        let speech_address: String = speech.address().to_owned();
        let speech_directory: PathBuf = speech.directory().to_path_buf();
        let (accessibility_address, accessibility_directory) = {
            let guard = lock_accessibility(&start.accessibility);
            let address: String = guard.accessibility_address().to_owned();
            let directory: PathBuf = guard.accessibility_bus_directory().to_path_buf();
            (address, directory)
        };
        let monitor = OrcaReadinessMonitor::start(&accessibility_address)
            .context("starting the Orca readiness monitor on the accessibility bus")?;
        let allowed_roots = Arc::new(Mutex::new(AllowedOrcaRoots::new(std::process::id())));
        let keyboard_monitor =
            OrcaKeyboardMonitor::start(start.session_bus_address, Arc::clone(&allowed_roots))
                .context("starting the Orca keyboard monitor service")?;
        let context = OrcaSandboxContext {
            runtime_directory: start.runtime_directory,
            wayland_socket: start.wayland_socket,
            session_bus_directory: start.session_bus_directory,
            session_bus_address: start.session_bus_address,
            accessibility_bus_directory: &accessibility_directory,
            accessibility_bus_address: &accessibility_address,
            speech_directory: &speech_directory,
            speech_address: &speech_address,
            layout: &layout,
        };
        let orca = OrcaProcess::start(&context, &programs)
            .context("starting Orca inside its bubblewrap sandbox")?;
        {
            let mut roots = allowed_roots.lock().unwrap_or_else(PoisonError::into_inner);
            roots.set_roots(orca.host_process_roots());
        }
        let orca_control = OrcaControl::connect(start.session_bus_address)
            .context("starting the Orca D-Bus command client")?;
        return Ok(Self {
            orca,
            monitor,
            speech,
            keyboard_monitor,
            orca_control,
            layout,
            orca_bus_name: None,
            ready_deadline: Instant::now() + ORCA_READY_BOUND,
        });
    }

    /// Advances the readiness check without blocking.
    ///
    /// What:
    ///      `pub fn poll_ready(&mut self) -> Result<bool>`.
    ///  Returns `Ok(true)` once Orca's registration is observed,
    ///  `Ok(false)` while it is still registering,
    ///  and an error naming the broken part if Orca exited,
    ///  the accessibility bus closed,
    ///  or the bound passed.
    /// Why:
    ///       The session's startup timer calls this while the compositor serves Orca's Wayland
    ///  connection.
    ///
    /// # Errors
    ///
    /// Fails when Orca exited,
    ///  the monitor reported a closed bus,
    ///  or the registration did not finish within `ORCA_READY_BOUND`.
    pub fn poll_ready(&mut self) -> Result<bool> {
        if self.orca_bus_name.is_some() {
            return Ok(true);
        }
        if let Some(sender) = self.monitor.ready_sender() {
            info!(
                orca_bus_name = %sender,
                orca_debug_log = %self.layout.debug_log().display(),
                orca_stderr_log = %self.layout.stderr_log().display(),
                "Orca is ready and its speech capture is running",
            );
            self.orca_bus_name = Some(sender);
            return Ok(true);
        }
        if let Some(message) = self.monitor.error() {
            bail!(
                "{message}; debug log: {}",
                self.layout.debug_log().display()
            );
        }
        self.orca.ensure_running().with_context(|| {
            return format!(
                "Orca exited before its accessibility event listeners were registered; debug log: {}",
                self.layout.debug_log().display(),
            );
        })?;
        if Instant::now() >= self.ready_deadline {
            bail!(
                "Orca did not register its accessibility event listeners on the accessibility bus within {ORCA_READY_BOUND:?}; debug log: {}",
                self.layout.debug_log().display(),
            );
        }
        return Ok(false);
    }

    /// The unique bus name of Orca's connection on the accessibility bus,
    ///  once registration is complete.
    ///
    /// What:
    ///      `pub fn orca_bus_name(&self) -> Option<&str>`.
    /// Why:
    ///       The registry lists Orca itself as an application under this name;
    ///  the speech command excludes it when checking whether a hosted app registered.
    #[must_use]
    pub fn orca_bus_name(&self) -> Option<&str> {
        return self.orca_bus_name.as_deref();
    }

    /// Orca's kept debug log path.
    ///
    /// What:
    ///      `pub fn debug_log(&self) -> &Path`.
    /// Why:
    ///       Errors name the diagnostic file a developer opens next.
    #[must_use]
    pub fn debug_log(&self) -> &Path {
        return self.layout.debug_log();
    }

    /// Fails when Orca or a speech helper exited.
    ///
    /// What:
    ///      `pub fn check_helpers(&mut self) -> Result<()>`.
    /// Why:
    ///       The session's poll and the speech command both report a broken part by its name.
    ///
    /// # Errors
    ///
    /// Fails with the exited helper's name and status.
    pub fn check_helpers(&mut self) -> Result<()> {
        self.orca.ensure_running()?;
        self.speech.ensure_running()?;
        return Ok(());
    }

    /// Sends one key event to the keyboard monitor and answers whether it was grabbed.
    ///
    /// What:
    ///      `pub fn handle_key(&mut self, event: KeyEventData) -> bool`.
    /// Why:
    ///       The compositor's key filter asks the screen reader before forwarding a key to the
    ///  hosted app,
    ///      and a grabbed key must stay with Orca.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleKey(event: KeyEventData): boolean { return this.keyboardMonitor.handleKey(event); }
    /// ```
    pub fn handle_key(
        &mut self,
        event: KeyEventData,
    ) -> bool {
        return self.keyboard_monitor.handle_key(event);
    }

    /// Runs one Orca D-Bus command after checking that Orca is ready and alive.
    ///
    /// What:
    ///      `pub fn call_orca_command(&mut self, command: &OrcaCommand) -> Result<String>`.
    ///  Checks readiness and helpers first,
    ///  then calls the installed Orca D-Bus interface.
    /// Why:
    ///       A command that cannot reach Orca must fail naming Orca,
    ///  never report success on a dead or unregistered screen reader.
    ///
    /// # Errors
    ///
    /// Fails when Orca is not ready,
    ///  a helper exited,
    ///  or the D-Bus call fails or answers false.
    pub fn call_orca_command(
        &mut self,
        command: &OrcaCommand,
    ) -> Result<String> {
        if !self.poll_ready()? {
            bail!(
                "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
            );
        }
        self.check_helpers()
            .context("checking Orca and its helpers before running a D-Bus command")?;
        if let Some(message) = self.monitor_error() {
            bail!("{message}");
        }
        return self.orca_control.call(command);
    }

    /// Reads the installed Orca version after checking readiness and helpers.
    ///
    /// What:
    ///      `pub fn orca_version(&mut self) -> Result<String>`.
    /// Why:
    ///       An AT Driver session reports the version of the Orca that is running,
    ///  never a stored or guessed one.
    ///
    /// # Errors
    ///
    /// Fails when Orca is not ready,
    ///  a helper exited,
    ///  or the D-Bus call fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// orcaVersion(): string { this.ensureReadyAndHealthy(); return this.orcaControl.version(); }
    /// ```
    pub fn orca_version(&mut self) -> Result<String> {
        if !self.poll_ready()? {
            bail!(
                "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
            );
        }
        self.check_helpers()
            .context("checking Orca and its helpers before reading its version")?;
        if let Some(message) = self.monitor_error() {
            bail!("{message}");
        }
        return self.orca_control.version();
    }

    /// Reads Orca's live speech verbosity after checking readiness and helpers.
    ///
    /// What:
    ///      `pub fn orca_speech_verbosity(&mut self) -> Result<String>`.
    /// Why:
    ///       The AT Driver settings module returns Orca's real setting value.
    ///
    /// # Errors
    ///
    /// Fails when Orca is not ready,
    ///  a helper exited,
    ///  or the D-Bus call fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// orcaSpeechVerbosity(): string { this.ensureReadyAndHealthy(); return this.orcaControl.speechVerbosity(); }
    /// ```
    pub fn orca_speech_verbosity(&mut self) -> Result<String> {
        if !self.poll_ready()? {
            bail!(
                "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
            );
        }
        self.check_helpers()
            .context("checking Orca and its helpers before reading speech verbosity")?;
        if let Some(message) = self.monitor_error() {
            bail!("{message}");
        }
        return self.orca_control.speech_verbosity();
    }

    /// Sets Orca's live speech verbosity after checking readiness and helpers.
    ///
    /// What:
    ///      `pub fn set_orca_speech_verbosity(&mut self, value: &str) -> Result<()>`.
    /// Why:
    ///       The AT Driver setting change must reach Orca or answer an error.
    ///
    /// # Errors
    ///
    /// Fails when Orca is not ready,
    ///  a helper exited,
    ///  or the D-Bus call fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setOrcaSpeechVerbosity(value: string): void { this.ensureReadyAndHealthy(); this.orcaControl.setSpeechVerbosity(value); }
    /// ```
    pub fn set_orca_speech_verbosity(
        &mut self,
        value: &str,
    ) -> Result<()> {
        if !self.poll_ready()? {
            bail!(
                "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
            );
        }
        self.check_helpers()
            .context("checking Orca and its helpers before setting speech verbosity")?;
        if let Some(message) = self.monitor_error() {
            bail!("{message}");
        }
        return self.orca_control.set_speech_verbosity(value);
    }

    /// Reads the highest speech sequence number recorded so far.
    ///
    /// What:
    ///      `pub fn latest_speech_sequence(&mut self) -> Result<u64>`.
    /// Why:
    ///       An AT Driver session starts its event cursor at the current sequence so older
    ///  utterances are not replayed while newer ones still become events.
    ///
    /// # Errors
    ///
    /// Fails when Orca is not ready,
    ///  a helper exited,
    ///  or the speech log is unreadable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// latestSpeechSequence(): number { this.ensureReadyAndHealthy(); return this.speech.latestSequence(); }
    /// ```
    pub fn latest_speech_sequence(&mut self) -> Result<u64> {
        if !self.poll_ready()? {
            bail!(
                "Orca screen reader is not ready yet; its accessibility event listeners are not registered"
            );
        }
        self.check_helpers()
            .context("checking Orca and its helpers before reading the speech sequence")?;
        if let Some(message) = self.monitor_error() {
            bail!("{message}");
        }
        return self.speech.latest_sequence();
    }

    /// Polls once whether speech after `after_sequence` has been quiet for `quiet`.
    ///
    /// What:
    ///      `pub fn poll_since(&mut self, after_sequence: u64, quiet: Duration, start: Instant, timeout: Duration) -> Result<Option<Vec<SpeechRecord>>>`.
    /// Why:
    ///       The control timer calls this without blocking the compositor event loop.
    ///
    /// # Errors
    ///
    /// Fails when the speech helper exited,
    ///  the log is unreadable,
    ///  or the quiet period is not reached within `timeout`.
    pub fn poll_since(
        &mut self,
        after_sequence: u64,
        quiet: Duration,
        start: Instant,
        timeout: Duration,
    ) -> Result<Option<Vec<SpeechRecord>>> {
        return self
            .speech
            .poll_since(after_sequence, quiet, start, timeout);
    }

    /// Fails when the readiness monitor recorded a bus failure after readiness.
    ///
    /// What:
    ///      `pub fn monitor_error(&self) -> Option<String>`.
    /// Why:
    ///       A monitor failure after startup must not leave a speech read waiting on a dead bus.
    #[must_use]
    pub fn monitor_error(&self) -> Option<String> {
        return self.monitor.error();
    }
}

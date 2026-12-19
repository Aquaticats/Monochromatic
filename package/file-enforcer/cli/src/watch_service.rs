//! What:
//!  The systemd user service that runs `file-enforcer watch` over a checkout at login,
//! and the command that installs it.
//! Why:
//!  The owner chose on 2026-12-19 that a systemd user service starts `file-enforcer watch`
//! over the main checkout at login,
//!  with the session-start hook and the push checks' file check
//! as backstops
//! (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
//! section "file-enforcer's watch at login").
//!  The install writes the unit and asks the user manager for no reload:
//! `enable --no-reload` links it into `default.target.wants`,
//! and `start` makes a manager that has not loaded the unit read the file just written
//! (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
//!  A reload of the whole user manager once ended this workstation's desktop session
//! (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`),
//! so no step here runs `daemon-reload`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function renderService(repository: string, binary: string): string
//! export function installWatchService(repository: string, binary: string, unitDirectory: string, enable: boolean): string[]
//! ```

/// Imports `Diagnostic`,
/// `Event`,
/// `EventSink` from `monochromatic_file_enforcer`.
use monochromatic_file_enforcer::{
    diagnostic::Diagnostic,
    event::{
        Event,
        EventSink,
    },
};
/// Imports `fs`,
/// `Path`,
/// `PathBuf`.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    thread,
    time::{
        Duration,
        Instant,
    },
};

/// The service unit's file name.
pub const SERVICE_NAME: &str = "file-enforcer-watch.service";

/// The memory ceiling for the service's whole control group.
/// Why:
/// Measured on the installed service's whole cgroup on 2026-12-19:
/// `memory.peak` reached 56,868,864 bytes after hand-edit rounds at a 256M runtime cap;
/// 128M is about 2.4 times that measured peak,
/// leaving room for a full read or write round while still capping a runaway process.
pub const MEMORY_MAX: &str = "128M";

/// The CPU bandwidth ceiling for the service's whole control group.
/// Why:
/// Measured on the installed service's whole cgroup on 2026-12-19:
/// three hand-edit rounds at a 100% runtime `CPUQuota` used 0.432 s of processor time in `cpu.stat`
/// with no throttling,
/// while an earlier 25% quota was throttled 45 periods (3.43 s) across five edits;
/// 100% is one core,
/// enough for an edit to finish without throttling and still a cap on a runaway loop.
pub const CPU_QUOTA: &str = "100%";

/// How long one manager command may take to answer.
/// Why:
/// The same 60 s bound `package/cargo-shadow/cli/src/lean_manager_commands.rs` gives one manager command,
/// so a manager that does not answer cannot hold the install forever.
const COMMAND_LIMIT: Duration = Duration::from_secs(60);

/// How often the bounded wait checks whether the manager command ended.
/// Why:
/// The standard library has no timed wait;
/// a short poll keeps the wait bounded without another dependency.
const WAIT_POLL: Duration = Duration::from_millis(10);

/// How long the install waits for the manager to let go of a unit it already holds.
/// Why:
/// The troubleshooting record measured the manager letting go 68 to 152 ms after a stop
/// (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`),
/// so 5 s is many times that delay.
const MANAGER_LET_GO: Duration = Duration::from_secs(5);

/// How long to wait between two questions about units the manager holds.
/// Why:
/// The same 100 ms poll `package/cargo-shadow/cli/src/lean_manager_commands.rs` uses,
/// short against the 5 s bound and cheap for a manager that lets go at once.
const MANAGER_LOOK_AGAIN: Duration = Duration::from_millis(100);

/// What:
///  The unit text that runs `watch` over one repository at login.
/// Why:
///  The unit names the checkout it watches and the installed executable it runs,
/// carries the memory and CPU ceilings with the whole-cgroup measurement beside them,
/// and is wanted by `default.target` so a login starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderService(repository: string, binary: string): string
/// ```
pub fn render_service(
    repository: &Path,
    binary: &Path,
) -> String {
    return format!(
        "# Keeps the generated files of {repository} current all day and reverts hand edits with one notification.\n\
         # Installed by `file-enforcer watch-service install`: it writes this file, enables it without a reload,\n\
         # and starts it by name. The owner chose this service on 2026-12-19\n\
         # (doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md,\n\
         # section \"file-enforcer's watch at login\"); the session-start hook and the push checks' file check stay as backstops.\n\
         [Unit]\n\
         Description=Keep the generated files of {repository} current (file-enforcer watch)\n\
         Documentation=file://{repository}/package/file-enforcer/cli/README.md\n\
         \n\
         [Service]\n\
         Type=simple\n\
         WorkingDirectory={repository}\n\
         # notify-send and the watch executable are found from this path; the user manager supplies the session bus.\n\
         Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin:/bin\n\
         ExecStart={binary} watch\n\
         # Size of the installed service's whole cgroup on 2026-12-19: memory.peak 56,868,864 bytes\n\
         # after hand-edit rounds at a 256M runtime cap, so MemoryMax is about 2.4 times that peak.\n\
         # cpu.stat used 0.432 s across three hand-edit rounds at a 100% runtime CPUQuota with no throttling;\n\
         # at 25% it was throttled 45 periods (3.43 s) across five rounds, so CPUQuota is one core.\n\
         MemoryMax={memory_max}\n\
         CPUQuota={cpu_quota}\n\
         # A watch that fails is started again at the manager's default restart pace; its start limit stops a persistent failure.\n\
         Restart=on-failure\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        repository = repository.display(),
        binary = binary.display(),
        memory_max = MEMORY_MAX,
        cpu_quota = CPU_QUOTA,
    );
}

/// What:
///  The directory a user manager reads unit files from:
///  `$XDG_CONFIG_HOME/systemd/user` when that variable names an absolute directory,
///  and `$HOME/.config/systemd/user` otherwise.
/// Why:
///  `systemd.unit(5)` names both locations for user units,
/// and the task writes the account's default folder when no XDG config home is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitDirectoryFrom(home: string, xdgConfigHome: string | undefined): string
/// ```
pub fn unit_directory_from(
    home: &Path,
    xdg_config_home: Option<&Path>,
) -> PathBuf {
    if let Some(config_home) = xdg_config_home
        && config_home.is_absolute()
    {
        return config_home.join("systemd").join("user");
    }
    return home.join(".config").join("systemd").join("user");
}

/// What:
///  The unit directory for this process's environment.
/// Why:
///  The install command writes the account's user unit folder without a flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultUnitDirectory(): string
/// ```
pub fn default_unit_directory() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from);
    return unit_directory_from(&home, xdg.as_deref());
}

/// What:
///  The repository's installed `file-enforcer` link.
/// Why:
///  The unit starts the checkout's own chromapm exposure link,
/// as the other services of this repository start theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchBinary(repository: string): string
/// ```
pub fn watch_binary(repository: &Path) -> PathBuf {
    let chromapm = repository
        .join(".cache")
        .join("chromapm-bin")
        .join("file-enforcer");
    if chromapm.exists() {
        return chromapm;
    }
    return repository
        .join(".cache")
        .join("toolchain-bin")
        .join("file-enforcer");
}

/// What:
///  Run one `systemctl --user --no-ask-password` call under a deadline and return its standard output.
/// Why:
///  Every manager call names the user manager,
/// never waits for a password,
/// and ends even when the manager does not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSystemctl(arguments: string[]): string  // throws
/// ```
fn run_systemctl(arguments: &[&str]) -> Result<String, String> {
    let mut words: Vec<&str> = vec!["--user", "--no-ask-password"];
    words.extend_from_slice(arguments);
    let mut invocation = Command::new("systemctl");
    invocation
        .args(&words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match invocation.spawn() {
        Ok(child) => child,
        Err(error) => {
            return Err(format!(
                "could not run systemctl {}: {error}",
                words.join(" ")
            ));
        }
    };
    let deadline = Instant::now() + COMMAND_LIMIT;
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                let output = match child.wait_with_output() {
                    Ok(output) => output,
                    Err(error) => {
                        return Err(format!(
                            "could not read the answer of systemctl {}: {error}",
                            words.join(" ")
                        ));
                    }
                };
                if output.status.success() {
                    return Ok(String::from_utf8_lossy(&output.stdout).to_string());
                }
                let complaint = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err(format!(
                    "systemctl {} failed: {complaint}",
                    words.join(" ")
                ));
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "systemctl {} did not answer within {} s",
                        words.join(" "),
                        COMMAND_LIMIT.as_secs()
                    ));
                }
                thread::sleep(WAIT_POLL);
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "could not wait for systemctl {}: {error}",
                    words.join(" ")
                ));
            }
        }
    }
}

/// What:
///  Say whether `systemctl` refused because it does not know the unit.
/// Why:
///  A unit the manager does not hold has no failed state to clear and nothing to stop,
/// so those refusals are the state the install wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absentUnit(reason: string): boolean
/// ```
fn absent_unit(reason: &str) -> bool {
    for needle in ["does not exist", "not loaded", "not found", "No such file"] {
        if reason.contains(needle) {
            return true;
        }
    }
    return false;
}

/// What:
///  Ask the manager which units it holds for this service without loading the unit.
/// Why:
///  `list-units` names only units the manager already holds,
/// while `show` or `is-active` would load the file and hide whether the manager held an older copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldUnits(): string[]  // throws
/// ```
fn held_units() -> Result<Vec<String>, String> {
    let answered = run_systemctl(&[
        "list-units",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
        SERVICE_NAME,
    ])?;
    let mut lines: Vec<String> = Vec::new();
    for line in answered.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }
    return Ok(lines);
}

/// What:
///  Clear the last run of the service,
///  treating a unit the manager does not hold as already clear.
/// Why:
///  A failed unit stays loaded until its state is cleared,
/// and a loaded unit is an older copy the manager would not read again without a reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetFailed(): void  // throws
/// ```
fn reset_failed() -> Result<(), String> {
    return match run_systemctl(&["reset-failed", SERVICE_NAME]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not clear the last run of {SERVICE_NAME}, so the manager keeps its unit loaded: {reason}"
        )),
    };
}

/// What:
///  Stop the service,
///  treating a unit the manager does not hold as already stopped.
/// Why:
///  A stopped service leaves the manager's loaded copy free to be collected,
/// which is what lets the next start read the newly written file without a reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopLoadedService(): void  // throws
/// ```
fn stop_loaded_service() -> Result<(), String> {
    return match run_systemctl(&["stop", SERVICE_NAME]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not stop {SERVICE_NAME}, so the manager may keep the copy it holds: {reason}"
        )),
    };
}

/// What:
///  Wait,
///  bounded,
///  until the manager lists no unit for this service.
/// Why:
///  A manager that lists none reads the service file again when it next loads the unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForManagerToLetGo(): string[]  // throws
/// ```
fn wait_for_manager_to_let_go() -> Result<Vec<String>, String> {
    let began = Instant::now();
    loop {
        let held = held_units()?;
        if held.is_empty() {
            return Ok(held);
        }
        if began.elapsed() > MANAGER_LET_GO {
            return Ok(held);
        }
        thread::sleep(MANAGER_LOOK_AGAIN);
    }
}

/// What:
///  Write the service unit for one checkout and,
/// when asked,
/// enable it without reloading the manager and start it by name.
/// Why:
///  `enable --no-reload` writes the `default.target.wants` link without a whole-manager reload,
/// and `start` makes a manager that has not loaded the unit read the file this call just wrote.
/// When the manager already holds the unit,
///  stopping it and waiting for the manager to let it go
/// makes the next start read the file just written rather than the copy the manager held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installWatchService(repository: string, binary: string, unitDirectory: string, enable: boolean): string[]  // throws
/// ```
pub fn install_watch_service(
    repository: &Path,
    binary: &Path,
    unit_directory: &Path,
    enable: bool,
) -> Result<Vec<String>, String> {
    if !binary.is_file() {
        return Err(format!(
            "{} does not exist or is not a file; install file-enforcer for this checkout first",
            binary.display()
        ));
    }
    if let Err(error) = fs::create_dir_all(unit_directory) {
        return Err(format!("{}: {error}", unit_directory.display()));
    }
    let service = unit_directory.join(SERVICE_NAME);
    if let Err(error) = fs::write(&service, render_service(repository, binary)) {
        return Err(format!("{}: {error}", service.display()));
    }
    let mut lines: Vec<String> = vec![format!("wrote {}", service.display())];
    if !enable {
        lines.push(format!(
            "{SERVICE_NAME} was written and not enabled (--no-enable); enable and start it with `systemctl --user --no-ask-password enable --no-reload {SERVICE_NAME}` and `systemctl --user --no-ask-password start {SERVICE_NAME}`"
        ));
        return Ok(lines);
    }
    let held = match held_units() {
        Ok(held) => held,
        Err(reason) => {
            return Err(format!(
                "{reason}; {} is written and {SERVICE_NAME} was not touched",
                service.display()
            ));
        }
    };
    if !held.is_empty() {
        reset_failed()?;
        stop_loaded_service()?;
        let still_held = wait_for_manager_to_let_go()?;
        if !still_held.is_empty() {
            let restart_note = match run_systemctl(&["start", SERVICE_NAME]) {
                Ok(_) => String::from("the older words were started again"),
                Err(reason) => format!("starting the older words also failed: {reason}"),
            };
            return Err(format!(
                "the manager still holds {SERVICE_NAME} as it read it ({}); the unit file at {} is read at the manager's next boot, or at the next login after every session of this account ended when the account does not linger, or after a reload a person runs (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`); {restart_note}",
                still_held.join(" | "),
                service.display()
            ));
        }
        lines.push(format!(
            "stopped the loaded {SERVICE_NAME} and waited for the manager to let it go"
        ));
    }
    if let Err(reason) = run_systemctl(&["enable", "--no-reload", SERVICE_NAME]) {
        return Err(format!(
            "{reason}; {SERVICE_NAME} is written at {} and is not enabled",
            service.display()
        ));
    }
    lines.push(format!("enabled {SERVICE_NAME} without a reload"));
    if let Err(reason) = run_systemctl(&["start", SERVICE_NAME]) {
        return Err(format!(
            "{reason}; {SERVICE_NAME} is enabled and not started"
        ));
    }
    lines.push(format!("started {SERVICE_NAME}"));
    if let Ok(state) = run_systemctl(&["is-active", SERVICE_NAME]) {
        let answer = state.trim();
        if !answer.is_empty() {
            lines.push(format!("{SERVICE_NAME} is {answer}"));
        }
    }
    return Ok(lines);
}

/// What:
///  Report the install outcome to the command line's event sink.
/// Why:
///  Every line the command prints stays one JSON event,
/// with the written unit and each install line in its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportInstall(repository: string, options: InstallOptions, sink: EventSink): number
/// ```
pub fn install_and_report(
    repository: &Path,
    binary: &Path,
    unit_directory: &Path,
    enable: bool,
    sink: &mut dyn EventSink,
) -> i32 {
    match install_watch_service(repository, binary, unit_directory, enable) {
        Ok(lines) => {
            let mut event = Event::new(
                "result",
                "watch-service-installed",
                &lines.join("; "),
            );
            event.set_field(
                "unit",
                serde_json::Value::from(
                    unit_directory.join(SERVICE_NAME).display().to_string(),
                ),
            );
            event.set_field("lines", serde_json::Value::from(lines));
            sink.emit(event);
            return 0;
        }
        Err(reason) => {
            let error = Diagnostic::new("watch-service-install-failed", &reason);
            sink.emit(error.to_event("error"));
            return 1;
        }
    }
}

/// Keep behavior controls out of release artifacts.
#[cfg(test)]
#[path = "watch_service_tests.rs"]
mod watch_service_tests;

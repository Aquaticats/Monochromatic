//! What:
//! Mechanism F,
//! the systemd user service that keeps `cargo-shadow lean run` running,
//! and the command that installs it.
//! Why:
//! Dormant worktrees,
//! busy-skipped directories and expired grace periods are retried without a cargo run
//! (`doc/planning/lean-build-dirs.md`,
//! option F).
//! The owner,
//! 2026-11-11:
//! "Make the cleanups a systemd service that runs continuously."
//! That replaced option F's once-a-day timer:
//! on 2026-11-11 the build volume held 6.5 MB free at 13:13,
//! hours before the daily pass,
//! and a manual pass hit its own deadline before it reached every profile directory.
//! The owner's earlier rule still bounds how it starts:
//! "Were you implying our wrapper or something in it auto starts itself on system startup or user login?
//! It should never do that!
//! Follow Bazel."
//! then "Systemd units are fine."
//! So nothing in cargo-shadow starts itself:
//! the installer writes the unit,
//! `systemctl --user enable --no-reload --now` links it into the user manager without a reload
//! and only then does the manager start it on the words of the file it just wrote,
//! or the manager lets go of the copy it already holds
//! (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
//! Each pass ends on its own deadline,
//! the unit kills a pass that outlasts `RuntimeMaxSec`,
//! and the next pass starts `PAUSE_BETWEEN_PASSES_SECONDS` after the last one ended,
//! for as long as the user manager runs:
//! `Restart=always` with `StartLimitIntervalSec=0`,
//! so a pass that finds nothing never stops the loop.
//! The service shows nothing on the desktop (no bus address,
//! no desktop message) and writes to the journal.
//! The once-a-day timer this installer wrote before is stopped,
//! disabled and removed,
//! and no timer is written again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function renderService(repository: string, binary: string): string
//! ```

/// Files and paths.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports how this program runs a manager command.
use crate::lean_manager_commands::run_for_the_install;
/// Imports the names this file uses from `crate::lean_policy`.
use crate::lean_policy::{
    PAUSE_BETWEEN_PASSES_SECONDS,
    RUN_DEADLINE_SECONDS,
};
/// Re-exports the manager's absent-unit answer under the name the service unit tests use.
pub(crate) use monochromatic_installing_a_user_unit::manager_commands::absent_unit;
/// Imports the reload-free manager steps this file uses,
/// which `podman-shadow lean` uses too.
use monochromatic_installing_a_user_unit::{
    manager_commands::{
        held_units,
        make_the_manager_let_go,
        systemctl,
    },
    older_words::{
        WhatRuns,
        the_lingering_answer_of,
        the_older_words_sentence,
    },
};

/// The service unit's file name.
pub const SERVICE_NAME: &str = "cargo-shadow-lean.service";

/// The file name of the once-a-day timer this installer wrote before 2026-11-11.
/// It is no longer written:
/// `install_service` stops and disables it and removes its file.
pub const TIMER_NAME: &str = "cargo-shadow-lean.timer";

/// The time `RuntimeMaxSec` grants one pass above the run's own deadline:
/// thirty minutes,
/// for the one large tree whose deletion outlasts the run's own bound
/// (`doc/planning/lean-build-dirs.md`).
pub const RUNTIME_SLACK_SECONDS: u64 = 1_800;

/// What:
/// `pub fn render_service(repository: &Path, binary: &Path) -> String` is the service unit.
/// Why:
/// It runs the installed binary from the main checkout in a loop under limits sized for an I/O-bound job:
/// disk weight 5 (never above 10),
/// two threads of CPU,
/// 4 GiB of memory,
/// and a runtime bound above the run's own deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const renderService = (repository: string, binary: string): string
/// ```
pub fn render_service(
    repository: &Path,
    binary: &Path,
) -> String {
    return format!(
        "# Keeps the build folders lean continuously: every pass of `cargo-shadow lean run` ends on its own deadline,\n\
         # and the next one starts after a pause that follows what the pass cost, at least {pause} s,\n\
         # for as long as the user manager runs.\n\
         # Installed and enabled by `cargo-shadow lean service-install`. It replaced the once-a-day timer of\n\
         # doc/planning/lean-build-dirs.md option F (owner, 2026-11-11: \"Make the cleanups a systemd service that runs continuously.\").\n\
         [Unit]\n\
         Description=Remove build folders, run records, toolchains and container images nothing needs, continuously (cargo-shadow lean run)\n\
         Documentation=file://{repository}/doc/planning/lean-build-dirs.md\n\
         # A pass that finds nothing ends quickly, and it must never stop the loop: the pause below is many times the\n\
         # measured cost of such a pass, so the loop cannot become a busy loop, and a restart is never given up on.\n\
         StartLimitIntervalSec=0\n\n\
         [Service]\n\
         Type=simple\n\
         WorkingDirectory={repository}\n\
         Environment=PATH=%h/.local/bin:%h/.cargo/bin:/usr/local/bin:/usr/bin:/bin\n\
         Environment=CARGO_SHADOW_LEAN_SERVICE_PAUSE=1\n\
         ExecStart={binary} lean run\n\
         # Nothing here may wait forever: each pass obeys the run's own deadline, and this kills one that outlasts it.\n\
         RuntimeMaxSec={runtime_max}\n\
         Restart=always\n\
         RestartSec={pause}s\n\
         CPUQuota=200%\n\
         MemoryMax=4G\n\
         TasksMax=512\n\
         IOWeight=5\n\
         Nice=15\n\
         IOSchedulingClass=idle\n\n\
         # The user manager starts it at login, and only because a person enabled it: nothing here starts itself.\n\
         [Install]\n\
         WantedBy=default.target\n",
        pause = PAUSE_BETWEEN_PASSES_SECONDS,
        repository = repository.display(),
        binary = binary.display(),
        runtime_max = RUN_DEADLINE_SECONDS + RUNTIME_SLACK_SECONDS,
    );
}

/// What:
/// `fn stop_old_timer() -> Result<String, String>` stops and disables the once-a-day timer an older install enabled.
/// Why:
/// A running timer would start a second pass beside the continuous service,
/// and the link `enable` left in the manager's `timers.target.wants` would come back after the file is gone,
/// so the timer is stopped and disabled before its file is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopOldTimer(): string  // throws
/// ```
fn stop_old_timer() -> Result<String, String> {
    return match systemctl(
        run_for_the_install,
        &["disable", "--no-reload", "--now", TIMER_NAME],
    ) {
        Ok(_) => Ok(format!("stopped and disabled {TIMER_NAME}")),
        Err(reason) if absent_unit(&reason) => Ok(format!(
            "{TIMER_NAME} was not enabled in the user manager, so there was nothing to stop"
        )),
        Err(reason) => Err(format!(
            "could not stop {TIMER_NAME}, so the daily pass would still run: {reason}"
        )),
    };
}

/// What an install wrote and whether the manager is running those written words.
/// Why:
/// A manager that keeps an older copy of the service runs those words instead of the file this install wrote,
/// and the command ends one while still printing every line of what it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceInstallOutcome = { lines: string[]; complete: boolean };
/// ```
pub struct ServiceInstallOutcome {
    /// The lines this install reports,
    /// in the order a person reads them.
    pub lines: Vec<String>,
    /// True when the service was enabled and started on the words of the written file,
    /// false when the manager kept its older copy and the service was started again on those words.
    pub complete: bool,
}

/// What:
/// `pub fn install_service_outcome(repository: &Path, binary: &Path, unit_directory: &Path, enable: bool) -> Result<ServiceInstallOutcome, String>`
/// writes the service,
/// stops and removes the once-a-day timer it once wrote,
/// and,
/// when asked,
/// lets the manager read the written file without reloading it and enables the service.
/// Why:
/// It is the only place anything of this tool is made to start by itself,
/// and only because the user ran it;
/// a manager that keeps the older copy gets a sentence a person can act on instead of a reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installServiceOutcome(repository: string, binary: string, unitDirectory: string, enable: boolean): ServiceInstallOutcome  // throws
/// ```
pub fn install_service_outcome(
    repository: &Path,
    binary: &Path,
    unit_directory: &Path,
    enable: bool,
) -> Result<ServiceInstallOutcome, String> {
    if !binary.is_file() {
        return Err(format!(
            "{} does not exist; run `pants --no-pantsd run //:chromapm.install` first so the installed cargo-shadow is linked there",
            binary.display()
        ));
    }
    if let Err(error) = fs::create_dir_all(unit_directory) {
        return Err(format!("{}: {error}", unit_directory.display()));
    }
    let service: PathBuf = unit_directory.join(SERVICE_NAME);
    let timer: PathBuf = unit_directory.join(TIMER_NAME);
    let mut lines: Vec<String> = Vec::new();
    // The daily pass must not outlive this install, so it is stopped before anything else,
    // and nothing is removed until the file that replaces it is written.
    if enable {
        let stopped: String = stop_old_timer()?;
        lines.push(stopped);
    }
    if let Err(error) = fs::write(&service, render_service(repository, binary)) {
        return Err(format!("{}: {error}", service.display()));
    }
    lines.push(format!("wrote {}", service.display()));
    match fs::remove_file(&timer) {
        Ok(()) => lines.push(format!(
            "removed {}, the once-a-day timer; the run is continuous now",
            timer.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", timer.display())),
    }
    if enable {
        let held: Vec<String> = match held_units(run_for_the_install, &[SERVICE_NAME]) {
            Ok(held) => held,
            Err(reason) => {
                return Err(format!(
                    "could not ask the user manager which units it holds, so the service file is written in {} and no unit was started or stopped: {reason}",
                    unit_directory.display()
                ));
            }
        };
        let still_held: Vec<String> = if held.is_empty() {
            held
        } else {
            make_the_manager_let_go(
                run_for_the_install,
                SERVICE_NAME,
                SERVICE_NAME,
                &[SERVICE_NAME],
            )?
        };
        if !still_held.is_empty() {
            let lingering = the_lingering_answer_of(run_for_the_install);
            if let Err(reason) = systemctl(run_for_the_install, &["start", SERVICE_NAME]) {
                return Err(format!(
                    "could not start {SERVICE_NAME} with the words the manager holds, so the service is stopped and the file {} is written: {reason}",
                    service.display()
                ));
            }
            // The parts of the shared sentence that are this program's own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const runs = { now: '...', consequence: '...', written: '...' };
            // ```
            let runs = WhatRuns {
                now: "the service runs again, with the OLDER words the manager holds as it read them",
                consequence: "the cleanup keeps running under those words",
                written: "the file this install wrote is read",
            };
            lines.push(the_older_words_sentence(&runs, &still_held, lingering));
            return Ok(ServiceInstallOutcome {
                lines,
                complete: false,
            });
        }
        if let Err(reason) = systemctl(
            run_for_the_install,
            &["enable", "--no-reload", "--now", SERVICE_NAME],
        ) {
            return Err(format!(
                "could not enable {SERVICE_NAME}, so the units are written in {} and {SERVICE_NAME} is stopped, and no pass runs until you start it with `systemctl --user start {SERVICE_NAME}`: {reason}",
                unit_directory.display()
            ));
        }
        lines.push(format!("enabled {SERVICE_NAME}: a pass runs now, each pass ends on its own deadline, and the next starts {PAUSE_BETWEEN_PASSES_SECONDS} s after it"));
        if let Ok(state) = systemctl(run_for_the_install, &["is-active", SERVICE_NAME]) {
            let answer: &str = state.trim();
            if !answer.is_empty() {
                lines.push(format!("{SERVICE_NAME} is {answer}"));
            }
        }
    } else {
        lines.push(format!("{SERVICE_NAME} was written and not enabled (--no-enable); if {TIMER_NAME} is still enabled in the user manager, `systemctl --user disable --now {TIMER_NAME}` removes the link it left"));
    }
    return Ok(ServiceInstallOutcome {
        lines,
        complete: true,
    });
}

/// What:
/// `pub fn install_service(repository: &Path, binary: &Path, unit_directory: &Path, enable: bool) -> Result<Vec<String>, String>`
/// runs {@link install_service_outcome} and answers its lines when the install completed.
/// Why:
/// The older callers and tests read the lines alone;
/// the command reads the outcome so it can end one when the manager kept the older copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installService(repository: string, binary: string, unitDirectory: string, enable: boolean): string[]  // throws
/// ```
pub fn install_service(
    repository: &Path,
    binary: &Path,
    unit_directory: &Path,
    enable: bool,
) -> Result<Vec<String>, String> {
    let outcome: ServiceInstallOutcome =
        install_service_outcome(repository, binary, unit_directory, enable)?;
    if !outcome.complete {
        return Err(outcome.lines.join("\n"));
    }
    return Ok(outcome.lines);
}

/// The tests of the service units.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_service_units_tests.rs"]
mod lean_service_units_tests;

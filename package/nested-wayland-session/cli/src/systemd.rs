//! systemd-based CPU,
//!  memory,
//!  task and disk isolation for the hosted app,
//!  with graceful degradation.
//!
//! To keep a steady 60fps capture even when the hosted app is CPU-greedy,
//!  the app can be launched inside a transient systemd user scope with a `CPUQuota` (a hard cap on total CPU time),
//!  a low `CPUWeight` (so it yields to the compositor under contention),
//!  a `MemoryMax`,
//!  a `TasksMax` and a low `IOWeight` (so a runaway app cannot exhaust the host).
//!  That reserves headroom for the render thread and encoder pool.
//!  When systemd is unavailable
//! (no `systemd-run`,
//!  or no running user manager) the app is launched directly instead,
//! with a warning:
//!  isolation is a robustness enhancement,
//!  never a hard requirement.

/// What:
///      `use std::process::Command;`.
///  The process-spawn builder.
/// Why:
///       This module builds the `Command` (either `systemd-run ...` or the app directly).
use std::process::Command;

/// What:
///      `use tracing::{info, warn};`.
///  Log macros.
/// Why:
///       Announce the isolation applied,
///  or warn when degrading.
use tracing::{
    info,
    warn,
};

/// Resource-isolation settings for the hosted app.
///
/// What:
///      `pub struct Isolation { pub enabled: bool, pub cpu_quota_percent: Option<u32>, pub cpu_weight: Option<u32> }`.
///  `cpu_quota_percent` is a percent of ONE core
///           (so `800` means eight cores' worth),
///           positive and up to systemd's parser limit of 21474836;
///  `cpu_weight` is systemd's 1..=10000 relative share.
/// Why:
///       One value describing how the app should be constrained.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Isolation = { enabled: boolean; cpuQuotaPercent?: number; cpuWeight?: number };
/// ```
pub struct Isolation {
    /// Whether to launch the app inside a resource-controlled systemd scope.
    pub enabled: bool,
    /// Optional hard CPU cap,
    ///  in percent of a single core (`800` = 8 cores).
    pub cpu_quota_percent: Option<u32>,
    /// Optional relative CPU share (systemd `CPUWeight`,
    ///  1..=10000).
    pub cpu_weight: Option<u32>,
    /// Optional memory cap of the app scope,
    ///  as a systemd `MemoryMax` value such as `4G`.
    pub memory_max: Option<String>,
    /// Optional limit on the threads and processes of the app scope,
    ///  as a systemd `TasksMax` count.
    pub tasks_max: Option<u32>,
}

/// What:
///      `const DEFAULT_APP_MEMORY_MAX: &str = "4G";`.
///  The memory cap of the app scope when no `--app-memory-max` is given.
///  `&str` is a borrowed text slice baked into the program (not `String`,
///           which would allocate at run time for a value that never changes).
/// Why:
///       Measured on 2026-11-07 on the one app this fixture hosts in its tests,
///  the music player,
///           inside the nested compositor:
///  its process peaked at 138828 KiB resident (`VmHWM`) over a full 122-check end-to-end run
///           (`package/music-player/desktop-e2e`).
///  4G is about thirty times that peak,
///           because the hosted app can be any program and a cap that kills a heavier one without a hint is worse than a loose one.
///  Raise it with `--app-memory-max` for an app that needs more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_APP_MEMORY_MAX = "4G";
/// ```
const DEFAULT_APP_MEMORY_MAX: &str = "4G";

/// What:
///      `const DEFAULT_APP_TASKS_MAX: u32 = 512;`.
///  The limit on threads and processes of the app scope when no `--app-tasks-max` is given.
///  `u32` is an unsigned 32-bit whole number (not `usize`,
///           which changes width with the machine,
///           and not `i32`,
///           which allows negative values systemd rejects).
/// Why:
///       A control group counts threads as well as processes.
///  The music player ran at most 66 threads in the same measurement as `DEFAULT_APP_MEMORY_MAX`,
///           and 512 is a power of two about eight times that,
///           because a start that hits the limit fails with a bare `EAGAIN` that names no limit.
///  Raise it with `--app-tasks-max`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_APP_TASKS_MAX: number = 512;
/// ```
const DEFAULT_APP_TASKS_MAX: u32 = 512;

/// What:
///      `const APP_IO_WEIGHT: u32 = 10;`.
///  The disk weight (`IOWeight`) of the app scope.
/// Why:
///       The owner's rule (`CLAUDE.md`,
///  rule RXS) is never above 10,
///           and a scope without the property gets systemd's default of 100.
///  No option raises it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_IO_WEIGHT: number = 10;
/// ```
pub const APP_IO_WEIGHT: u32 = 10;

/// Cores to leave free for the compositor when computing a default CPU quota.
///
/// What:
///      `const RESERVED_FRACTION: usize = 4;`.
///  The default quota reserves `cores / RESERVED_FRACTION` cores (at least one) for the render thread and encoders.
/// Why:
///       A quarter of the machine is a safe reservation for capture at 60fps.
const RESERVED_FRACTION: usize = 4;

/// Default app `CPUWeight` when isolation is enabled without an explicit weight.
///
/// What:
///      `const DEFAULT_APP_WEIGHT: u32 = 20;`.
///  Well below the default 100,
///  so under contention the app yields CPU to the compositor.
/// Why:
///       Bias the scheduler toward the capture pipeline.
const DEFAULT_APP_WEIGHT: u32 = 20;

/// Percent-per-core multiplier for building a `CPUQuota` string.
///
/// What:
///      `const PERCENT_PER_CORE: usize = 100;`.
///  One core is `100%`.
/// Why:
///       Convert a reserved-core count into a quota percentage.
const PERCENT_PER_CORE: usize = 100;

/// Compute the default app CPU quota (percent) for this machine.
///
/// What:
///      `pub fn default_quota_percent() -> u32`.
///  Reserves `cores / RESERVED_FRACTION` cores for the compositor and returns the rest as a percentage.
/// Why:
///       A sensible cap that leaves capture headroom without an explicit flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultQuotaPercent(): number { ... }
/// ```
pub fn default_quota_percent() -> u32 {
    // What:     `let cores = std::thread::available_parallelism().map(|n| n.get())
    //           .unwrap_or(1);`. Logical core count, or 1 if it cannot be queried.
    // Why:      The basis for the reservation.
    let cores = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1);

    // What:     `let reserved = (cores / RESERVED_FRACTION).max(1);`. Cores held back for
    //           the compositor, at least one.
    // Why:      Guarantee the capture pipeline some CPU no matter the machine size.
    let reserved = (cores / RESERVED_FRACTION).max(1);

    // What:     `let app_cores = cores.saturating_sub(reserved).max(1);`. Cores the app may
    //           use, at least one. `saturating_sub` avoids underflow.
    // Why:      Never cap the app to zero.
    let app_cores = cores.saturating_sub(reserved).max(1);

    // What:     `(app_cores * PERCENT_PER_CORE) as u32`. Convert to a percentage (tail
    //           expression).
    // Why:      systemd's `CPUQuota` is expressed in percent-of-one-core.
    return (app_cores * PERCENT_PER_CORE) as u32;
}

/// What:
///      `const PROBE_PROGRAM: &str = "/bin/true";`.
///  The tiny program the availability probe runs inside a transient scope;
///  `&str` is a borrowed text slice baked into the binary (the sibling of the owned `String`).
/// Why:
///      A scope probe has to run some command;
///  `/bin/true` exits 0 at once and touches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_PROGRAM = "/bin/true";
/// ```
const PROBE_PROGRAM: &str = "/bin/true";

/// Whether `systemd-run` and a user manager are usable here.
///
/// What:
///      `pub fn available() -> bool`.
///  Runs `probe_systemd_run("systemd-run")`,
///  which asks the user manager for a transient scope around `/bin/true`.
/// Why:
///       Decide whether to isolate or degrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function available(): boolean {
///   return probeSystemdRun("systemd-run");
/// }
/// ```
pub fn available() -> bool {
    // What: `probe_systemd_run("systemd-run")` runs the client found on PATH.
    // Why:  The shipped check asks that client whether the user manager answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return probeSystemdRun("systemd-run");
    // ```
    return probe_systemd_run("systemd-run");
}

/// Whether the named `systemd-run` client can start a scope through the user manager.
///
/// What:
///      `fn probe_systemd_run(program: &str) -> bool`.
///  Runs `program --user --scope --collect --quiet --expand-environment=no -- /bin/true`,
///  `&str` a borrowed string slice (the sibling of the owned `String`),
///  and returns whether it exited 0.
/// Why:
///      `--version` never contacts the user manager,
///      so only a scope call shows
///  that the manager answers;
///      the client is a parameter so a test can point it at
///  a stand-in without asking this machine's user manager anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeSystemdRun(program: string): boolean {
///   const status = spawnSync(program, ["--user", "--scope", "--collect", "--quiet", "--expand-environment=no", "--", PROBE_PROGRAM]);
///   return status.status === 0;
/// }
/// ```
fn probe_systemd_run(program: &str) -> bool {
    // What:     `Command::new(program).arg("--user").arg("--scope")... .status()`.
    //           Try to start a transient scope around `/bin/true`, silencing output;
    //           `Option` is Rust's null-free maybe (siblings `Some` and `None`), and
    //           `Result` its success or error.
    // Why:      Starting a scope is the operation `build_child_command` depends on, so its
    //           success proves both the client and a reachable user manager exist.
    let probe = Command::new(program)
        .arg("--user")
        .arg("--scope")
        .arg("--collect")
        .arg("--quiet")
        .arg("--expand-environment=no")
        .arg("--")
        .arg(PROBE_PROGRAM)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    // What: `match probe { Ok(status) => ..., Err(_) => ... }` extracts the exit status or treats a spawn failure as unavailable.
    // Why: A missing client must degrade, never abort the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (probe.ok) return probe.status === 0;
    // return false;
    // ```
    match probe {
        Ok(status) => return status.success(),
        Err(_) => return false,
    }
}

/// Build the `Command` that launches the hosted app,
///  isolated when possible.
///
/// What:
///      `pub fn build_child_command(program: &str, args: &[String], isolation: &Isolation) -> Command`.
///  Returns either a `systemd-run --user --scope ...` command wrapping the app,
///  or the app command directly.
///  The caller sets the Wayland environment on the returned command before spawning.
/// Why:
///       One place that decides between isolated and direct launch,
///  degrading cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildChildCommand(program, args, isolation): Command { ... }
/// ```
///
/// @example
/// ```ts
/// const cmd = buildChildCommand("music-player", ["songs"], { enabled: true, cpuQuotaPercent: 800 });
/// ```
pub fn build_child_command(
    program: &str,
    args: &[String],
    isolation: &Isolation,
) -> Command {
    // What:     `if !isolation.enabled { return direct(program, args); }`. No isolation
    //           requested: launch the app directly.
    // Why:      The default, un-isolated path.
    if !isolation.enabled {
        return direct(program, args);
    }

    // What:     `if !available() { warn!(...); return direct(program, args); }`. Isolation
    //           was requested but systemd is unavailable: degrade to a direct launch with a
    //           warning.
    // Why:      Isolation is best-effort; a missing systemd must not stop the fixture.
    if !available() {
        warn!("systemd-run unavailable; hosting the app WITHOUT CPU isolation (degraded)");
        return direct(program, args);
    }

    // What:     `return systemd_run_command(program, args, isolation);`. The wrapper is built
    //           by the helper below, which does not ask this machine for a user manager.
    // Why:      One place decides the scope, so a test reads the argument vector it hands
    //           `systemd-run` without a manager answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return systemdRunCommand(program, args, isolation);
    // ```
    return systemd_run_command(program, args, isolation);
}

/// Build the `systemd-run --user --scope ...` command that hosts the app.
///
/// What:
///      `pub(crate) fn systemd_run_command(program: &str, args: &[String], isolation: &Isolation) -> Command`
///  is the wrapper command,
///  with every limit as a property,
///  the app behind a separator,
///  and the manager's own reading of a dollar in an argument switched off.
/// Why:
///       The scope is decided in one place,
///  so a test reads the argument vector it would hand `systemd-run` on a machine with no user manager,
///  and `--expand-environment=no` sits where that vector is decided,
///  so a `${NAME}`,
///  a whole `$NAME` or a `$$` in an app argument reaches the app as it was written
///  (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemdRunCommand(program: string, args: string[], isolation: Isolation): Command
/// ```
pub(crate) fn systemd_run_command(
    program: &str,
    args: &[String],
    isolation: &Isolation,
) -> Command {
    // What:     `let mut cmd = Command::new("systemd-run");`. Start the wrapper command.
    // Why:      systemd-run places the app in a resource-controlled transient scope.
    let mut cmd = Command::new("systemd-run");

    // What:     `cmd.args([...]);`. `--user` uses the caller's session manager; `--scope` runs
    //           the app in the caller's context (so it inherits our environment) under a scope
    //           unit; `--collect` garbage-collects the unit when it exits; `--quiet` suppresses
    //           the "Running as unit" notice; `--expand-environment=no` stops the manager from
    //           reading `${NAME}`, a whole `$NAME` or `$$` in the command it is given.
    // Why:      Run the app in a scope we can constrain, transparently to it, and hand it the
    //           arguments it was given.
    cmd.args([
        "--user",
        "--scope",
        "--collect",
        "--quiet",
        "--expand-environment=no",
    ]);

    // What:     `let properties = isolation_properties(isolation);`. Ask the pure helper for
    //           every `--property=NAME=value` argument the scope carries. `isolation` is already
    //           a `&Isolation` (a borrow), so it is passed on as it is.
    // Why:      The limits live in one function that a test can call without a user manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const properties = isolationProperties(isolation);
    // ```
    let properties = isolation_properties(isolation);

    // What:     `cmd.args(&properties);`. Append each property as its own argument.
    //           `&properties` lends the `Vec<String>` read-only.
    // Why:      Each property reaches `systemd-run` as one argument, never through a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cmd.args(properties);
    // ```
    cmd.args(&properties);

    // What:     `cmd.arg("--");`. End of systemd-run options.
    // Why:      Everything after is the app command line.
    cmd.arg("--");

    // What:     `cmd.arg(program); cmd.args(args);`. The app and its arguments.
    // Why:      The command systemd-run runs inside the scope.
    cmd.arg(program);
    cmd.args(args);

    // What:     `info!(...)`. Announce the applied isolation.
    // Why:      Make the constraint visible in logs.
    info!(
        "hosting the app under a systemd scope with {}",
        properties.join(" ")
    );

    // What:     `cmd`. Return the configured wrapper command (tail expression).
    // Why:      The caller adds Wayland env and spawns it.
    return cmd;
}

/// What:
///      `pub fn isolation_properties(isolation: &Isolation) -> Vec<String>`.
///  Returns every `--property=NAME=value` argument of the scope that hosts the app,
///           in order:
///  `CPUQuota`,
///           `CPUWeight`,
///           `MemoryMax`,
///           `TasksMax` and `IOWeight`.
///  `&Isolation` borrows the settings read-only;
///           `Vec<String>` is a growable list of owned strings (not `&[&str]`,
///           because the values are built at run time and must outlive this call).
/// Why:
///       The limits are decided in one pure function,
///  so a test reads them without starting a scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isolationProperties(isolation: Isolation): string[] { ... }
/// ```
pub fn isolation_properties(isolation: &Isolation) -> Vec<String> {
    // What:     `let quota = isolation.cpu_quota_percent.unwrap_or_else(default_quota_percent);`.
    //           `Option<u32>` holds the caller's cap or nothing; `unwrap_or_else` takes the
    //           value when present and otherwise calls `default_quota_percent` (a function
    //           passed as a value, as in TS).
    // Why:      Always cap the app when isolating, so the compositor keeps headroom.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quota = isolation.cpuQuotaPercent ?? defaultQuotaPercent();
    // ```
    let quota = isolation
        .cpu_quota_percent
        .unwrap_or_else(default_quota_percent);

    // What:     `let weight = isolation.cpu_weight.unwrap_or(DEFAULT_APP_WEIGHT);`. The soft
    //           share; `unwrap_or` takes the value when present and otherwise the constant.
    // Why:      Deprioritise the app under contention.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const weight = isolation.cpuWeight ?? DEFAULT_APP_WEIGHT;
    // ```
    let weight = isolation.cpu_weight.unwrap_or(DEFAULT_APP_WEIGHT);

    // What:     `vec![...]` builds a `Vec<String>` from a list; `format!` builds a `String`
    //           like a TS template literal. `APP_IO_WEIGHT` is the fixed disk weight. The last
    //           expression has no `;`, so it is the return value.
    // Why:      Hand the caller the properties in the order they are passed to systemd-run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   `--property=CPUQuota=${quota}%`, `--property=CPUWeight=${weight}`,
    //   `--property=MemoryMax=${memoryMax}`, `--property=TasksMax=${tasksMax}`,
    //   `--property=IOWeight=${APP_IO_WEIGHT}`,
    // ];
    // ```
    // What:     `match &isolation.memory_max { Some(value) => value.clone(), None => ... }`.
    //           `&isolation.memory_max` borrows the `Option<String>` without moving it. `Some(value)`
    //           is the arm taken when the caller named a cap (`value` is a borrowed `&String`);
    //           `.clone()` copies it into a new owned `String`. `None` is the arm taken when nothing
    //           was named; `DEFAULT_APP_MEMORY_MAX.to_string()` turns the borrowed text slice into an
    //           owned `String` so both arms produce the same type.
    // Why:      The scope always carries a memory cap: the caller's, or the measured default.
    // Gotcha:   `.clone()` copies the text; there is no shared reference as in TS strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const memoryMax = isolation.memoryMax ?? DEFAULT_APP_MEMORY_MAX;
    // ```
    let memory_max = match &isolation.memory_max {
        Some(value) => value.clone(),
        None => DEFAULT_APP_MEMORY_MAX.to_string(),
    };

    // What:     `isolation.tasks_max.unwrap_or(DEFAULT_APP_TASKS_MAX)`. The caller's task limit, or the default.
    // Why:      The scope always carries a task limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasksMax = isolation.tasksMax ?? DEFAULT_APP_TASKS_MAX;
    // ```
    let tasks_max = isolation.tasks_max.unwrap_or(DEFAULT_APP_TASKS_MAX);

    return vec![
        format!("--property=CPUQuota={quota}%"),
        format!("--property=CPUWeight={weight}"),
        format!("--property=MemoryMax={memory_max}"),
        format!("--property=TasksMax={tasks_max}"),
        format!("--property=IOWeight={APP_IO_WEIGHT}"),
    ];
}

/// Build a direct (un-isolated) command for the app.
///
/// What:
///      `fn direct(program: &str, args: &[String]) -> Command`.
///  The plain `Command::new(program).args(args)` path.
/// Why:
///       Shared by the disabled and the degraded branches.
fn direct(
    program: &str,
    args: &[String],
) -> Command {
    // What:     `let mut cmd = Command::new(program);`. Build the app command.
    // Why:      Launch the app itself.
    let mut cmd = Command::new(program);

    // What:     `cmd.args(args);`. Its arguments.
    // Why:      Pass the app its own args.
    cmd.args(args);

    // What:     `cmd`. Return it (tail expression).
    // Why:      Hand it back to the caller.
    return cmd;
}

/// Verifies the properties the isolated scope carries.
#[cfg(test)]
#[path = "systemd_tests.rs"]
mod tests;

//! The supervisor loop.
//!
//! What:
//!     `runtime.rs` owns the single COM apartment thread that loads the watch list,
//!     sweeps executable rules and applies firewall plans.
//!     It receives stop and filesystem wake-ups on a channel and arms the watcher beside the sweep timer.
//! Why:
//!     All firewall operations must happen on one thread because COM interface pointers belong to the thread that initialized COM,
//!     and the periodic sweep makes the rule set correct even when filesystem events are missed.
//!
//! # Threading
//!
//! Everything that touches the firewall happens on **this one thread**.
//! `ComFirewall` is deliberately `!Send`:
//! `CoInitializeEx` and `CoUninitialize` are per-thread,
//! so moving it would unbalance them and release an apartment
//! while interface pointers are still live.
//! The SCM's control handler runs on a different thread and does exactly one thing — send on a channel.
//!
//! # Why the timer is the backbone, not the events
//!
//! Live filesystem events are a latency optimisation.
//! `notify` does not reliably surface `ReadDirectoryChangesW` buffer overflow
//! (the fix merged upstream in July 2026 and is unreleased),
//! so events alone cannot guarantee "a rule exists
//! if and only if the executable exists".
//! The periodic sweep is what makes that invariant true,
//! and it also covers service downtime,
//! offline network paths,
//! and watch roots that did not exist yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run(wake, wakeTx, onReady): loop on wake.recvTimeout(300s), reload config, rearm watcher, sweep firewall.
//! ```

/// Import the owned filesystem path type used for watch roots.
/// What:
///     `std::path::PathBuf` is an owned,
/// mutable filesystem path.
///     Its siblings are the borrowed `&Path` and the `String` text type used for display.
/// Why:
///     The watcher configuration is rebuilt on every sweep and must outlive the temporary config value,
///     so each root needs an owned path in the wanted list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const wanted: string[] = [];
/// ```
use std::path::PathBuf;

/// Import the channel receiver,
/// its timeout error and the sender.
/// What:
///     `std::sync::mpsc` is Rust's multi-producer single-consumer channel module.
///     `Receiver<Wake>` is the single waiting end,
///     `RecvTimeoutError` is the timeout/disconnect error enum from `recv_timeout`,
///     and `Sender<Wake>` is the cloning send end.
/// Why:
///     The loop waits for wake-ups with a deadline,
///     and every producer needs the same `Sender<Wake>` type to signal it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Receiver, Sender } from './channel.ts';
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};

/// Import the duration and monotonic instant types.
/// What:
///     `Duration` is a non-negative span of time,
///     while `Instant` is a moment on the monotonic clock used only for elapsed-time measurements.
///     Their sibling `SystemTime` is the wall-clock time used by the pipe's Unix timestamp.
/// Why:
///     The sweep interval is a `Duration`,
///     and each sweep measures its duration with `Instant::now()` so logs report elapsed time safely even if the wall clock changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() for elapsed milliseconds; 300_000 for the timeout interval.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the tracing macros the supervisor logs through.
/// What:
///     `tracing` is the structured logging facade.
///     `error!` writes failure events,
///     `info!` writes lifecycle and sweep summaries,
///     and `warn!` writes recoverable problems such as unreachable watch roots.
/// Why:
///     The loop reports every branch of its work through the subscriber installed by `logging::init`,
///     so the file log explains what the service did and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.error(...), console.info(...), console.warn(...)
/// ```
use tracing::{
    error,
    info,
    warn,
};

/// Import the COM-backed firewall backend.
/// What:
///     `wfwc_core::backend_com::ComFirewall` is the implementation of the firewall backend that talks to COM.
///     The type is `!Send`,
/// meaning it must stay on the thread that created it.
/// Why:
///     This module owns the one COM apartment,
///     so every sweep and plan application uses the single `ComFirewall` instance created here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComFirewall } from '../core/backendCom.ts';
/// ```
use wfwc_core::backend_com::ComFirewall;

/// Import the watch-list configuration record.
/// What:
///     `wfwc_core::config::WatchConfig` is the deserialized watch list,
///     carrying the configured watches and their roots.
/// Why:
///     `rearm_and_sweep` loads it and passes it to both the watcher rebuild and `do_sweep`,
///     so the two act on the same snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WatchConfig } from '../core/config.ts';
/// ```
use wfwc_core::config::WatchConfig;

/// Import the shared config-directory loader and path helpers.
/// What:
///     `wfwc_core::config_store` loads the watch list from disk and exposes `data_dir`,
/// `log_dir` and ACL checks.
///     Its TypeScript analogue is the shared config store module.
/// Why:
///     The service must read the same watch list and protect the same data directory as the CLI,
///     so all those paths come from the shared crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as configStore from '../core/configStore.ts';
/// ```
use wfwc_core::config_store;

/// Import the plan applier.
/// What:
///     `wfwc_core::plan::apply` applies a computed firewall change plan through the backend.
///     Its TypeScript analogue is the plan module's `apply` function.
/// Why:
///     After a sweep computes desired changes,
///     this module is the one that sends them to Windows Firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply } from '../core/plan.ts';
/// ```
use wfwc_core::plan::apply;

/// Import the sweep calculation function.
/// What:
///     `wfwc_core::sweep::sweep` scans discovered executables against the watch configuration and returns a report and plan.
///     Its TypeScript analogue is the sweep module's `sweep` function.
/// Why:
///     Every timer tick and filesystem wake-up recomputes desired state through this shared function,
///     so the service and the CLI's dry-run agree on what should exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweep } from '../core/sweep.ts';
/// ```
use wfwc_core::sweep::sweep;

/// Import the watcher factory and its handle type.
/// What:
///     `crate::watcher` is this binary's filesystem watcher module.
///     `FsWatcher` is the handle that owns the OS watch registrations,
///     while `self` imports the module for its `spawn` function.
/// Why:
///     `rearm_and_sweep` stores an optional `FsWatcher` and replaces it when the watch roots change,
///     and `watcher::spawn` creates the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn as spawnWatcher, type FsWatcher } from './watcher.ts';
/// ```
use crate::watcher::{
    self,
    FsWatcher,
};

/// What:
///     `SWEEP_INTERVAL` is the five-minute `Duration` between periodic full reconciles.
///     It is a `Duration` rather than a millisecond integer because `recv_timeout` and `log` formatting expect that type.
///     The constant's value is the service's single timer period.
/// Why:
///     How often a full reconcile runs when nothing else prompts one.
///     A bounded period makes the rule set self-correcting after missed events or downtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWEEP_INTERVAL_MS = 300_000;
/// ```
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(300);

/// What:
///     `Wake` is the enum of events that bring the supervisor loop out of its wait.
///     Its variants are `Stop` for an SCM or console stop request and `FilesChanged` for a watcher or sync wake-up.
///     An enum is used instead of a boolean or string so every sender names one of the two meanings,
///     and `match` must handle both.
/// Why:
///     The loop wakes up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wake = "stop" | "filesChanged";
/// ```
pub enum Wake {
    /// What:
    ///     `Stop` is the unit variant that asks the supervisor loop to leave its wait and shut down.
    ///     Its siblings `FilesChanged` asks for a reconcile instead,
    ///     and no payload is needed because a stop has no extra data.
    /// Why:
    ///     The SCM control handler and the console Ctrl+C handler need one signal that ends the service cleanly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: "stop" }
    /// ```
    Stop,
    /// What:
    ///     `FilesChanged` is the unit variant that asks the supervisor loop to reload and sweep again.
    ///     It carries no detail,
    ///     unlike a filesystem event path.
    /// Why:
    ///     A watched directory changed.
    ///     Carries no detail:
    ///     the reconciler recomputes desired state from scratch,
    ///     so which file changed is not needed,
    ///     and trusting the event's detail would reintroduce the overflow problem the sweep exists to avoid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: "filesChanged" }
    /// ```
    FilesChanged,
}

/// What:
///     `run` is the supervisor loop itself:
///     verify the data directory,
///     open COM,
///     start the pipe server,
///     run the first sweep and then wait for wake-ups or the timer.
///     It takes `wake: Receiver<Wake>` as the single receiving end,
///     `wake_tx: Sender<Wake>` as the sender that child components clone,
///     and `mut on_ready: impl FnMut()` as a mutable callback that reports readiness after the first sweep.
///     The `impl FnMut()` callback is used instead of a trait object because it runs once inside this generic function.
/// Why:
///     Run until told to stop.
///     All service modes share this loop,
///     and the callback lets the SCM path report Running while console mode prints ready.
///
/// `wake` carries stop requests and coalesced filesystem events.
/// `on_ready` is called once the first sweep is done,
/// so the caller can tell the SCM we are Running rather than StartPending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(wake: Receiver<Wake>, wakeTx: Sender<Wake>, onReady: () => void): void { ... }
/// ```
pub fn run(
    wake: Receiver<Wake>,
    wake_tx: Sender<Wake>,
    mut on_ready: impl FnMut(),
) {
    // Refuse to run if the config directory is writable by unprivileged users.
    // This process is LocalSystem and creates whatever firewall rules the watch
    // list describes, so a writable watch list is a privilege-escalation path.
    // What:     `if let Err(e) = verify_data_dir()` matches the error result of the ACL check.
    // Why:      Any failure to verify the protected ACL must stop startup before this LocalSystem process reads a writable watch list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { verifyDataDir(); } catch (e) { console.error(`refusing to start: ${e}`); return; }
    // ```
    if let Err(e) = verify_data_dir() {
        // Log the refusal to the file log before returning.
        error!("refusing to start: {e}");
        // Also to the Event Log: this failure means the service is not running,
        // so the file log is the last place anyone will think to look.
        // What:     `crate::eventlog::error(...)` writes a failure record with the shared event ID.
        //           `&format!("wfwc-svc refused to start: {e}")` builds an owned message and borrows it for the call.
        // Why:      An administrator looking in Event Viewer must see why the service refused to run even when the log directory is the problem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // eventlog.error(EVENT_FAILED, `wfwc-svc refused to start: ${e}`);
        // ```
        crate::eventlog::error(
            crate::eventlog::EVENT_FAILED,
            &format!("wfwc-svc refused to start: {e}"),
        );
        // Stop before creating the COM firewall or any watcher.
        return;
    }

    // What:     `match ComFirewall::new()` constructs the COM-backed firewall and matches its `Result`.
    //           `Ok(firewall) => firewall` extracts the initialized backend,
    //           while `Err(e)` builds the failure record and returns early.
    // Why:      COM initialization happens once on this thread,
    //           and a failure to reach the firewall leaves nothing useful the service can sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firewall;
    // try { firewall = new ComFirewall(); }
    // catch (e) { console.error(`cannot reach the Windows Firewall: ${e}`); return; }
    // ```
    let firewall = match ComFirewall::new() {
        // The backend initialized its COM apartment on this thread.
        Ok(firewall) => firewall,
        // COM initialization failed before any sweep could run.
        Err(e) => {
            // Explain the COM failure in the file log.
            error!("cannot reach the Windows Firewall: {e}");
            // Report the same failure to the Event Log for administrators who look there first.
            crate::eventlog::error(
                crate::eventlog::EVENT_FAILED,
                &format!("wfwc-svc cannot reach the Windows Firewall: {e}"),
            );
            // Stop without reporting Running or starting the pipe server.
            return;
        }
    };

    // What:     `info!` logs the startup line with the sweep interval in seconds.
    //           `SWEEP_INTERVAL.as_secs()` extracts the whole seconds from the `Duration`.
    // Why:      The log shows the configured timer period so a later delay can be diagnosed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.info(`wfwc-svc started; sweep interval ${SWEEP_INTERVAL.as_secs()}s`);
    // ```
    info!(
        "wfwc-svc started; sweep interval {}s",
        SWEEP_INTERVAL.as_secs()
    );
    // What:     `crate::eventlog::info` writes the started event with the same interval.
    //           `&format!(...)` creates the owned insertion string and passes it by shared reference.
    // Why:      Event Viewer gets the lifecycle start record with the interval an administrator can check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // eventlog.info(EVENT_STARTED, `wfwc-svc started; reconciling every ${SWEEP_INTERVAL.as_secs()}s`);
    // ```
    crate::eventlog::info(
        crate::eventlog::EVENT_STARTED,
        &format!(
            "wfwc-svc started; reconciling every {}s",
            SWEEP_INTERVAL.as_secs()
        ),
    );

    // The pipe server runs on its own thread and never touches COM; requests
    // that need the firewall arrive here as a `Wake`.
    // What:     `wake_tx.clone()` makes a second sender and `crate::pipe::spawn` takes ownership of it.
    // Why:      The pipe thread needs its own sender for the same channel,
    //           while this loop keeps `wake_tx` to clone for the watcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pipe.spawn(wakeTx);
    // ```
    crate::pipe::spawn(wake_tx.clone());

    // Holds the OS watch handles. Rebuilt whenever the set of watch roots
    // changes, which the config-directory watch tells us about promptly.
    // What:     `let mut fs_watcher: Option<FsWatcher> = None;` declares a mutable optional watcher handle.
    //           `Option` is Rust's optional value, and its absent `None` variant means no watcher is armed yet.
    //           The binding is mutable because each sweep may replace the handle.
    // Why:      A config with no folder rules has no watcher,
    //           and a later config change must replace the old handle in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fsWatcher: FsWatcher | undefined = undefined;
    // ```
    let mut fs_watcher: Option<FsWatcher> = None;

    // First sweep before reporting Running, so the service is not announced as
    // healthy while the firewall still reflects a stale watch list.
    // What:     `rearm_and_sweep` gets the firewall by shared borrow, the watcher option by mutable borrow, and the sender by shared borrow.
    // Why:      The first sweep arms the watcher and applies the current watch list before the SCM sees Running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rearmAndSweep(firewall, fsWatcher, wakeTx);
    // ```
    rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
    // Call the caller's ready callback after that first sweep succeeds.
    on_ready();

    // What:     `loop` repeats until a stop wake-up or a closed channel breaks out.
    // Why:      The service must keep waiting for timer ticks and filesystem events for its whole lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `match wake.recv_timeout(SWEEP_INTERVAL)` waits for the next wake-up or the timer deadline.
        //           `Ok(Wake::Stop)` exits the loop,
        //           `Ok(Wake::FilesChanged)` sweeps immediately,
        //           `Err(Timeout)` sweeps on the timer,
        //           and `Err(Disconnected)` exits because no sender remains.
        // Why:      The timer guarantees a periodic reconcile while events and syncs shorten the delay between ticks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (await waitForWakeOrTimeout(wake, SWEEP_INTERVAL)) { ... }
        // ```
        match wake.recv_timeout(SWEEP_INTERVAL) {
            // A stop request from the SCM handler or console mode.
            Ok(Wake::Stop) => {
                // Record that shutdown began cleanly.
                info!("stop requested");
                // Leave the wait loop and run the final stopped reporting below.
                break;
            }
            // A filesystem change or CLI sync asked for an immediate reconcile.
            Ok(Wake::FilesChanged) => {
                // Reload config, rearm if roots changed and sweep now.
                rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
            }
            // The timer expired without any event or stop request.
            Err(RecvTimeoutError::Timeout) => {
                // The periodic sweep is the correctness backbone, so run another reconcile.
                rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
            }
            // The sender is gone, which means the control handler was torn
            // down. Nothing will ever wake us again, so exiting is the only
            // sensible response.
            Err(RecvTimeoutError::Disconnected) => {
                // Warn that the loop is ending because no producer can wake it again.
                warn!("wake channel closed; shutting down");
                // Leave the wait loop because waiting longer could never succeed.
                break;
            }
        }
    }

    // Log the clean stop to the file log.
    info!("wfwc-svc stopped");
    // Record the stopped lifecycle event for Event Viewer.
    crate::eventlog::info(crate::eventlog::EVENT_STOPPED, "wfwc-svc stopped");
}

/// What:
///     `rearm_and_sweep` reloads the watch list,
///     rebuilds the watcher only if its roots changed,
///     then runs one reconcile.
///     It takes `firewall: &ComFirewall` as a shared COM borrow,
///     `fs_watcher: &mut Option<FsWatcher>` as a mutable optional handle,
///     and `wake_tx: &Sender<Wake>` as a shared sender.
/// Why:
///     Reload the config,
///     re-arm the watcher if the roots changed,
///     then reconcile.
///     Every wake-up and timer tick needs the config and watcher to match before sweeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rearmAndSweep(firewall: ComFirewall, fsWatcher: { value?: FsWatcher }, wakeTx: Sender<Wake>): void { ... }
/// ```
fn rearm_and_sweep(
    firewall: &ComFirewall,
    fs_watcher: &mut Option<FsWatcher>,
    wake_tx: &Sender<Wake>,
) {
    // What:     `match config_store::load()` reads the watch list and matches the load result.
    //           `Ok(c) => c` takes the config, while `Err(e)` logs the read failure and returns without sweeping.
    // Why:      A transient or broken config file must not crash the service or apply stale desired state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cfg;
    // try { cfg = configStore.load(); }
    // catch (e) { console.error(`cannot read the watch list: ${e}`); return; }
    // ```
    let cfg = match config_store::load() {
        // The watch list was read and parsed into the shared config record.
        Ok(c) => c,
        // The config could not be read or parsed; skip this sweep.
        Err(e) => {
            // Log the read failure and keep the service alive for the next wake-up.
            error!("cannot read the watch list: {e}");
            // Leave the existing firewall rules unchanged until a later load succeeds.
            return;
        }
    };

    // What:     The chain builds `wanted: Vec<PathBuf>` from `cfg.watches`.
    //           `.iter()` walks the watches by shared reference,
    //           `.map(|w| return PathBuf::from(&w.root))` is a closure that borrows each root and converts it into an owned path,
    //           and `.collect()` gathers the mapped values into a growable `Vec`.
    // Why:      The watcher factory needs an owned slice of roots,
    //           and collecting one vector lets us compare and pass the exact root set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = cfg.watches.map((w) => w.root);
    // ```
    let wanted: Vec<PathBuf> = cfg
        .watches
        .iter()
        .map(|w| return PathBuf::from(&w.root))
        .collect();

    // Only rebuild when the set actually differs. Tearing the watcher down and
    // recreating it on every sweep would drop events during the gap, which is
    // precisely the window a new executable is most likely to appear in.
    // What:     `match fs_watcher.as_ref()` borrows the optional watcher read-only.
    //           `None => !wanted.is_empty()` says a missing watcher is stale when roots are configured,
    //           and `Some(w) => w.roots() != wanted.as_slice()` compares the armed roots against the wanted slice.
    // Why:      Recreating an equal watcher would drop events in the gap,
    //           while a changed root set must be armed before this sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = fsWatcher === undefined ? wanted.length > 0 : !arraysEqual(fsWatcher.roots(), wanted);
    // ```
    let stale = match fs_watcher.as_ref() {
        // No watcher exists: it is stale exactly when there are roots to watch.
        None => !wanted.is_empty(),
        // A watcher exists: its current root slice is compared with the wanted roots.
        Some(w) => w.roots() != wanted.as_slice(),
    };

    // Rebuild the watcher only when `stale` is true.
    if stale {
        // Drop the old handles before creating new ones, so a root present in
        // both sets is not briefly watched twice.
        // What:     `*fs_watcher = None` dereferences the mutable option reference and writes the absent variant.
        // Why:      Releasing the old OS handles first prevents duplicate watches on roots that remain configured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fsWatcher.value = undefined;
        // ```
        *fs_watcher = None;
        // Only spawn a watcher when there is at least one root to watch.
        if !wanted.is_empty() {
            // What:     `watcher::spawn(&wanted, &config_store::data_dir(), wake_tx.clone())` creates the new watcher.
            //           `&wanted` borrows the root list, `&config_store::data_dir()` borrows a temporary path,
            //           and `wake_tx.clone()` gives the watcher its own sender.
            // Why:      The new OS handles must be armed before the sweep can run,
            //           and the watcher takes ownership of its sender to signal this loop later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fsWatcher.value = spawnWatcher(wanted, configStore.dataDir(), wakeTx);
            // ```
            *fs_watcher = watcher::spawn(&wanted, &config_store::data_dir(), wake_tx.clone());
        }
    }

    // Run one reconcile pass with the freshly loaded config.
    do_sweep(firewall, &cfg);
}

/// What:
///     `do_sweep` performs one reconcile pass and logs its outcome.
///     It takes `firewall: &ComFirewall` and `cfg: &WatchConfig`,
///     both shared borrows that last only for the pass.
///     It returns nothing and never panics the service.
/// Why:
///     One reconcile pass.
///     Never panics the service:
///     a failure is logged and the next sweep tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doSweep(firewall: ComFirewall, cfg: WatchConfig): void {
///   // if there are watches, sweep, report problems, publish stats and apply any plan.
/// }
/// ```
fn do_sweep(
    firewall: &ComFirewall,
    cfg: &WatchConfig,
) {
    // Record the monotonic start instant so the log can report how long the sweep took.
    let started = Instant::now();

    // An empty watch list means there are no folder rules to reconcile.
    if cfg.watches.is_empty() {
        // Return without sweeping or publishing new stats.
        return;
    }

    // What:     `match sweep(firewall, cfg)` computes the current executable rules and matches the sweep result.
    //           `Ok(r) => r` takes the report, while `Err(e)` logs the failure and returns so the next sweep retries.
    // Why:      A failed sweep must not apply a partial plan or stop the timer loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let report;
    // try { report = sweep(firewall, cfg); }
    // catch (e) { console.error(`sweep failed: ${e}`); return; }
    // ```
    let report = match sweep(firewall, cfg) {
        // The sweep produced a report and a plan for this config snapshot.
        Ok(r) => r,
        // The sweep failed before a usable report existed.
        Err(e) => {
            // Log the sweep failure; the periodic timer will try again.
            error!("sweep failed: {e}");
            // Do not apply anything from this failed pass.
            return;
        }
    };

    // What:     `for root in &report.unreachable_roots` iterates the report's unreachable root paths by shared reference.
    // Why:      Each unreachable root must be reported as a warning every sweep so its preserved rules are visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const root of report.unreachableRoots) { ... }
    // ```
    for root in &report.unreachable_roots {
        // Logged every sweep on purpose. A root that stays unreachable means
        // rules are being preserved for a directory nobody can see, and that
        // should be visible rather than silently ongoing.
        // What:     `warn!` logs the root path with `root.display()` formatting it for humans.
        // Why:      The warning stays visible while the directory remains unreachable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(`watch root unreachable, leaving its rules alone: ${root}`);
        // ```
        warn!(
            "watch root unreachable, leaving its rules alone: {}",
            root.display()
        );
    }
    // What:     `for (path, err) in report.errors.iter().take(10)` iterates up to ten read errors.
    //           `.iter()` borrows the error list, `.take(10)` bounds the loop,
    //           and the tuple pattern binds each path and error by shared reference.
    // Why:      Logging a bounded sample avoids flooding the log when a watched tree has hundreds of unreadable files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [path, err] of report.errors.slice(0, 10)) { ... }
    // ```
    for (path, err) in report.errors.iter().take(10) {
        // Log the read error for this executable path.
        warn!("could not read {}: {err}", path.display());
    }

    // Published for `wfwc service status` to read over the pipe, so the status
    // path never needs its own COM apartment.
    // What:     `publish_stats` is handed the watch count and discovered executable count.
    // Why:      The pipe thread answers status from atomics updated here, so it never needs COM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishStats(cfg.watches.length, report.discovered);
    // ```
    publish_stats(cfg.watches.len(), report.discovered);

    // What:     `report.plan.is_empty()` checks whether the sweep wants no firewall changes.
    // Why:      An unchanged firewall can log one short summary and skip the apply call entirely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (report.plan.length === 0) { ... return; }
    // ```
    if report.plan.is_empty() {
        // Log that the sweep completed with no changes and how long it took.
        info!(
            "swept {} executable(s) in {:?}; no changes",
            report.discovered,
            started.elapsed()
        );
        // Nothing to apply; finish this pass.
        return;
    }

    // What:     `match apply(firewall, &report.plan)` applies the computed plan and matches the result.
    //           `Ok(applied)` logs the added and removed counts,
    //           while `Err(e)` logs a failure that the next sweep will retry.
    // Why:      Applying is not transactional, so a failure is logged and treated as partial progress rather than fatal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const applied = apply(firewall, report.plan); console.info(...); }
    // catch (e) { console.error(`applying the sweep failed (will retry next sweep): ${e}`); }
    // ```
    match apply(firewall, &report.plan) {
        // The plan applied and reported how many rules it added and removed.
        Ok(applied) => info!(
            "swept {} executable(s) in {:?}; {} added, {} removed",
            report.discovered,
            started.elapsed(),
            applied.added,
            applied.removed
        ),
        // A partial application is possible — the firewall has no transactions —
        // but every plan is idempotent, so the next sweep converges.
        // Log the apply failure; the next sweep will compute the same plan again.
        Err(e) => error!("applying the sweep failed (will retry next sweep): {e}"),
    }
}

/// What:
///     `publish_stats` stores the sweep's watch count,
///     discovered rule count and current Unix timestamp in the pipe module's atomics.
///     It takes both counts as `usize`;
///     its siblings `u32` and `u64` are smaller or wider,
///     while `usize` matches the `AtomicUsize` cells and the timestamp cast below.
/// Why:
///     The pipe thread answers status without COM by reading these three values,
///     so the runtime thread publishes a fresh snapshot after every sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishStats(watches: number, rules: number): void {
///   Atomics.store(lastWatchCount, 0, watches);
///   Atomics.store(lastRuleCount, 0, rules);
///   Atomics.store(lastSweepUnix, 0, Math.floor(Date.now() / 1000));
/// }
/// ```
fn publish_stats(
    watches: usize,
    rules: usize,
) {
    /// What:
    ///     This local import brings the `Ordering` enum into scope for the three atomic stores below.
    ///     `Ordering::Relaxed` is one of its variants;
    ///     its siblings `SeqCst` and `Acquire` provide stronger cross-thread ordering.
    /// Why:
    ///     Each `store` call names its memory ordering,
    ///     and `Relaxed` is enough because the counters are independent status values with no other data to synchronize.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // const ORDER_RELAXED = 0;
    /// ```
    use std::sync::atomic::Ordering;
    // Store the watch count for the pipe thread's status answer.
    crate::pipe::LAST_WATCH_COUNT.store(watches, Ordering::Relaxed);
    // Store the discovered rule count for the pipe thread's status answer.
    crate::pipe::LAST_RULE_COUNT.store(rules, Ordering::Relaxed);
    // What:     This chain stores the current Unix time as a `usize`.
    //           `SystemTime::now().duration_since(UNIX_EPOCH)` can fail before 1970 as a `Result`.
    //           `.map(|d| return d.as_secs() as usize)` converts seconds through a closure and `as usize` cast,
    //           and `.unwrap_or(0)` falls back to zero when the clock is before the epoch.
    // Why:      The pipe computes "seconds ago" from this timestamp,
    //           and zero already means "no completed sweep yet".
    // Gotcha:   `.unwrap_or(0)` silently drops a clock error,
    //           and the `as usize` cast assumes a 64-bit Windows target where `usize` holds the Unix seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = Math.max(0, Math.floor(Date.now() / 1000));
    // ```
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| return d.as_secs() as usize)
        .unwrap_or(0);
    // Store the timestamp so `Status` can report the age of the last sweep.
    crate::pipe::LAST_SWEEP_UNIX.store(now, Ordering::Relaxed);
}

/// What:
///     `verify_data_dir` checks that the watch-list data directory carries the protected ACL this LocalSystem service expects.
///     It returns `wfwc_core::Result<()>`,
///     the shared crate's result alias,
///     which uses its own `WfwcError` as the failure type.
/// Why:
///     A missing directory means there is no watch list to protect yet,
///     while an unprotected one would let any user add folder rules the service then installs as firewall rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyDataDir(): void {
///   // if the directory exists and its ACL is not protected, throw an error with a repair hint.
/// }
/// ```
fn verify_data_dir() -> wfwc_core::Result<()> {
    // Ask the shared config store for the data directory path.
    let dir = config_store::data_dir();
    // A not-yet-created data directory has no ACL to verify and no watches to act on.
    if !dir.exists() {
        // Nothing to protect yet, and no watches to act on either.
        // Return success so first-time setup can still start the service.
        return Ok(());
    }
    // What:     `match config_store::acl_is_protected(&dir)` matches the shared ACL check.
    //           `&dir` borrows the path for the check,
    //           `Ok(true)` accepts the protected descriptor,
    //           `Ok(false)` builds an invalid-ACL error with a repair hint,
    //           and `Err(e)` passes the underlying error through.
    // Why:      The service runs as LocalSystem,
    //           so it must refuse to trust a watch list that unprivileged users can write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const protected = aclIsProtected(dir);
    // if (protected !== true) throw new Error(`${dir} does not carry a protected ACL ...`);
    // ```
    match config_store::acl_is_protected(&dir) {
        // The directory's ACL is protected; startup may continue.
        Ok(true) => return Ok(()),
        // The ACL is not protected; build a detailed refusal message and return it.
        Ok(false) => {
            // What:     `Err(wfwc_core::WfwcError::Invalid(format!(...)))` constructs the shared error variant.
            //           `WfwcError::Invalid` is the invalid-input error variant,
            //           `format!` interpolates `dir.display()` and the literal repair hint into an owned message,
            //           and `Err(...)` wraps it as the failure result.
            // Why:      The caller logs and reports this refusal,
            //           so the message must name the directory, the risk and the command that repairs it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`${dir} does not carry a protected ACL, ... hint: run \`wfwc doctor\` ...`);
            // ```
            return Err(wfwc_core::WfwcError::Invalid(format!(
                "{} does not carry a protected ACL, so unprivileged users may be able to \
             write the watch list — and this service would then create firewall rules \
             on their behalf.\n\
             hint: run `wfwc doctor` from an elevated shell to repair it",
                dir.display()
            )));
        }
        // The ACL check itself failed; propagate its error unchanged.
        Err(e) => return Err(e),
    }
}

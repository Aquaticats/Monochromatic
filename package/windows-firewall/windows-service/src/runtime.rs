//! The supervisor loop.
//!
//! # Threading
//!
//! Everything that touches the firewall happens on **this one thread**.
//! `ComFirewall` is deliberately `!Send`:
//! `CoInitializeEx` and `CoUninitialize`
//! are per-thread,
//! so moving it would unbalance them and release an apartment
//! while interface pointers are still live.
//! The SCM's control handler runs on a
//! different thread and does exactly one thing — send on a channel.
//!
//! # Why the timer is the backbone, not the events
//!
//! Live filesystem events are a latency optimisation.
//! `notify` does not reliably
//! surface `ReadDirectoryChangesW` buffer overflow (the fix merged upstream in
//! July 2026 and is unreleased),
//! so events alone cannot guarantee "a rule exists
//! if and only if the executable exists".
//! The periodic sweep is what makes that
//! invariant true,
//! and it also covers service downtime,
//! offline network paths,
//! and watch roots that did not exist yet.

use std::path::PathBuf;
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};
use std::time::{
    Duration,
    Instant,
};

use tracing::{
    error,
    info,
    warn,
};
use wfwc_core::backend_com::ComFirewall;
use wfwc_core::config::WatchConfig;
use wfwc_core::config_store;
use wfwc_core::plan::apply;
use wfwc_core::sweep::sweep;

use crate::watcher::{
    self,
    FsWatcher,
};

/// How often a full reconcile runs when nothing else prompts one.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(300);

/// Why the loop woke up.
pub enum Wake {
    /// The SCM asked us to stop.
    Stop,
    /// A watched directory changed.
    /// Carries no detail:
    /// the reconciler recomputes
    /// desired state from scratch,
    /// so which file changed is not needed,
    /// and trusting the event's detail would reintroduce the overflow problem the
    /// sweep exists to avoid.
    FilesChanged,
}

/// Run until told to stop.
///
/// `wake` carries stop requests and (from milestone 6) coalesced filesystem
/// events.
/// `on_ready` is called once the first sweep is done,
/// so the caller can
/// tell the SCM we are Running rather than StartPending.
pub fn run(
    wake: Receiver<Wake>,
    wake_tx: Sender<Wake>,
    mut on_ready: impl FnMut(),
) {
    // Refuse to run if the config directory is writable by unprivileged users.
    // This process is LocalSystem and creates whatever firewall rules the watch
    // list describes, so a writable watch list is a privilege-escalation path.
    if let Err(e) = verify_data_dir() {
        error!("refusing to start: {e}");
        // Also to the Event Log: this failure means the service is not running,
        // so the file log is the last place anyone will think to look.
        crate::eventlog::error(
            crate::eventlog::EVENT_FAILED,
            &format!("wfwc-svc refused to start: {e}"),
        );
        return;
    }

    let firewall = match ComFirewall::new() {
        Ok(firewall) => firewall,
        Err(e) => {
            error!("cannot reach the Windows Firewall: {e}");
            crate::eventlog::error(
                crate::eventlog::EVENT_FAILED,
                &format!("wfwc-svc cannot reach the Windows Firewall: {e}"),
            );
            return;
        }
    };

    info!(
        "wfwc-svc started; sweep interval {}s",
        SWEEP_INTERVAL.as_secs()
    );
    crate::eventlog::info(
        crate::eventlog::EVENT_STARTED,
        &format!(
            "wfwc-svc started; reconciling every {}s",
            SWEEP_INTERVAL.as_secs()
        ),
    );

    // The pipe server runs on its own thread and never touches COM; requests
    // that need the firewall arrive here as a `Wake`.
    crate::pipe::spawn(wake_tx.clone());

    // Holds the OS watch handles. Rebuilt whenever the set of watch roots
    // changes, which the config-directory watch tells us about promptly.
    let mut fs_watcher: Option<FsWatcher> = None;

    // First sweep before reporting Running, so the service is not announced as
    // healthy while the firewall still reflects a stale watch list.
    rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
    on_ready();

    loop {
        match wake.recv_timeout(SWEEP_INTERVAL) {
            Ok(Wake::Stop) => {
                info!("stop requested");
                break;
            }
            Ok(Wake::FilesChanged) => {
                rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
            }
            Err(RecvTimeoutError::Timeout) => {
                rearm_and_sweep(&firewall, &mut fs_watcher, &wake_tx);
            }
            Err(RecvTimeoutError::Disconnected) => {
                // The sender is gone, which means the control handler was torn
                // down. Nothing will ever wake us again, so exiting is the only
                // sensible response.
                warn!("wake channel closed; shutting down");
                break;
            }
        }
    }

    info!("wfwc-svc stopped");
    crate::eventlog::info(crate::eventlog::EVENT_STOPPED, "wfwc-svc stopped");
}

/// Reload the config,
/// re-arm the watcher if the roots changed,
/// then reconcile.
fn rearm_and_sweep(
    firewall: &ComFirewall,
    fs_watcher: &mut Option<FsWatcher>,
    wake_tx: &Sender<Wake>,
) {
    let cfg = match config_store::load() {
        Ok(c) => c,
        Err(e) => {
            error!("cannot read the watch list: {e}");
            return;
        }
    };

    let wanted: Vec<PathBuf> = cfg
        .watches
        .iter()
        .map(|w| return PathBuf::from(&w.root))
        .collect();

    // Only rebuild when the set actually differs. Tearing the watcher down and
    // recreating it on every sweep would drop events during the gap, which is
    // precisely the window a new executable is most likely to appear in.
    let stale = match fs_watcher.as_ref() {
        None => !wanted.is_empty(),
        Some(w) => w.roots() != wanted.as_slice(),
    };

    if stale {
        // Drop the old handles before creating new ones, so a root present in
        // both sets is not briefly watched twice.
        *fs_watcher = None;
        if !wanted.is_empty() {
            *fs_watcher = watcher::spawn(&wanted, &config_store::data_dir(), wake_tx.clone());
        }
    }

    do_sweep(firewall, &cfg);
}

/// One reconcile pass.
/// Never panics the service:
/// a failure is logged and the
/// next sweep tries again.
fn do_sweep(
    firewall: &ComFirewall,
    cfg: &WatchConfig,
) {
    let started = Instant::now();

    if cfg.watches.is_empty() {
        return;
    }

    let report = match sweep(firewall, cfg) {
        Ok(r) => r,
        Err(e) => {
            error!("sweep failed: {e}");
            return;
        }
    };

    for root in &report.unreachable_roots {
        // Logged every sweep on purpose. A root that stays unreachable means
        // rules are being preserved for a directory nobody can see, and that
        // should be visible rather than silently ongoing.
        warn!(
            "watch root unreachable, leaving its rules alone: {}",
            root.display()
        );
    }
    for (path, err) in report.errors.iter().take(10) {
        warn!("could not read {}: {err}", path.display());
    }

    // Published for `wfwc service status` to read over the pipe, so the status
    // path never needs its own COM apartment.
    publish_stats(cfg.watches.len(), report.discovered);

    if report.plan.is_empty() {
        info!(
            "swept {} executable(s) in {:?}; no changes",
            report.discovered,
            started.elapsed()
        );
        return;
    }

    match apply(firewall, &report.plan) {
        Ok(applied) => info!(
            "swept {} executable(s) in {:?}; {} added, {} removed",
            report.discovered,
            started.elapsed(),
            applied.added,
            applied.removed
        ),
        // A partial application is possible — the firewall has no transactions —
        // but every plan is idempotent, so the next sweep converges.
        Err(e) => error!("applying the sweep failed (will retry next sweep): {e}"),
    }
}

fn publish_stats(
    watches: usize,
    rules: usize,
) {
    use std::sync::atomic::Ordering;
    crate::pipe::LAST_WATCH_COUNT.store(watches, Ordering::Relaxed);
    crate::pipe::LAST_RULE_COUNT.store(rules, Ordering::Relaxed);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| return d.as_secs() as usize)
        .unwrap_or(0);
    crate::pipe::LAST_SWEEP_UNIX.store(now, Ordering::Relaxed);
}

fn verify_data_dir() -> wfwc_core::Result<()> {
    let dir = config_store::data_dir();
    if !dir.exists() {
        // Nothing to protect yet, and no watches to act on either.
        return Ok(());
    }
    match config_store::acl_is_protected(&dir) {
        Ok(true) => return Ok(()),
        Ok(false) => {
            return Err(wfwc_core::WfwcError::Invalid(format!(
                "{} does not carry a protected ACL, so unprivileged users may be able to \
             write the watch list — and this service would then create firewall rules \
             on their behalf.\n\
             hint: run `wfwc doctor` from an elevated shell to repair it",
                dir.display()
            )));
        }
        Err(e) => return Err(e),
    }
}

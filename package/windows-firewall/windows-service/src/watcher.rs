//! Live filesystem watching.
//!
//! # What this is and is not
//!
//! This shortens the time between an executable appearing and its rule existing
//! from one sweep interval (five minutes) to about two seconds.
//! It is **not** the
//! thing that makes the rule set correct — the periodic sweep in `runtime.rs` is.
//!
//! That division is deliberate rather than defensive.
//! No released version of
//! `notify` surfaces `ReadDirectoryChangesW` buffer overflow:
//! the backend's 16 KB buffer silently drops events when a directory changes faster than they
//! can be drained,
//! which an installer or an unzip does trivially.
//! Treating events as authoritative would mean silently missing executables.
//!
//! # One handle per root
//!
//! `RecursiveMode::Recursive` sets `bWatchSubtree`,
//! so a single handle covers an
//! entire tree and directories created *later* are picked up for free.
//! The alternative — a handle per directory,
//! which is what chokidar does — burns
//! Non-Paged Pool per handle,
//! and a deep tree can exhaust it.

use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::Duration;

use notify::{
    RecommendedWatcher,
    RecursiveMode,
    Watcher as _,
};
use tracing::{
    debug,
    info,
    warn,
};

use crate::runtime::Wake;

/// How long a watched tree must be quiet before a burst is treated as finished.
///
/// Two seconds is chosen against installers:
/// they fire a Create event when they
/// begin copying a file,
/// not when they finish,
/// and they typically write many
/// files in quick succession.
/// Coalescing a burst into one sweep is both cheaper
/// and more correct than reacting to each event.
const DEBOUNCE: Duration = Duration::from_secs(2);

/// Holds the OS watch handles.
/// Dropping this stops watching.
pub struct FsWatcher {
    _inner: RecommendedWatcher,
    /// The roots currently armed,
    /// so the runtime can tell whether a config
    /// change actually altered anything before tearing the watcher down.
    roots: Vec<PathBuf>,
}

impl FsWatcher {
    pub fn roots(&self) -> &[PathBuf] {
        return &self.roots;
    }
}

/// Start watching `roots`,
/// plus the directory holding the watch list.
///
/// Watching the config directory is what makes `wfwc watch add` take effect
/// immediately instead of at the next sweep — without it,
/// the CLI and the
/// service would appear to disagree for up to five minutes.
pub fn spawn(
    roots: &[PathBuf],
    config_dir: &Path,
    wake: Sender<Wake>,
) -> Option<FsWatcher> {
    let (raw_tx, raw_rx) = channel::<()>();

    let mut watcher =
        match notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            match res {
                // The event's detail is deliberately discarded. The reconciler
                // recomputes desired state from scratch, so which path changed is
                // not needed — and relying on it would reintroduce exactly the
                // dropped-event problem the sweep exists to absorb.
                Ok(_) => {
                    let _ = raw_tx.send(());
                }
                Err(e) => warn!("watcher error: {e}"),
            }
        }) {
            Ok(w) => w,
            Err(e) => {
                warn!(
                    "cannot create a filesystem watcher: {e}; falling back to periodic sweeps only"
                );
                return None;
            }
        };

    let mut armed = Vec::new();

    for root in roots {
        match watcher.watch(root, RecursiveMode::Recursive) {
            Ok(()) => {
                debug!("watching {}", root.display());
                armed.push(root.clone());
            }
            // A root that is offline or gone is not an error worth failing over:
            // the sweep already reports it and preserves its rules, and the
            // watcher will be rebuilt when the config next changes.
            Err(e) => warn!("cannot watch {}: {e}", root.display()),
        }
    }

    // Non-recursive: only watches.json matters, and the logs directory lives
    // underneath, so a recursive watch here would wake the service every time it
    // wrote a log line — which would then produce another log line.
    if let Err(e) = watcher.watch(config_dir, RecursiveMode::NonRecursive) {
        warn!(
            "cannot watch the config directory {}: {e}",
            config_dir.display()
        );
    }

    spawn_debouncer(raw_rx, wake);

    info!("watching {} root(s) for changes", armed.len());
    return Some(FsWatcher {
        _inner: watcher,
        roots: armed,
    });
}

/// Collapse a burst of events into a single wake-up.
///
/// Without this,
/// copying a 200-file game update would queue 200 sweeps.
fn spawn_debouncer(
    raw: Receiver<()>,
    wake: Sender<Wake>,
) {
    std::thread::spawn(move || {
        loop {
            // Block until something happens at all.
            if raw.recv().is_err() {
                // The watcher was dropped; nothing more will arrive.
                return;
            }

            // Then drain until the tree has been quiet for DEBOUNCE.
            loop {
                match raw.recv_timeout(DEBOUNCE) {
                    Ok(()) => continue,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }

            if wake.send(Wake::FilesChanged).is_err() {
                // The runtime has stopped.
                return;
            }
        }
    });
}

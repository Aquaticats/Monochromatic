//! Live filesystem watching.
//!
//! What:
//!     This module arms recursive OS directory watches and debounces bursts of change events into one wake-up.
//!     Its `FsWatcher` handle owns the notify watcher and the roots it actually armed.
//! Why:
//!     Live events shorten the delay between a new executable appearing and its firewall rule existing,
//!     while the periodic sweep remains the source of correctness when events are lost.
//!
//! # What this is and is not
//!
//! This shortens the time between an executable appearing and its rule existing
//! from one sweep interval (five minutes) to about two seconds.
//! It is **not** the thing that makes the rule set correct — the periodic sweep in `runtime.rs` is.
//!
//! That division is deliberate rather than defensive.
//! No released version of `notify` surfaces `ReadDirectoryChangesW` buffer overflow:
//! the backend's 16 KB buffer silently drops events when a directory changes faster than they can be drained,
//! which an installer or an unzip does trivially.
//! Treating events as authoritative would mean silently missing executables.
//!
//! # One handle per root
//!
//! `RecursiveMode::Recursive` sets `bWatchSubtree`,
//! so a single handle covers an entire tree and directories created *later* are picked up for free.
//! The alternative — a handle per directory,
//! which is what chokidar does — burns Non-Paged Pool per handle,
//! and a deep tree can exhaust it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // watch(roots, configDir, onWake): arm recursive OS watchers and debounce change events.
//! ```

/// Import the borrowed and owned filesystem path types.
/// What:
///     `std::path` supplies filesystem path handling.
///     `Path` is the borrowed path slice used for reading and configuring watches,
///     while `PathBuf` is the owned growable path stored in the armed roots list.
/// Why:
///     `spawn` accepts borrowed roots and a borrowed config directory,
/// then keeps owned copies of the roots it actually armed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Path is string; PathBuf is a mutable string buffer.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the channel receiver,
/// sender and constructor for watcher events.
/// What:
///     `std::sync::mpsc` is Rust's multi-producer single-consumer channel module.
///     `Receiver<()>` is the single consuming end for raw change signals,
///     `Sender<Wake>` is the cloning send end to the runtime,
///     and `channel` creates a connected pair.
///     Their sibling types include `SyncSender` for bounded channels.
/// Why:
///     The notify callback and the debouncer need a simple in-process signal channel,
///     and the debouncer forwards one coalesced `Wake` to the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { port1: rawTx, port2: rawRx } = new MessageChannel();
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};

/// Import the debounce duration type.
/// What:
///     `std::time::Duration` is a non-negative span of time held as seconds and nanoseconds.
///     Its siblings are `Instant` for a monotonic moment and `SystemTime` for wall-clock time.
/// Why:
///     The debouncer waits for a quiet period of this length with `recv_timeout`,
///     so the delay must be represented as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(resolve, 2000) takes milliseconds rather than a Duration object.
/// ```
use std::time::Duration;

/// Import the notify watcher types and the trait that provides watching.
/// What:
///     `notify` is the cross-platform filesystem event library.
///     `RecommendedWatcher` is the platform's suggested watcher type,
///     `RecursiveMode` selects whole-tree or single-directory watching,
///     and `Watcher as _` imports the trait providing `.watch(...)` anonymously because its name is never written.
///     Their siblings include `PollWatcher` for polling-based implementations.
/// Why:
///     The watcher must be recursive on Windows,
///     and the anonymous trait import lets the code call `watcher.watch(...)` without spelling the trait name at every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watch, type FSWatcher } from 'node:fs';
/// ```
use notify::{
    RecommendedWatcher,
    RecursiveMode,
    Watcher as _,
};

/// Import the tracing macros used by the watcher.
/// What:
///     `tracing` supplies the logging macros.
///     `debug!` records each armed root and watcher setup detail,
///     `info!` reports the total armed root count,
///     and `warn!` reports watcher failures that fall back to periodic sweeps.
///     Their sibling `error!` is used by other modules.
/// Why:
///     Watcher problems must stay visible without stopping the service,
///     and the debug lines show which roots were actually armed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.debug(...), console.info(...), console.warn(...)
/// ```
use tracing::{
    debug,
    info,
    warn,
};

/// Import this crate's wake-up enum.
/// What:
///     `runtime::Wake` is the enum the debouncer sends when a quiet period ends.
///     Its variants are `Stop` and `FilesChanged`.
/// Why:
///     The watcher only ever needs to request a reconcile,
///     and reusing the runtime's own wake type keeps the shared channel signature uniform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wake } from './runtime.ts';
/// ```
use crate::runtime::Wake;

/// What:
///     `DEBOUNCE` is the two-second `Duration` a watched tree must stay quiet before a burst counts as finished.
///     It is a `Duration` rather than a millisecond integer because `Receiver::recv_timeout` expects that type.
///     Its value is tuned against installers rather than measured as a general constant.
/// Why:
///     How long a watched tree must be quiet before a burst is treated as finished.
///
///     Two seconds is chosen against installers:
///     they fire a Create event when they begin copying a file,
///     not when they finish,
///     and they typically write many files in quick succession.
///     Coalescing a burst into one sweep is both cheaper
///     and more correct than reacting to each event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEBOUNCE_MS = 2_000;
/// ```
const DEBOUNCE: Duration = Duration::from_secs(2);

/// What:
///     `FsWatcher` owns the live OS watch handles and the root paths that were successfully armed.
///     Its fields are the private watcher handle and the owned list of roots.
///     A struct is used so the handle and its roots are dropped together when the runtime replaces the watcher.
/// Why:
///     Holds the OS watch handles.
///     Dropping this stops watching.
///     The runtime also needs the armed roots to decide whether a config change requires a rebuild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FsWatcher {
///   constructor(private inner: FSWatcher, private roots: string[]) {}
/// }
/// ```
pub struct FsWatcher {
    /// What:
    ///     `_inner` holds the `RecommendedWatcher` that owns the OS directory handles.
    ///     `RecommendedWatcher` is the platform-chosen `notify` watcher;
    ///     its sibling `PollWatcher` polls instead of using OS events.
    ///     The leading underscore marks the field as never read,
    ///     only kept alive.
    /// Why:
    ///     Dropping the watcher stops its event callback and closes its watch handles,
    ///     so `FsWatcher` must keep this value alive exactly while the watch is armed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // private inner: FSWatcher; // kept alive to receive events
    /// ```
    _inner: RecommendedWatcher,
    /// What:
    ///     `roots` is the growable `Vec<PathBuf>` of root paths actually armed by this watcher.
    ///     `Vec` is owned and growable,
    ///     unlike its siblings the borrowed slice `&[PathBuf]` and fixed array `[PathBuf; N]`.
    ///     It is owned because the config may be reloaded and changed while the watcher stays alive.
    /// Why:
    ///     The roots currently armed,
    ///     so the runtime can tell whether a config change actually altered anything before tearing the watcher down.
    ///     Returning a borrowed slice from `roots` lets the runtime compare without cloning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // private roots: string[];
    /// ```
    roots: Vec<PathBuf>,
}

/// What:
///     This `impl FsWatcher` block holds the handle's read-only accessor.
///     An inherent impl attaches methods to the `FsWatcher` type without a trait.
/// Why:
///     The runtime needs to read the armed roots while deciding whether to rebuild the watcher,
///     so the accessor lives beside the private field it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class methods on FsWatcher.
/// ```
impl FsWatcher {
    /// What:
    ///     `roots` returns the armed root paths as a borrowed slice `&[PathBuf]`.
    ///     It borrows `self` immutably with `&self` and returns a slice borrowing the internal vector rather than a clone.
    ///     `&[PathBuf]` is the borrowed slice type;
    ///     its siblings `Vec<PathBuf>` and `[PathBuf; N]` own or fix the length.
    /// Why:
    ///     The runtime compares the armed root set with the newly loaded config on every sweep,
    ///     and a borrowed slice avoids cloning or allocating for a comparison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// roots(): readonly string[] {
    ///   return this.roots;
    /// }
    /// ```
    pub fn roots(&self) -> &[PathBuf] {
        // What:     `&self.roots` borrows the internal `Vec<PathBuf>` as a read-only slice.
        //           `&` states the read-only borrow, and the slice view will not outlive `self`.
        // Why:      The caller only compares the list; it needs no owned copy and must not mutate the watcher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.roots;
        // ```
        return &self.roots;
    }
}

/// What:
///     `spawn` creates a watcher,
///     arms every configured root recursively plus the config directory non-recursively,
///     and starts the debouncer.
///     It takes `roots: &[PathBuf]` as a borrowed root slice,
///     `config_dir: &Path` as a borrowed config path,
///     and `wake: Sender<Wake>` as the owned sender the debouncer sends on.
///     It returns `Option<FsWatcher>`:
///     `Some(handle)` when the watcher was created,
///     `None` when creation failed.
/// Why:
///     Start watching `roots`,
///     plus the directory holding the watch list.
///
///     Watching the config directory is what makes `wfwc block` take effect immediately instead of at the next sweep — without it,
///     the CLI and the service would appear to disagree for up to five minutes.
///     Returning `Option` rather than failing keeps the service running on periodic sweeps when the OS watcher cannot be created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawn(roots: string[], configDir: string, wake: Sender<Wake>): FsWatcher | undefined {
///   // create watcher, watch roots recursively and configDir non-recursively, start debouncer.
/// }
/// ```
pub fn spawn(
    roots: &[PathBuf],
    config_dir: &Path,
    wake: Sender<Wake>,
) -> Option<FsWatcher> {
    // What:     `channel::<()>()` creates an mpsc channel whose element type is the unit tuple `()`.
    //           `()` is the one-value empty type like `void`, chosen because only the arrival of a signal matters.
    //           The turbofish `::<()>` supplies the type parameter the constructor cannot infer before use.
    // Why:      The notify callback only needs to say "something changed",
    //           and the debouncer will drain this raw channel before forwarding one `Wake`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1: rawTx, port2: rawRx } = new MessageChannel();
    // ```
    let (raw_tx, raw_rx) = channel::<()>();

    // What:     `match notify::recommended_watcher(...)` constructs the platform watcher from a `move` closure.
    //           The closure `move |res: notify::Result<notify::Event>|` owns `raw_tx` and receives a `Result` of events;
    //           its inner `match res` handles `Ok(_)` by sending `()` and `Err(e)` by logging a warning.
    //           The outer match takes `Ok(w)` as the watcher and `Err(e)` as a logged `None` fallback.
    // Why:      Notify reports events through this callback on its own thread,
    //           and every event only needs to wake the debouncer.
    // Gotcha:   The callback's `Result` is notify's own alias and not `std::result::Result`;
    //           the `move` keyword means `raw_tx` belongs to the callback for the watcher's lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let watcher;
    // try {
    //   watcher = watch(roots, { recursive: true }, (event, error) => {
    //     if (error) console.warn(`watcher error: ${error}`);
    //     else rawTx.postMessage(undefined);
    //   });
    // } catch (e) { console.warn(`cannot create a filesystem watcher: ${e}`); return undefined; }
    // ```
    let mut watcher =
        match notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            // What:     `match res` matches notify's event result.
            //           `Ok(_)` ignores the event detail and sends a unit signal through `raw_tx`,
            //           while `Err(e)` logs the watcher error with the `warn!` macro.
            // Why:      The reconciler recomputes desired state from scratch,
            //           so the event detail is not needed and the error arm keeps the watcher alive.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error) console.warn(`watcher error: ${error}`); else rawTx.postMessage(undefined);
            // ```
            match res {
                // The event's detail is deliberately discarded. The reconciler
                // recomputes desired state from scratch, so which path changed is
                // not needed — and relying on it would reintroduce exactly the
                // dropped-event problem the sweep exists to absorb.
                // `let _ = raw_tx.send(())` sends the unit signal and discards the result.
                Ok(_) => {
                    let _ = raw_tx.send(());
                }
                // Log the watcher error; the periodic sweep still keeps rules correct.
                Err(e) => warn!("watcher error: {e}"),
            }
        }) {
            // The OS watcher was created and owns the callback.
            Ok(w) => w,
            // Creation failed; log a warning at the detail level and fall back to periodic sweeps.
            Err(e) => {
                // Explain that live events are disabled and the service will still sweep on its timer.
                warn!(
                    "cannot create a filesystem watcher: {e}; falling back to periodic sweeps only"
                );
                // What:     `return None` returns the absent `Option` variant from `spawn`.
                // Why:      The runtime treats `None` as "no watcher armed" and continues with periodic sweeps.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
        };

    // What:     `let mut armed = Vec::new()` creates an empty growable `Vec<PathBuf>`.
    //           `Vec::new()` is the owned growable list constructor; its sibling `vec![]` is the macro form,
    //           and `&[PathBuf]` is a borrowed slice that cannot grow.
    // Why:      Each successfully armed root is stored here to return in the `FsWatcher`,
    //           and `mut` lets the loop below push onto it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed: string[] = [];
    // ```
    let mut armed = Vec::new();

    // What:     `for root in roots` iterates the borrowed root slice in order.
    // Why:      Every configured root needs its own recursive watch attempt so one missing root does not stop the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const root of roots) { ... }
    // ```
    for root in roots {
        // What:     `match watcher.watch(root, RecursiveMode::Recursive)` tries to arm the current root recursively.
        //           `Ok(())` logs the root and pushes a cloned owned path onto `armed`,
        //           while `Err(e)` logs a warning and continues to the next root.
        // Why:      A root that is offline or gone is not worth failing the whole watcher over,
        //           because the sweep preserves its rules and a later config change rebuilds the watcher.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { watcher.add(root); armed.push(root); }
        // catch (e) { console.warn(`cannot watch ${root}: ${e}`); }
        // ```
        match watcher.watch(root, RecursiveMode::Recursive) {
            // The root was armed; record it for the runtime's comparison.
            Ok(()) => {
                // Log that this root is now receiving live events.
                debug!("watching {}", root.display());
                // What:     `armed.push(root.clone())` clones the borrowed root path into an owned `PathBuf` and appends it.
                //           `.clone()` duplicates ownership; its sibling `.to_path_buf()` would convert a borrowed path the same way.
                // Why:      The caller's `roots` slice is only borrowed for this call,
                //           so the watcher must store its own path values to compare later.
                // Gotcha:   `.clone()` copies the path's heap allocation,
                //           while the sibling approach of storing `&Path` would not outlive this function.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // armed.push(root);
                // ```
                armed.push(root.clone());
            }
            // A root that is offline or gone is not an error worth failing over:
            // the sweep already reports it and preserves its rules, and the
            // watcher will be rebuilt when the config next changes.
            // Log the root failure and keep arming the remaining roots.
            Err(e) => warn!("cannot watch {}: {e}", root.display()),
        }
    }

    // Non-recursive: only watches.json matters, and the logs directory lives
    // underneath, so a recursive watch here would wake the service every time it
    // wrote a log line — which would then produce another log line.
    // What:     `if let Err(e) = watcher.watch(config_dir, RecursiveMode::NonRecursive)` arms the config directory only.
    //           `RecursiveMode::NonRecursive` restricts the watch to that one directory,
    //           and the `if let Err(e)` branch logs a warning without returning `None`.
    // Why:      A config change must wake the service promptly,
    //           while watching the log directory underneath recursively would create a logging feedback loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { watcher.add(configDir, { recursive: false }); }
    // catch (e) { console.warn(`cannot watch the config directory ${configDir}: ${e}`); }
    // ```
    if let Err(e) = watcher.watch(config_dir, RecursiveMode::NonRecursive) {
        // Warn that config changes will now wait for the next sweep instead of waking immediately.
        warn!(
            "cannot watch the config directory {}: {e}",
            config_dir.display()
        );
    }

    // Start the debouncer that turns the raw unit signals into one runtime wake-up.
    spawn_debouncer(raw_rx, wake);

    // Log how many roots were actually armed for live events.
    info!("watching {} root(s) for changes", armed.len());
    // What:     `Some(FsWatcher { _inner: watcher, roots: armed })` moves the watcher and armed roots into the handle.
    //           `Some(...)` is the present variant of `Option`, returned to the caller as the armed watcher.
    // Why:      The handle keeps the OS watches alive and lets the runtime compare the armed roots on future sweeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new FsWatcher(watcher, armed);
    // ```
    return Some(FsWatcher {
        _inner: watcher,
        roots: armed,
    });
}

/// What:
///     `spawn_debouncer` starts a thread that waits for raw watcher signals,
///     drains them until `DEBOUNCE` quiet time passes,
///     then sends one `Wake::FilesChanged`.
///     It takes `raw: Receiver<()>` as the single receiving end of the raw signals and `wake: Sender<Wake>` as the owned runtime sender.
/// Why:
///     Collapse a burst of events into a single wake-up.
///
///     Without this,
///     copying a 200-file game update would queue 200 sweeps.
///     One background thread keeps the drain loop off the notify callback thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnDebouncer(raw: Receiver<void>, wake: Sender<Wake>): void {
///   // wait for signal, drain until DEBOUNCE quiet, then wake runtime once.
/// }
/// ```
fn spawn_debouncer(
    raw: Receiver<()>,
    wake: Sender<Wake>,
) {
    // What:     `std::thread::spawn(move || { ... })` runs the debounce loop on a dedicated OS thread.
    //           The `move` closure takes ownership of `raw` and `wake` because the thread outlives this call.
    // Why:      A blocking `recv` loop must not hold up the watcher callback or the runtime thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { /* debounce loop */ });
    // ```
    std::thread::spawn(move || {
        // What:     `loop` repeats for each burst of filesystem signals until a channel closes.
        // Why:      The debouncer runs for the lifetime of the watcher and never returns on normal events.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // Block until something happens at all.
            // What:     `raw.recv()` blocks until a raw unit signal arrives or every sender is dropped.
            //           `.is_err()` turns the result into a boolean, and the `if` returns from the thread on a closed channel.
            // Why:      The first signal starts one debounce window;
            //           a closed channel means the watcher was dropped and no further events can arrive.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { await raw.receive(); } catch { return; }
            // ```
            if raw.recv().is_err() {
                // The watcher was dropped; nothing more will arrive.
                // Return from the debouncer thread so it does not spin on a closed channel.
                return;
            }

            // Then drain until the tree has been quiet for DEBOUNCE.
            // What:     `loop` with `match raw.recv_timeout(DEBOUNCE)` drains signals during the current burst.
            //           `Ok(()) => continue` extends the window on another event,
            //           `Err(Timeout) => break` ends the quiet window,
            //           and `Err(Disconnected) => return` ends the thread if the watcher dropped.
            // Why:      Waiting for quiet after each event coalesces an installer's many writes into one wake-up.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (true) {
            //   try { await raw.receiveWithTimeout(DEBOUNCE_MS); }
            //   catch (e) { if (e.timeout) break; else return; }
            // }
            // ```
            loop {
                // Match the result of waiting up to DEBOUNCE for another raw signal.
                match raw.recv_timeout(DEBOUNCE) {
                    // Another change arrived inside the quiet window; keep draining.
                    Ok(()) => continue,
                    // The tree stayed quiet for DEBOUNCE; the burst is finished.
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                    // The watcher's sender is gone; end the debouncer thread.
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }

            // What:     `wake.send(Wake::FilesChanged)` sends one coalesced reconcile request to the runtime.
            //           `.is_err()` detects that the runtime loop has already stopped.
            // Why:      The runtime needs only one wake-up per finished burst,
            //           and a closed channel ends this thread cleanly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!wake.postMessage({ kind: "filesChanged" })) return;
            // ```
            if wake.send(Wake::FilesChanged).is_err() {
                // The runtime has stopped.
                // End the debouncer thread because no receiver remains.
                return;
            }
        }
    });
}

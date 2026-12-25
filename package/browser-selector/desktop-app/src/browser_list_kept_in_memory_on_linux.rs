//! The browser list a waiting picker server holds in memory,
//! read again in the background only after a folder it is read from changes.
//!
//! The folders are watched with `monochromatic-debounced-folder-watch`:
//! a burst of changes is one report after half a second without another and at most five seconds.
//! A link never reads the list or waits for a reading:
//! it takes the last complete list,
//! while the reading thread replaces it when a reading ends.
//!
//! Linux's `inotify` watches folders,
//! not files,
//! so a replacement by a rename is still seen and a watch stays on its folder.
//! GIO has a monitor of its own (`GAppInfoMonitor`),
//! which needs a running GLib main context to tell anyone;
//! this file does not use it and watches the application folders itself.
//! GIO still uses its own file monitors to forget its cached desktop databases;
//! those run on GLib's own worker thread.

/// A set of paths with no order,
/// used to remember watched folders.
/// What:
///     `BTreeSet` keeps its entries in order and finds one quickly.
///     Its sibling `HashSet` has no order.
/// Why:
///     The same folder is asked about many times in one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// A borrowed path and an owned one.
/// What:
///     `Path` is a path someone else owns and `PathBuf` one this value owns.
/// Why:
///     Folders are read from the environment and copied into the watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A value shared between threads,
/// read mostly.
/// What:
///     `RwLock` lets many readers hold the value at once and one writer change it alone.
///     Its sibling `Mutex` lets one thread at a time hold it.
/// Why:
///     A link reads the last list while the reading thread writes none of the links' reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics and locks: `let current = list; list = next;` is atomic in JS.
/// ```
use std::sync::{
    Arc,
    RwLock,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};
/// Starting a thread and waiting.
/// What:
///     `thread::Builder` names a thread and reports why one could not start.
/// Why:
///     The reading thread lives as long as the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// A length of time and a moment.
/// What:
///     `Duration` is a span with its unit in the type and `Instant` a moment on a clock that only goes forward.
/// Why:
///     One reading is timed for the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The watcher of folders that reports a burst of changes as one.
/// What:
///     `FolderWatcher` is the watcher of `monochromatic-debounced-folder-watch`;
///     `KnownFolders` is what its program tells each folder before listing it;
///     `Change` is paths that changed or the word "everything";
///     `IgnoredFolders::NONE` ignores no folder.
/// Why:
///     It debounces changes and follows new folders,
/// and one report is one reading of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderWatcher, IgnoredFolders, type Change } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::{
    Change,
    FolderWatcher,
    IgnoredFolders,
    KnownFolders,
};
/// A row the picker can show.
/// What:
///     `Choice` is the picker's record of a row and what it starts.
/// Why:
///     The list the server keeps holds these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Choice } from '@monochromatic-dev/browser-selector/choices';
/// ```
use browser_selector::browser_choices::Choice;
/// Finding the browsers and profiles.
/// What:
///     The library's module for finding the picker's rows.
/// Why:
///     One reading reads every source the list comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as browserDiscovery from '@monochromatic-dev/browser-selector/browser-discovery';
/// ```
use browser_selector::browser_discovery;
/// A program's own lines.
/// What:
///     `write_line` writes a line to standard error and never ends the program over it.
/// Why:
///     The server says in its log when it reads the list again or cannot follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;

/// What:
///     The line the server writes when it cannot follow a folder of the browser list.
///     `&str` is borrowed text built into the program.
/// Why:
///     Each test and a reader of the log look for the same words;
///     one constant keeps them the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_FOLLOW = 'cannot be followed';
/// ```
const CANNOT_FOLLOW: &str = "cannot be followed";

/// What:
///     The line the server writes each time it reads the list again in the background.
///     The tests count it over idle seconds;
///     a reader of the log sees how often and how long a reading took.
/// Why:
///     One constant keeps the log and the tests from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_AGAIN = 'browser list read again';
/// ```
const READ_AGAIN: &str = "browser list read again";

/// What:
///     The browser list the server holds in memory.
///     `current` is the last complete list,
///     shared with each link's window without copying.
///     `followable` is false when the server reads the list anew for each link,
///     as before.
/// Why:
///     A link takes the list in one lock of a few nanoseconds and never waits for a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BrowserList = { current: { value: Choice[] }; followable: boolean };
/// ```
pub(crate) struct BrowserList {
    /// The last complete list.
    current: Arc<RwLock<Arc<Vec<Choice>>>>,
    /// Whether the folders are followed.
    followable: Arc<AtomicBool>,
}

/// What:
///     The folders whose direct changes can alter the list,
///     and the folders that do not exist yet whose coming can.
/// Why:
///     A missing folder is watched through its nearest existing ancestor,
///     whose other files must not cause a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Followed = { targets: Set<string>; missing: Set<string> };
/// ```
#[derive(Default)]
struct Followed {
    /// Folders the list is read from,
    /// which exist.
    targets: BTreeSet<PathBuf>,
    /// Folders the list is read from,
    /// which do not exist yet.
    missing: BTreeSet<PathBuf>,
}

/// Starting the list and asking for it.
impl BrowserList {
    /// What:
    ///     Loads the list once and starts the watcher that reads it again after a change.
    ///     When the system gives no watcher,
    ///     the server reads the list for each link as before
    ///     and says so once in its log.
    /// Why:
    ///     The first window sees the same list as before,
    ///     and later links see changes without reading it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(): BrowserList
    /// ```
    pub(crate) fn start() -> Self {
        // `Arc::new(RwLock::new(Arc::new(Vec::new())))` makes an empty shared list.
        let current: Arc<RwLock<Arc<Vec<Choice>>>> = Arc::new(RwLock::new(Arc::new(Vec::new())));
        // `Arc::new(AtomicBool::new(true))` is a shared flag that is set.
        let followable = Arc::new(AtomicBool::new(true));
        let logged_fallback = Arc::new(AtomicBool::new(false));
        // `mpsc::channel` makes a sender and receiver; the watcher sends one message per settled burst.
        let (change_sender, change_receiver) = mpsc::channel::<()>();
        // `Arc::new(RwLock::new(Followed::default()))` shares the followed folders with the watcher's callback.
        let followed: Arc<RwLock<Followed>> = Arc::new(RwLock::new(Followed::default()));
        let followed_for_changes = Arc::clone(&followed);
        // What:     `None` is "nothing" when the system gives no watcher.
        // Why:      Then no folder can be followed and the server reads the list for each link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watcher = FolderWatcher.new(IgnoredFolders.NONE, (change) => {
        //   if (changeMatters(change)) changeSender.postMessage(undefined);
        // });
        // ```
        let folder_watcher: Option<FolderWatcher> =
            FolderWatcher::new(IgnoredFolders::NONE, move |change: Change| {
                let matters = {
                    let state = followed_for_changes
                        .read()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    change_matters(&change, &state)
                };
                if matters {
                    let _sent = change_sender.send(());
                }
            });
        let Some(mut watcher) = folder_watcher else {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, "the system gave no watcher");
            return Self {
                current,
                followable,
            };
        };
        // What:     `watch_as_read` watches one root and answers the handle to tell each folder before reading it.
        // Why:      The watcher reads no folder itself; the reading below tells each folder it opens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = watcher.watchAsRead(homeDir());
        // ```
        let known: KnownFolders = watcher.watch_as_read(&gio::glib::home_dir());
        // `BTreeSet::new()` is an empty set of paths already told to the watcher.
        let mut already_told: BTreeSet<PathBuf> = BTreeSet::new();
        // The first folder whose watch was refused, if any.
        let mut failed: Option<PathBuf> = None;
        // What:     Read the list and tell the watcher of each folder before it is read.
        // Why:      No change made while the list is read can fall between a read and its watch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initial = findChoicesFollowing((folder) => { if (!followFolder(known, told, folder)) failed = folder; });
        // ```
        let initial = browser_discovery::find_choices_following(&mut |folder: &Path| {
            if !follow_folder(&known, &mut already_told, &followed, folder) && failed.is_none() {
                failed = Some(folder.to_path_buf());
            }
        });
        if failed.is_none() && known.was_refused() {
            failed = Some(PathBuf::from("a watched folder"));
        }
        // `if let Some(folder) = failed` runs only when a watch was refused.
        if let Some(folder) = failed {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, &folder.display().to_string());
            // `drop(watcher)` stops the watcher's threads; the server goes on reading each link.
            drop(watcher);
            return Self {
                current,
                followable,
            };
        }
        // What:     Store the initial list under the write lock.
        // Why:      The first link takes it from here without reading any file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current.value = initial;
        // ```
        *current
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(initial);
        // What:     Keep the handles the reading thread needs.
        // Why:      It owns the watcher, so the watches stand while the server runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const currentForThread = current; const followableForThread = followable; // ...
        // ```
        let current_for_thread = Arc::clone(&current);
        let followable_for_thread = Arc::clone(&followable);
        let logged_for_thread = Arc::clone(&logged_fallback);
        let followed_for_thread = Arc::clone(&followed);
        // What:     `thread::Builder::new().name(...).spawn(closure)` starts the reading thread.
        // Why:      A reading must never hold the event loop's thread or a link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // new Worker(() => readAgain(changeReceiver));
        // ```
        let spawned = thread::Builder::new()
            .name("browser list".into())
            .spawn(move || {
                read_again_on_changes(
                    watcher,
                    known,
                    already_told,
                    change_receiver,
                    current_for_thread,
                    followable_for_thread,
                    logged_for_thread,
                    followed_for_thread,
                );
            });
        // `if let Err(error)` says in the log that no thread could be started.
        if let Err(error) = spawned {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, &format!("no thread could be started: {error}"));
        }
        return Self {
            current,
            followable,
        };
    }

    /// What:
    ///     The list one link shows:
    ///     the last complete list when the folders are followed,
    ///     or a fresh reading for this link when they cannot be followed,
    ///     as before.
    /// Why:
    ///     A link never waits for a reading that runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// choicesForALink(): readonly Choice[]
    /// ```
    pub(crate) fn choices_for_a_link(&self) -> Arc<Vec<Choice>> {
        // `.load(Ordering::Acquire)` reads the shared flag.
        if !self.followable.load(Ordering::Acquire) {
            // `Arc::new(...)` hands the fresh reading to the window without copying.
            return Arc::new(browser_discovery::find_choices());
        }
        // `.read()` takes the read lock; `Arc::clone` shares the list with the window.
        let current = self
            .current
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return Arc::clone(&current);
    }
}

/// What:
///     Reads the list again after each change the watcher reports,
///     replaces the shared list when a reading ends,
///     and falls back to reading for each link when a folder cannot be watched.
/// Why:
///     One read at a time,
///     off every link's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAgainOnChanges(watcher, known, told, changes, current, followable, logged): void;
/// ```
fn read_again_on_changes(
    _watcher: FolderWatcher,
    known: KnownFolders,
    mut already_told: BTreeSet<PathBuf>,
    changes: mpsc::Receiver<()>,
    current: Arc<RwLock<Arc<Vec<Choice>>>>,
    followable: Arc<AtomicBool>,
    logged_fallback: Arc<AtomicBool>,
    followed: Arc<RwLock<Followed>>,
) {
    // What:     `for () in changes` waits for the next message; the loop ends when the sender does.
    // Why:      The watcher owns the sender; its drop ends this thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const _ of changes) { ... }
    // ```
    for _change in changes {
        if !followable.load(Ordering::Acquire) {
            return;
        }
        let began = Instant::now();
        let mut failed: Option<PathBuf> = None;
        // What:     Read the whole list, telling the watcher of any new folder before reading it.
        // Why:      A folder that appeared since the last reading gets its watch too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fresh = findChoicesFollowing((folder) => { if (!followFolder(known, told, folder)) failed = folder; });
        // ```
        let fresh = browser_discovery::find_choices_following(&mut |folder: &Path| {
            if !follow_folder(&known, &mut already_told, &followed, folder) && failed.is_none() {
                failed = Some(folder.to_path_buf());
            }
        });
        if failed.is_none() && known.was_refused() {
            failed = Some(PathBuf::from("a watched folder"));
        }
        // `if let Some(folder) = failed` handles a watch the system refused.
        if let Some(folder) = failed {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, &folder.display().to_string());
            return;
        }
        let elapsed: Duration = began.elapsed();
        let rows = fresh.len();
        // What:     Replace the shared list under the write lock.
        // Why:      A link reads either the complete old list or the complete new one, never a part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // *current.write().unwrap() = fresh;
        // ```
        *current
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(fresh);
        write_line(&format!(
            "picker server: {READ_AGAIN} after a change ({rows} rows, {:.1} ms)",
            elapsed.as_secs_f64() * 1000.0
        ));
    }
}

/// What:
///     Writes the one line that says the browser list cannot be followed and is read for each link.
///     `logged` is the shared flag that makes it one line per server;
///     `reason` is the text that says what could not be followed.
/// Why:
///     When something cannot be followed,
///     the server behaves as before and says so once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logCannotFollow(logged: { value: boolean }, reason: string): void;
/// ```
fn log_cannot_follow(
    logged: &AtomicBool,
    reason: &str,
) {
    // `.swap(true, ...)` sets the flag and answers what it held.
    if logged.swap(true, Ordering::AcqRel) {
        return;
    }
    write_line(&format!(
        "picker server: the browser list {CANNOT_FOLLOW} ({reason}): reading it again for each link"
    ));
}

/// What:
///     Tells the watcher of `folder`,
///     or of its nearest existing ancestor when `folder` does not exist yet.
///     Answers whether it is watched now.
/// Why:
///     A folder created later must be followed too,
///     such as after a first start of a browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followFolder(known: KnownFolders, told: Set<string>, folder: string): boolean;
/// ```
fn follow_folder(
    known: &KnownFolders,
    already_told: &mut BTreeSet<PathBuf>,
    followed: &RwLock<Followed>,
    folder: &Path,
) -> bool {
    // What:     Walk from `folder` up to the nearest folder that exists.
    // Why:      `inotify` can watch only an existing folder; its parent tells when a missing one appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target = folder; while (!isDirectory(target)) target = dirname(target);
    // ```
    let mut target: &Path = folder;
    while std::fs::symlink_metadata(target)
        .map(|found| return !found.is_dir())
        .unwrap_or(true)
    {
        let Some(parent) = target.parent() else {
            return false;
        };
        if parent == target {
            return false;
        }
        target = parent;
    }
    let exists = target == folder;
    {
        let mut state = followed
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if exists {
            let _ = state.missing.remove(folder);
            let _ = state.targets.insert(folder.to_path_buf());
        } else {
            let _ = state.targets.remove(folder);
            let _ = state.missing.insert(folder.to_path_buf());
        }
    }
    if already_told.contains(target) {
        return !known.was_refused();
    }
    let watched = known.about_to_list(target);
    if watched {
        already_told.insert(target.to_path_buf());
    }
    return watched && !known.was_refused();
}

/// What:
///     Whether a reported change can alter the browser list.
/// Why:
///     A browser or Helium writes many files beside the ones the list reads;
///     refreshing for those would read the list again and again for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeMatters(change: Change, followed: Followed): boolean;
/// ```
fn change_matters(
    change: &Change,
    followed: &Followed,
) -> bool {
    // `match` picks by case: any path of a set must matter, and "everything" always does.
    let Change::Paths(dirty) = change else {
        return true;
    };
    for (path, structural) in dirty.sorted() {
        if path_matters(&path, structural, followed) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a changed path is one the browser list is read from or a folder whose coming or going changes it.
/// Why:
///     The watcher reports every entry in a watched folder;
///     only the list's own files and folders need a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathMatters(path: string, structural: boolean, followed: Followed): boolean;
/// ```
fn path_matters(
    path: &Path,
    structural: bool,
    followed: &Followed,
) -> bool {
    // `.file_name()` is the last part of the path; `.to_str()` views it as UTF-8 or answers nothing.
    let Some(name) = path.file_name().and_then(|part| return part.to_str()) else {
        return true;
    };
    let parent_is_target = path
        .parent()
        .is_some_and(|parent| return followed.targets.contains(parent));
    let makes_missing = followed.missing.iter().any(|missing| {
        return missing == path || missing.starts_with(path) || path.starts_with(missing);
    });
    let named = matches!(
        name,
        "profiles.ini"
            | "Local State"
            | "mimeapps.list"
            | "defaults.list"
            | "mimeinfo.cache"
            | "compatibility.ini"
            | "Profile Groups"
    ) || name.ends_with("-mimeapps.list")
        || name.ends_with(".desktop")
        || name.ends_with(".sqlite")
        || name.ends_with(".sqlite-wal")
        || name.ends_with(".sqlite-shm")
        || name.ends_with(".sqlite-journal");
    if named && (parent_is_target || makes_missing) {
        return true;
    }
    // An entry that appeared, left or was renamed can be a folder a profile list will be read from.
    // A plain write to another file beside the list's own files cannot change the list.
    if !structural {
        return false;
    }
    return parent_is_target || makes_missing || followed.targets.contains(path);
}

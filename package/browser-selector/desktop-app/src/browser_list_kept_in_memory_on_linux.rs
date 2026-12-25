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
//! Firefox and Helium sources are followed on the folder watcher,
//! while the registered applications are followed through GIO's own monitor (`GAppInfoMonitor`),
//! which needs a running GLib main context to tell anyone.
//! GIO still uses its own file monitors to forget its cached desktop databases;
//! those run on GLib's own worker thread.

/// Sets and maps kept in path order,
/// used to remember watched folders and their roles.
/// What:
///     `BTreeSet` keeps its entries in order and finds one quickly.
///     Its sibling `HashSet` has no order.
///     `BTreeMap` keeps values by key in order;
///     its sibling `HashMap` has no order.
/// Why:
///     The same folder is asked about many times in one walk,
///     and each followed folder's role decides which of its files count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = new Set<string>();
/// const roles = new Map<string, Set<SourceFolder>>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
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
/// The desktop's registered browsers,
/// read through GIO.
/// What:
///     `registered_applications` is the library's module for GIO's browser list.
/// Why:
///     Its map is kept so a GIO change is told from a change that leaves the browsers the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registeredApplications from '@monochromatic-dev/browser-selector/registered-applications';
/// ```
use browser_selector::registered_applications;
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
///     The line the server writes when a burst of changes cannot alter the browser list.
///     The tests wait for it to see that a quiet change was handled;
///     a reader of the log sees that the server woke and read nothing.
/// Why:
///     One constant keeps the log and the tests from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE_IGNORED = 'browser list change ignored';
/// ```
const CHANGE_IGNORED: &str = "browser list change ignored";

/// What:
///     How many lines about changes one server writes in its life.
/// Why:
///     A running browser writes its files for as long as it is used,
///     and the server's log stands in the runtime folder,
///     which is memory.
///     The first lines say that following works;
///     a hundred of them are a few kilobytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINES_ABOUT_CHANGES = 100;
/// ```
const LINES_ABOUT_CHANGES: usize = 100;

/// What:
///     The lines about changes that may still be written.
///     `usize` is a whole number that is never negative,
///     the type Rust counts things with.
/// Why:
///     The reading thread owns it,
///     so no lock is needed for the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LinesAboutChanges { left = LINES_ABOUT_CHANGES; }
/// ```
struct LinesAboutChanges {
    /// How many lines are left.
    left: usize,
}

/// Writing one of them.
impl LinesAboutChanges {
    /// What:
    ///     Writes `line` to the log while lines are left,
    ///     and says after the last one that no more follow.
    ///     `&mut self` lends the count for changing it.
    /// Why:
    ///     Someone who reads the log later must not take the silence for a server that stopped following.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(line: string): void
    /// ```
    fn write(
        &mut self,
        line: &str,
    ) {
        if self.left == 0 {
            return;
        }
        self.left -= 1;
        write_line(line);
        if self.left == 0 {
            write_line("picker server: further changes to the browser list are followed and not written here");
        }
    }
}

/// What:
///     How long GIO's change waits before the reading thread asks GIO again.
///     It is the same half second as the folder watcher's quiet time
///     (`package/debounced-folder-watch/core-rust/src/watch.rs`,
///     `DEBOUNCE_MS`).
/// Why:
///     GIO's monitors for several folders can fire for one burst of desktop changes;
///     waiting lets one reading see all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIET_AFTER_GIO_CHANGE = Duration.fromMillis(500);
/// ```
const QUIET_AFTER_GIO_CHANGE: Duration = Duration::from_millis(500);

/// What:
///     The reason a change wakes the reading thread:
///     a folder burst that matters,
///     a burst that changed no source,
///     or GIO's list having been emptied.
/// Why:
///     Each wakes the reading thread for a different decision,
///     and only the first two come from the folder watcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeToRead = 'folder' | 'ignored' | 'registered-applications';
/// ```
enum ChangeToRead {
    /// A burst with a path that can alter the browser list.
    Folder,
    /// A burst whose paths cannot alter the browser list.
    Ignored,
    /// GIO emptied its own application list and may answer differently.
    RegisteredApplications,
}

/// What:
///     The followed folders,
///     split into those that exist and those that do not yet,
///     each with the source role it holds.
/// Why:
///     Only a folder's own source files matter when it exists,
///     while a missing folder matters by its coming or going
///     and by an ancestor of it being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Followed = {
///   existing: Map<string, Set<SourceFolder>>;
///   missing: Map<string, Set<SourceFolder>>;
/// };
/// ```
#[derive(Default)]
struct Followed {
    /// Folders that existed when the list was last read.
    existing: BTreeMap<PathBuf, BTreeSet<browser_discovery::SourceFolder>>,
    /// Folders that did not exist when the list was last read.
    missing: BTreeMap<PathBuf, BTreeSet<browser_discovery::SourceFolder>>,
}

/// What:
///     `Followed` with a folder's role added
///     on the side that matches whether the folder exists.
/// Why:
///     A folder that appears or leaves moves the judgement from one side to the other on the next
///     reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(followed: Followed, folder: string, role: SourceFolder, exists: boolean): void;
/// ```
impl Followed {
    /// Adds `role` to `folder` in `existing` or `missing`.
    fn record(
        &mut self,
        folder: &Path,
        role: browser_discovery::SourceFolder,
        exists: bool,
    ) {
        // What:     `if exists { &mut self.existing } else { &mut self.missing }` lends the chosen map.
        // Why:      The same statement fills the side that matches the folder's state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const side = exists ? followed.existing : followed.missing;
        // ```
        let side = if exists {
            &mut self.existing
        } else {
            &mut self.missing
        };
        // `.entry(folder.to_path_buf()).or_default().insert(role)` makes the folder's set if missing and
        // adds the role.
        side.entry(folder.to_path_buf()).or_default().insert(role);
    }
}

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
        // `mpsc::channel` makes a sender and receiver; each event wakes the reading thread once.
        let (change_sender, change_receiver) = mpsc::channel::<ChangeToRead>();
        // `Arc::new(RwLock::new(Followed::default()))` shares the followed roles with the watcher's callback.
        let followed: Arc<RwLock<Followed>> = Arc::new(RwLock::new(Followed::default()));
        let followed_for_changes = Arc::clone(&followed);
        let watched_change_sender = change_sender.clone();
        // What:     `None` is "nothing" when the system gives no watcher.
        // Why:      Then no folder can be followed and the server reads the list for each link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watcher = FolderWatcher.new(IgnoredFolders.NONE, (change) => {
        //   const matters = changeMatters(change, followed);
        //   changeSender.postMessage(matters ? 'folder' : 'ignored');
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
                // What:     `if matters { ... } else { ... }` picks the event kind.
                // Why:      A quiet burst still wakes the reading thread to log that it was ignored.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const event = matters ? 'folder' : 'ignored';
                // ```
                let event = if matters {
                    ChangeToRead::Folder
                } else {
                    ChangeToRead::Ignored
                };
                let _sent = watched_change_sender.send(event);
            });
        let Some(mut watcher) = folder_watcher else {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, "the system gave no watcher");
            return Self {
                current,
                followable,
            };
        };
        // What:     `watch_as_read_only_named_folders` watches one root and answers the handle to tell each folder before reading it,
        //           without watching any folder that appears later by itself.
        // Why:      The watcher reads no folder itself and must not watch a folder someone makes in the home folder;
        //           the reading below tells each folder it opens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = watcher.watchAsReadOnlyNamedFolders(homeDir());
        // ```
        let known: KnownFolders = watcher.watch_as_read_only_named_folders(&gio::glib::home_dir());
        // Start GIO's monitor before the first reading so a change during it is not lost.
        let gio_change_sender = change_sender.clone();
        if let Err(reason) = start_gio_monitor(gio_change_sender) {
            let _ = followable.swap(false, Ordering::AcqRel);
            log_cannot_follow(&logged_fallback, &reason);
            drop(watcher);
            return Self {
                current,
                followable,
            };
        }
        // What:     Read GIO's browser map once and keep it to compare its next answer with.
        // Why:      GIO wakes on changes in its folders that leave the browser list the same too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initialBrowsers = registeredApplications.webBrowsers();
        // ```
        let initial_browsers = registered_applications::web_browsers();
        // What:     `initial_followed` holds the write lock while the first list is read.
        // Why:      The watcher callback waits for this state instead of judging an event against an empty one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initialFollowed = followed.write();
        // ```
        let mut initial_followed = followed
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // The first folder whose watch was refused, if any.
        let mut failed: Option<PathBuf> = None;
        // What:     Read the list and tell the watcher of each folder and its role before it is read.
        // Why:      No change made while the list is read can fall between a read and its watch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initial = findChoicesWithBrowsers(initialBrowsers, (folder, role) => {
        //   if (!followFolder(known, followed, folder, role)) failed = folder;
        // });
        // ```
        let initial = browser_discovery::find_choices_with_browsers(
            initial_browsers.clone(),
            &mut |folder: &Path, role: browser_discovery::SourceFolder| {
                if !follow_folder(&known, &mut initial_followed, folder, role)
                    && failed.is_none()
                {
                    failed = Some(folder.to_path_buf());
                }
            },
        );
        if failed.is_none() && known.was_refused() {
            failed = Some(PathBuf::from("a watched folder"));
        }
        // What:     `drop(initial_followed)` lets the watcher callback read the finished roles.
        // Why:      The roles are complete and no longer change here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // drop(initialFollowed);
        // ```
        drop(initial_followed);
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
                    change_receiver,
                    current_for_thread,
                    followable_for_thread,
                    logged_for_thread,
                    followed_for_thread,
                    initial_browsers,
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
///     Reads the list again after each folder burst that matters
///     or after GIO's browser map changed,
///     replaces the shared list when a reading ends,
///     and falls back to reading for each link when a folder cannot be watched.
/// Why:
///     One read at a time,
///     off every link's path;
///     a quiet burst is logged and reads nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAgainOnChanges(
///   watcher, known, changes, current, followable, logged, followed, browsers,
/// ): void;
/// ```
fn read_again_on_changes(
    _watcher: FolderWatcher,
    known: KnownFolders,
    changes: mpsc::Receiver<ChangeToRead>,
    current: Arc<RwLock<Arc<Vec<Choice>>>>,
    followable: Arc<AtomicBool>,
    logged_fallback: Arc<AtomicBool>,
    followed: Arc<RwLock<Followed>>,
    mut browsers: BTreeMap<String, registered_applications::RegisteredApplication>,
) {
    // `let mut` is a `let` that may change; this thread alone counts its lines.
    let mut lines = LinesAboutChanges {
        left: LINES_ABOUT_CHANGES,
    };
    // What:     `for change in changes` waits for the next message; the loop ends when the senders do.
    // Why:      The watcher and GIO's monitor own the senders; their drop ends this thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const change of changes) { ... }
    // ```
    for change in changes {
        if !followable.load(Ordering::Acquire) {
            return;
        }
        // What:     `match change` picks by event kind.
        // Why:      A quiet burst writes one log line, a folder burst reads,
        //           and GIO's event reads only when its browser map differs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (change) { ... }
        // ```
        match change {
            ChangeToRead::Ignored => {
                lines.write(&format!("picker server: {CHANGE_IGNORED}"));
            }
            ChangeToRead::Folder => {
                // `.clone()` copies the map so the thread keeps its own snapshot when the reading succeeds.
                let folder_browsers = registered_applications::web_browsers();
                if !read_the_list(
                    &known,
                    &followed,
                    folder_browsers.clone(),
                    &current,
                    &followable,
                    &logged_fallback,
                    // `&mut` lends the count for changing it.
                    &mut lines,
                ) {
                    return;
                }
                browsers = folder_browsers;
            }
            ChangeToRead::RegisteredApplications => {
                // `.clone()` copies the new GIO map for the same reason as above.
                let gio_browsers = registered_applications::web_browsers();
                // What:     `if gio_browsers == browsers` compares the two maps by value.
                // Why:      GIO wakes on a change that leaves the browser rows the same,
                //           and that must not read the whole list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (mapsEqual(freshBrowsers, browsers)) { log('browser list change ignored'); continue; }
                // ```
                if gio_browsers == browsers {
                    lines.write(&format!("picker server: {CHANGE_IGNORED}"));
                    continue;
                }
                if !read_the_list(
                    &known,
                    &followed,
                    gio_browsers.clone(),
                    &current,
                    &followable,
                    &logged_fallback,
                    // `&mut` lends the count for changing it.
                    &mut lines,
                ) {
                    return;
                }
                browsers = gio_browsers;
            }
        }
    }
}

/// What:
///     Reads the browser list with `browsers`,
///     tells the watcher of each folder and its role before reading it,
///     and replaces the shared list and followed roles when it ends.
///     Answers whether the reading succeeded.
/// Why:
///     The first reading and each later reading share the same steps and failure path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheList(
///   known, followed, browsers, current, followable, logged, lines,
/// ): boolean;
/// ```
fn read_the_list(
    known: &KnownFolders,
    followed: &Arc<RwLock<Followed>>,
    browsers: BTreeMap<String, registered_applications::RegisteredApplication>,
    current: &Arc<RwLock<Arc<Vec<Choice>>>>,
    followable: &AtomicBool,
    logged_fallback: &AtomicBool,
    lines: &mut LinesAboutChanges,
) -> bool {
    let began = Instant::now();
    // What:     `followed_state` holds the write lock on the followed folders for the whole reading.
    // Why:      A change made while this reading runs waits at that lock and is then judged against this reading's folders,
    //           not the folders of the reading before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const followedState = followed.write();
    // ```
    let mut followed_state = followed
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut fresh_followed = Followed::default();
    let mut failed: Option<PathBuf> = None;
    // What:     Read the whole list, telling the watcher of any new folder and its role before reading it.
    // Why:      A folder that appeared since the last reading gets its watch too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fresh = findChoicesWithBrowsers(browsers, (folder, role) => {
    //   if (!followFolder(known, freshFollowed, folder, role)) failed = folder;
    // });
    // ```
    let fresh = browser_discovery::find_choices_with_browsers(
        browsers,
        &mut |folder: &Path, role: browser_discovery::SourceFolder| {
            if !follow_folder(known, &mut fresh_followed, folder, role)
                && failed.is_none()
            {
                failed = Some(folder.to_path_buf());
            }
        },
    );
    if failed.is_none() && known.was_refused() {
        failed = Some(PathBuf::from("a watched folder"));
    }
    // `if let Some(folder) = failed` handles a watch the system refused.
    if let Some(folder) = failed {
        let _ = followable.swap(false, Ordering::AcqRel);
        log_cannot_follow(logged_fallback, &folder.display().to_string());
        return false;
    }
    *followed_state = fresh_followed;
    // `drop(followed_state)` lets the watcher callback read the folders this reading found.
    drop(followed_state);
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
    lines.write(&format!(
        "picker server: {READ_AGAIN} after a change ({rows} rows, {:.1} ms)",
        elapsed.as_secs_f64() * 1000.0
    ));
    // What:     `crate::` starts a path at this program's own top.
    // Why:      The new list stands in memory the server had not locked yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // serverPagesKeptInMemory.lookAgain();
    // ```
    crate::server_pages_kept_in_memory::look_again();
    return true;
}

/// What:
///     Starts a thread that owns GIO's application monitor
///     in a GLib main context of its own and sends an event when GIO tells of a change.
///     Answers once the monitor stands,
///     or why it could not be started.
/// Why:
///     `g_app_info_monitor_get` takes the current thread-default main context,
///     and its `changed` signal is dispatched only where that context runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGioMonitor(changeSender: Channel<ChangeToRead>): void;
/// ```
fn start_gio_monitor(change_sender: mpsc::Sender<ChangeToRead>) -> Result<(), String> {
    let (ready_sender, ready) = mpsc::channel::<Result<(), String>>();
    // What:     `thread::Builder::new().spawn(closure)` starts the monitor thread.
    // Why:      The GLib main loop must run on a thread that owns its context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { const context = new GMainContext(); context.withThreadDefault(() => { ... }); });
    // ```
    let spawned = thread::Builder::new()
        .name("app info monitor".into())
        .spawn(move || {
            // What:     `gio::glib::MainContext::new()` creates a context this thread alone owns.
            // Why:      The server's main thread runs Slint's event loop, not a GLib main loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const context = new GLib.MainContext();
            // ```
            let context = gio::glib::MainContext::new();
            // What:     `.with_thread_default(|| { ... })` makes `context` the thread-default context
            //           while the closure runs.
            // Why:      `AppInfoMonitor::get` binds the monitor to the current thread-default context.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // context.withThreadDefault(() => { ... });
            // ```
            let outcome = context.with_thread_default(|| {
                // What:     `gio::AppInfoMonitor::get()` makes GIO's monitor in this thread's context.
                // Why:      GIO fires it when it empties its application list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const monitor = Gio.AppInfoMonitor.get();
                // ```
                let monitor = gio::AppInfoMonitor::get();
                // What:     `pending` is set while one quiet timer runs for GIO's burst.
                // Why:      A second GIO signal before the timer fires joins the same reading.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const pending = { value: false };
                // ```
                let pending = Arc::new(AtomicBool::new(false));
                let callback_context = context.clone();
                // What:     `.connect_changed(move |_| { ... })` connects a signal handler that outlives this call.
                // Why:      Each firing starts one quiet timer whose end sends one event to the reading thread;
                //           the handler and monitor stay alive while the main loop runs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const handler = monitor.connect('changed', () => {
                //   if (pending.value) return;
                //   pending.value = true;
                //   setTimeout(() => { pending.value = false; changeSender.send('registered-applications'); }, 500);
                // });
                // ```
                let _handler = monitor.connect_changed(move |_monitor| {
                    if pending.swap(true, Ordering::AcqRel) {
                        return;
                    }
                    let pending_for_timeout = Arc::clone(&pending);
                    let sender_for_timeout = change_sender.clone();
                    // What:     `timeout_source_new(...).attach(Some(&callback_context))` arms a timer on the monitor's
                    //           own GLib context.
                    // Why:      The timer must run in the same main loop that runs the monitor.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const source = GLib.timeoutSourceNew(500); source.attach(callbackContext);
                    // ```
                    let quiet_timer = gio::glib::timeout_source_new(
                        QUIET_AFTER_GIO_CHANGE,
                        Some("app info monitor quiet time"),
                        gio::glib::Priority::DEFAULT,
                        move || {
                            pending_for_timeout.store(false, Ordering::Release);
                            let _sent = sender_for_timeout.send(ChangeToRead::RegisteredApplications);
                            return gio::glib::ControlFlow::Break;
                        },
                    );
                    let _attached = quiet_timer.attach(Some(&callback_context));
                });
                // What:     `MainLoop::new(Some(&context), false)` makes a main loop over `context`.
                // Why:      The monitor's signal source runs only while that loop iterates.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const mainLoop = new GLib.MainLoop(context, false);
                // ```
                let main_loop = gio::glib::MainLoop::new(Some(&context), false);
                // Tell the starting thread that the monitor stands.
                let _sent = ready_sender.send(Ok(()));
                main_loop.run();
            });
            if let Err(context_error) = outcome {
                // `.to_string()` copies GLib's error text into owned text.
                let _sent = ready_sender.send(Err(context_error.to_string()));
            }
        });
    if let Err(spawn_error) = spawned {
        return Err(format!("no monitor thread could be started: {spawn_error}"));
    }
    return match ready.recv() {
        Ok(result) => result,
        Err(_) => Err("the monitor thread ended before it started".to_owned()),
    };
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
/// function followFolder(known: KnownFolders, followed: Followed, folder: string): boolean;
/// ```
fn follow_folder(
    known: &KnownFolders,
    followed: &mut Followed,
    folder: &Path,
    role: browser_discovery::SourceFolder,
) -> bool {
    // What:     Walk from `folder` up to the nearest folder that exists.
    // Why:      `inotify` can watch only an existing folder; its parent tells when a missing one appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target = folder; while (!isDirectory(target)) target = dirname(target);
    // ```
    let mut target: &Path = folder;
    while !target.is_dir() {
        let Some(parent) = target.parent() else {
            return false;
        };
        if parent == target {
            return false;
        }
        target = parent;
    }
    // What:     `followed.record(folder, role, target == folder)` remembers whether `folder` exists.
    // Why:      A missing folder matters when its ancestor appears; an existing one only by its sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // followed.record(folder, role, target === folder);
    // ```
    followed.record(folder, role, target == folder);
    // What:     Ask the watcher about `target` on every reading, whether it is still watched or needs its watch again.
    // Why:      A folder swapped out and back loses its watch, and only the watcher knows which watches stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = known.aboutToList(target);
    // ```
    let watched = known.about_to_list(target);
    return watched && !known.was_refused();
}

/// What:
///     Whether a reported change can alter the browser list.
/// Why:
///     A browser or desktop writes many files beside the ones the list reads;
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
///     Whether a changed path is one of the named sources,
///     or a folder whose coming or going changes the list.
/// Why:
///     The watcher reports every entry in a watched folder;
///     only the named files and folders need a reading.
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
    // `.is_some_and(|folder| ...)` asks whether the parent exists in the followed map and passes it.
    let parent_roles = path
        .parent()
        .and_then(|parent| return followed.existing.get(parent));
    // `.file_name()` is the last part of the path; `.to_str()` views it as UTF-8 or answers nothing.
    let Some(name) = path.file_name().and_then(|part| return part.to_str()) else {
        return false;
    };
    // A followed folder that exists matters when it is removed or renamed.
    if structural && followed.existing.contains_key(path) {
        return true;
    }
    // A followed folder that is missing matters itself or through any ancestor made for it.
    if structural {
        for folder in followed.missing.keys() {
            // `.starts_with(path)` is true when `folder` lies at or below `path`.
            if folder.starts_with(path) {
                return true;
            }
        }
    }
    let Some(roles) = parent_roles else {
        return false;
    };
    // What:     `for role in roles` checks each role the parent folder holds.
    // Why:      The same path could belong to more than one role's folder in a test layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const role of roles) { ... }
    // ```
    for role in roles {
        // What:     `match role` picks the exact source file names of that folder's role.
        // Why:      Firefox writes other databases in a profile all day, and they must not read the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (role) { case 'firefoxRoot': return name === 'profiles.ini'; ... }
        // ```
        match role {
            browser_discovery::SourceFolder::FirefoxRoot => {
                if name == "profiles.ini" {
                    return true;
                }
            }
            browser_discovery::SourceFolder::ProfileGroups => {
                if is_profile_group_database(name) {
                    return true;
                }
            }
            browser_discovery::SourceFolder::Profile => {
                if name == "compatibility.ini" {
                    return true;
                }
            }
            browser_discovery::SourceFolder::HeliumRoot => {
                if name == "Local State" {
                    return true;
                }
            }
        }
    }
    return false;
}

/// What:
///     Whether `name` is a Firefox profile group database or one of its SQLite side files.
/// Why:
///     A running Firefox keeps committed group changes in the `-wal` file until it checkpoints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProfileGroupDatabase(name: string): boolean;
/// ```
fn is_profile_group_database(name: &str) -> bool {
    if name.ends_with(".sqlite") {
        return true;
    }
    // What:     `for ending in [...]` checks each SQLite side-file suffix in turn.
    // Why:      `-wal`, `-shm` and `-journal` belong to the database of that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ending of ['.sqlite-wal', '.sqlite-shm', '.sqlite-journal']) { ... }
    // ```
    for ending in [".sqlite-wal", ".sqlite-shm", ".sqlite-journal"] {
        // What:     `name.strip_suffix(ending)` answers the text before the ending, or nothing.
        // Why:      An empty base is no database name, so it does not count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = name.endsWith(ending) ? name.slice(0, -ending.length) : undefined;
        // ```
        if let Some(base) = name.strip_suffix(ending)
            && !base.is_empty()
        {
            return true;
        }
    }
    return false;
}

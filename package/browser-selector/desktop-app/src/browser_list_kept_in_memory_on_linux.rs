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
//!
//! What a changed path means stands in `changes_waking_the_browser_list_reading_thread_on_linux.rs`,
//! the GIO monitor thread stands in `gio_monitor_thread_of_the_browser_list_on_linux.rs`,
//! and the bounded lines about changes stand in `lines_about_changes_to_the_browser_list_on_linux.rs`.

/// A map kept in key order.
/// What:
///     `BTreeMap` keeps values by key in order and finds a key quickly.
///     Its sibling `HashMap` has no order.
/// Why:
///     The reading thread keeps GIO's last browser map so a GIO change that leaves the browsers the same reads nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map<string, RegisteredApplication>`.
/// ```
use std::collections::BTreeMap;

/// A borrowed path and an owned one.
/// What:
///     `Path` is a path someone else owns and `PathBuf` one this value owns.
/// Why:
///     The reading thread walks changed paths as `Path` and records a failed folder as an owned `PathBuf`.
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

/// The reasons and rules for a change to wake the reading thread.
/// What:
///     A sibling file of this program:
///     `ChangeToRead` is what the folder watcher or GIO's monitor sends,
///     `Followed` is the folders and their roles,
///     `change_matters` decides whether a folder burst can alter the list,
///     and `follow_folder` tells the watcher of a folder before it is read.
/// Why:
///     This file owns the reading thread and needs those decisions and the folder state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   type ChangeToRead,
///   type Followed,
///   changeMatters,
///   followFolder,
/// } from './changes_waking_the_browser_list_reading_thread_on_linux.ts';
/// ```
use crate::changes_waking_the_browser_list_reading_thread::{
    ChangeToRead,
    Followed,
    change_matters,
    follow_folder,
};

/// The bounded log lines about changes to the browser list.
/// What:
///     A sibling file of this program:
///     `LinesAboutChanges` counts the lines still allowed,
///     `LINES_ABOUT_CHANGES` is how many lines one server writes,
///     `READ_AGAIN` and `CHANGE_IGNORED` are the words of the two change lines,
///     and `log_cannot_follow` writes the one line that says the list cannot be followed.
/// Why:
///     The reading and starting code write through those helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LinesAboutChanges, logCannotFollow } from './lines_about_changes_to_the_browser_list_on_linux.ts';
/// ```
use crate::lines_about_changes_to_the_browser_list::{
    CHANGE_IGNORED,
    LINES_ABOUT_CHANGES,
    LinesAboutChanges,
    READ_AGAIN,
    log_cannot_follow,
};

/// The thread that hears GIO's monitor.
/// What:
///     A sibling file of this program whose `start_gio_monitor` starts that thread and answers when the monitor stands.
/// Why:
///     Starting the list starts the monitor before the first reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startGioMonitor } from './gio_monitor_thread_of_the_browser_list_on_linux.ts';
/// ```
use crate::gio_monitor_thread_of_the_browser_list::start_gio_monitor;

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

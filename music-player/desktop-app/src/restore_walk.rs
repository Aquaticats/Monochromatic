//! Background work for a session restore.
//!
//! What:
//! `spawn_restore_walk` starts one thread that lists the root folder.
//! `spawn_keystore_open` waits for the OS keystore at the same time.
//! Both send `RestoreEvent` values to the controller and wake its thread.
//! Why:
//! the saved track must be ready before the rest of a large library is walked.
//! The walk must not block the engine thread that loads it.

/// Imports the owned path type used by the walk events.
use std::path::PathBuf;
/// Imports the bounded one-shot channel sender shared with the controller.
use std::sync::mpsc::Sender;
/// Imports the thread handle and spawning function.
use std::thread::{
    self,
    Thread,
};
/// Imports the instant type that starts the rest walk's batch timer.
use std::time::Instant;

/// Imports the cache handle that receives finished-folder reports and supplies any lock secret.
use crate::peakcache::CacheHandle;
/// Imports the batch names and pacing constants shared with the folder scan.
use crate::scan_stream::{
    batch_names,
    pause_from_environment,
};

/// One message from the restore workers to the controller.
pub(crate) enum RestoreEvent {
    /// The keystore answer and the selected track it let the cache unseal.
    Keystore {
        /// Restore attempt this answer belongs to.
        id: u64,
        /// Whether the OS keystore opened a cache generation.
        opened: bool,
        /// Selected track path.
        /// This is `None` when it stayed sealed or none was saved.
        selected: Option<PathBuf>,
    },
    /// A listed folder's time lock opened the cache and unsealed the selected track.
    Lock {
        /// Restore attempt this lock answer belongs to.
        id: u64,
        /// Selected track path.
        selected: Option<PathBuf>,
    },
    /// The selected track's page has been listed in walk order.
    Page {
        /// Restore attempt this page belongs to.
        id: u64,
        /// Tracks of the selected page in walk order.
        list: crate::prepared_track_list::PreparedList,
    },
    /// The first album folder of the rest walk has been listed.
    FirstAlbumListed {
        /// Restore attempt this listing belongs to.
        id: u64,
    },
    /// One batch of the rest walk positioned in the final queue.
    Batch {
        /// Restore attempt this batch belongs to.
        id: u64,
        /// Queue position of the first name.
        first_index: usize,
        /// Names relative to the opened folder.
        names: Vec<String>,
        /// The files of those names,
        /// so that one can be played before the walk ends.
        paths: Vec<PathBuf>,
        /// Whether the walk sends it because it waits for a folder,
        /// so the window lists what it has although the rows have not doubled.
        walk_waits: bool,
    },
    /// The whole opened folder has been walked.
    WalkDone {
        /// Restore attempt this walk belongs to.
        id: u64,
        /// Every track in final walk order.
        list: crate::prepared_track_list::PreparedList,
        /// Files observed during the walk for the music-folder look.
        observed: Vec<truepeak_core::facts_of_a_library::ObservedFile>,
        /// The paths that gave no answer,
        /// below which nothing is known,
        /// as a set made on the walk's thread.
        unanswered: std::collections::HashSet<PathBuf>,
        /// What the walk could not read,
        /// for the music-folder look.
        gaps: crate::drive_answer::Gaps,
    },
}

/// Declares what one folder holds,
/// as the restore walk keeps it.
#[path = "restore_folder_read.rs"]
mod folder_read;
/// Declares the folder listing and batch state module.
#[path = "restore_folder_walk.rs"]
mod folder_walk;
/// Declares the selected page plan module.
#[path = "restore_page_plan.rs"]
mod page_plan;

/// Imports the record of one folder and the reading of one.
use self::folder_read::{
    FolderListing,
    read_folder,
};
/// Imports the folder listing and batch walk state.
use self::folder_walk::{
    RestWalk,
    report_folder_listing,
};
/// Imports the page plan and its root walk.
use self::page_plan::{
    PagePlan,
    plan_page,
    walk_root_batched,
};

/// Runs the scan worker.
/// It lists the root immediately,
/// reports each folder's listing and locks,
/// and walks the tree.
fn run_restore_walk(
    id: u64,
    root: PathBuf,
    selected: Option<PathBuf>,
    cache: CacheHandle,
    events: Sender<RestoreEvent>,
    wake: Thread,
    known: Option<monochromatic_debounced_folder_watch::KnownFolders>,
) -> bool {
    // What:     `is_folder(&root)` returns `Ok` with whether the saved path is a folder, or `Err` with why that
    //           cannot be told.
    // Why:      A folder that does not answer must not be taken for a single file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rootIsDir: boolean | Error; try { rootIsDir = isFolder(root); } catch (error) { rootIsDir = error; }
    // ```
    let root_kind: std::io::Result<bool> = monochromatic_drive_answer::is_folder(&root);
    let mut folders = crate::folders_read_ahead::FoldersReadAhead::new(
        crate::folders_read_ahead::HowFoldersAreAsked::telling(known),
        &root,
    );
    let root_listing: Option<FolderListing> = if matches!(root_kind, Ok(true)) {
        Some(read_folder(&mut folders, &root))
    } else {
        None
    };
    let Some(listing) = root_listing else {
        // A saved path that did not answer gives no track and no whole look.
        let mut denied: Vec<PathBuf> = Vec::new();
        let (tracks, unanswered): (Vec<PathBuf>, Vec<PathBuf>) = match root_kind {
            Ok(_) => (
                crate::playback::expand_paths(vec![root.clone()]),
                Vec::new(),
            ),
            Err(error) => {
                tracing::warn!(root = %root.display(), error = %error, "the saved folder does not answer");
                // `==` asks whether the failure is the system refusing.
                if error.kind() == std::io::ErrorKind::PermissionDenied {
                    denied.push(root.clone());
                }
                (Vec::new(), vec![root.clone()])
            }
        };
        let event = RestoreEvent::WalkDone {
            id,
            // The pages are made on this thread.
            list: crate::prepared_track_list::PreparedList::prepare(tracks, Some(&root)),
            observed: Vec::new(),
            gaps: crate::drive_answer::Gaps::of(&root, &unanswered, &denied),
            unanswered: unanswered.into_iter().collect(),
        };
        let _ = events.send(event);
        wake.unpark();
        return true;
    };
    // What:     Report the opened folder's own files to the cache page catalog before its subfolders.
    // Why:      Page clusters keep root loose files in their walk position and locks need the root rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportFolderListing(cache, root, root, listing.entries);
    // ```
    report_folder_listing(&cache, &root, &root, &listing.entries);
    let mut sink = RestWalk::new(id, root.clone(), cache.clone(), events, wake, folders);
    sink.record_listing(&root, &listing);
    let plan: PagePlan = match selected.as_deref() {
        Some(path) => plan_page(&root, path, &listing, &cache, &mut sink),
        None => PagePlan::None,
    };
    match &plan {
        PagePlan::Folder {
            tracks,
            ..
        }
        | PagePlan::Letter {
            tracks,
        } => {
            let event = RestoreEvent::Page {
                id,
                list: crate::prepared_track_list::PreparedList::prepare(
                    tracks.clone(),
                    Some(&root),
                ),
            };
            if !sink.send(event) {
                return false;
            }
        }
        PagePlan::None => {}
    }
    if !walk_root_batched(&listing, &plan, &mut sink) {
        return false;
    }
    if !sink.finish() {
        return false;
    }
    if !matches!(plan, PagePlan::None) {
        crate::walk_order::sort_in_walk_order(&root, &mut sink.out);
    }
    // What:     `mut` makes the list changeable; `if let Some(saved) = ..` runs when a track is saved. `std::slice::from_ref`
    //           lends one path as a list of one.
    // Why:      a saved track in a folder that gave no answer stays listed. Adding it sorts the whole list, so it is
    //           done on this thread and not by the controller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (selected) keepWhatGaveNoAnswer(root, [selected], tracks, sink.unanswered);
    // ```
    let mut tracks: Vec<PathBuf> = std::mem::take(&mut sink.out);
    if let Some(saved) = selected.as_ref() {
        crate::drive_answer::keep_what_gave_no_answer(
            &root,
            std::slice::from_ref(saved),
            &mut tracks,
            &sink.unanswered,
        );
    }
    let event = RestoreEvent::WalkDone {
        id,
        // The pages are made on this thread.
        list: crate::prepared_track_list::PreparedList::prepare(tracks, Some(&root)),
        observed: std::mem::take(&mut sink.observed),
        gaps: crate::drive_answer::Gaps::of(&root, &sink.unanswered, &sink.denied),
        unanswered: std::mem::take(&mut sink.unanswered).into_iter().collect(),
    };
    return sink.send(event);
}

/// Starts the scan worker thread.
pub(crate) fn spawn_restore_walk(
    id: u64,
    root: PathBuf,
    selected: Option<PathBuf>,
    cache: CacheHandle,
    events: Sender<RestoreEvent>,
    wake: Thread,
    settled: Sender<()>,
    known: Option<monochromatic_debounced_folder_watch::KnownFolders>,
) {
    let _detached = thread::spawn(move || {
        let done = wake.clone();
        if !run_restore_walk(id, root, selected, cache.clone(), events, wake, known) {
            return;
        }
        // The walk's end is answered first: the end of the listing may wait for the keyring.
        cache.finish_listing();
        cache.wait_unlock_settled();
        // `send` fails only when nobody listens any more.
        let _ = settled.send(());
        done.unpark();
    });
}

/// Starts the keystore and lock waiter threads.
/// The keystore thread answers the quiet keystore call while the lock waiter watches for a listed folder's lock.
pub(crate) fn spawn_keystore_open(
    id: u64,
    cache: crate::peakcache::CacheHandle,
    sealed: Option<String>,
    plain_selected: Option<PathBuf>,
    events: Sender<RestoreEvent>,
    wake: Thread,
) {
    let keystore_cache = cache.clone();
    let keystore_events = events.clone();
    let keystore_wake = wake.clone();
    let keystore_sealed = sealed.clone();
    let keystore_plain = plain_selected.clone();
    // What:     Start the quiet keystore call on its own thread.
    // Why:      The quiet call runs concurrently with the listing so whichever secret answers first wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // thread.spawn(() => { const opened = cache.unlockKeystore(); ... });
    // ```
    let _keystore_thread = thread::spawn(move || {
        let opened: bool = keystore_cache.unlock_keystore();
        let selected: Option<PathBuf> = if opened {
            match &keystore_sealed {
                Some(sealed_hex) => keystore_cache.open_selected(sealed_hex),
                None => keystore_plain,
            }
        } else {
            None
        };
        let event = RestoreEvent::Keystore {
            id,
            opened,
            selected,
        };
        let _ = keystore_events.send(event);
        keystore_wake.unpark();
    });
    // What:     Start a separate waiter for a listed folder's lock secret.
    // Why:      A lock that opens during listing resumes the saved track even while the keystore call is still running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // thread.spawn(() => { if (!cache.waitUnlocked()) return; const p = sealed ? cache.openSelected(sealed) : plain; ... });
    // ```
    let _lock_thread = thread::spawn(move || {
        let secret_opened: bool = cache.wait_unlocked();
        if !secret_opened {
            return;
        }
        let resolved: Option<PathBuf> = match &sealed {
            Some(sealed_hex) => cache.open_selected(sealed_hex),
            None => plain_selected,
        };
        if resolved.is_some() {
            let lock_event = RestoreEvent::Lock {
                id,
                selected: resolved,
            };
            let _ = events.send(lock_event);
            wake.unpark();
        }
    });
}

/// Returns the batch names of `paths` for the walk's parent module.
pub(super) fn names_for(
    root: &std::path::Path,
    paths: &[PathBuf],
) -> Vec<String> {
    return batch_names(root, paths);
}

/// Returns the configured pause after each reported batch.
pub(super) fn walk_pause() -> std::time::Duration {
    return pause_from_environment();
}

/// Returns the instant now for the walk's batch pacing.
pub(super) fn walk_started() -> Instant {
    return Instant::now();
}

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
/// Imports the bounded one-shot channel ends shared with the controller.
use std::sync::mpsc::{
    Receiver,
    Sender,
};
/// Imports the thread handle and spawning function.
use std::thread::{
    self,
    Thread,
};
/// Imports the instant type that starts the rest walk's batch timer.
use std::time::Instant;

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
    /// The selected track's page has been listed in walk order.
    Page {
        /// Restore attempt this page belongs to.
        id: u64,
        /// Tracks of the selected page in walk order.
        tracks: Vec<PathBuf>,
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
    },
    /// The whole opened folder has been walked.
    WalkDone {
        /// Restore attempt this walk belongs to.
        id: u64,
        /// Every track in final walk order.
        tracks: Vec<PathBuf>,
    },
}

/// Declares the folder listing and batch state module.
#[path = "restore_folder_walk.rs"]
mod folder_walk;
/// Declares the selected page plan module.
#[path = "restore_page_plan.rs"]
mod page_plan;

/// Imports the folder listing and batch walk state.
use self::folder_walk::{
    FolderListing,
    RestWalk,
    read_folder,
};
/// Imports the page plan and its root walk.
use self::page_plan::{
    PagePlan,
    plan_page,
    walk_root_batched,
};

/// Runs the scan worker.
/// It lists the root first and then waits for the selected path.
fn run_restore_walk(
    id: u64,
    root: PathBuf,
    selection_rx: Receiver<Option<PathBuf>>,
    events: Sender<RestoreEvent>,
    wake: Thread,
) {
    let root_is_dir: bool = root.is_dir();
    let root_listing: Option<FolderListing> = if root_is_dir {
        Some(read_folder(&root))
    } else {
        None
    };
    let selected: Option<PathBuf> = selection_rx.recv().unwrap_or_default();
    let Some(listing) = root_listing else {
        let tracks: Vec<PathBuf> = crate::playback::expand_paths(vec![root.clone()]);
        let event = RestoreEvent::WalkDone {
            id,
            tracks,
        };
        let _ = events.send(event);
        wake.unpark();
        return;
    };
    let plan: PagePlan = match selected.as_deref() {
        Some(path) => plan_page(&root, path, &listing),
        None => PagePlan::None,
    };
    match &plan {
        PagePlan::Folder {
            tracks,
            ..
        }
        | PagePlan::Letter { tracks } => {
            let event = RestoreEvent::Page {
                id,
                tracks: tracks.clone(),
            };
            if events.send(event).is_err() {
                wake.unpark();
                return;
            }
            wake.unpark();
        }
        PagePlan::None => {}
    }
    let mut sink = RestWalk::new(id, root.clone(), events, wake);
    if !walk_root_batched(&listing, &plan, &mut sink) {
        return;
    }
    if !sink.finish() {
        return;
    }
    if !matches!(plan, PagePlan::None) {
        crate::walk_order::sort_in_walk_order(&root, &mut sink.out);
    }
    let tracks: Vec<PathBuf> = std::mem::take(&mut sink.out);
    let event = RestoreEvent::WalkDone {
        id,
        tracks,
    };
    let _ = sink.send(event);
}

/// Starts the scan worker thread.
/// It owns the receiver of the selected path.
pub(crate) fn spawn_restore_walk(
    id: u64,
    root: PathBuf,
    selection_rx: Receiver<Option<PathBuf>>,
    events: Sender<RestoreEvent>,
    wake: Thread,
) {
    let _detached = thread::spawn(move || {
        run_restore_walk(id, root, selection_rx, events, wake);
    });
}

/// Starts the keystore worker thread.
/// It opens the cache and unseals the selected path.
pub(crate) fn spawn_keystore_open(
    id: u64,
    cache: crate::peakcache::CacheHandle,
    sealed: Option<String>,
    plain_selected: Option<PathBuf>,
    events: Sender<RestoreEvent>,
    wake: Thread,
) {
    let _detached = thread::spawn(move || {
        let opened: bool = cache.unlock_keystore();
        let selected: Option<PathBuf> = if opened {
            match sealed {
                Some(sealed_hex) => cache.open_selected(&sealed_hex),
                None => plain_selected,
            }
        } else {
            None
        };
        let event = RestoreEvent::Keystore {
            id,
            opened,
            selected,
        };
        let _ = events.send(event);
        wake.unpark();
    });
}

/// Returns the batch names of `paths` for the walk's parent module.
pub(super) fn names_for(root: &std::path::Path, paths: &[PathBuf]) -> Vec<String> {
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

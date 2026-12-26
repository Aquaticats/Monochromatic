//! What the controller asks the music folder's drive,
//! and the thread that asks it.
//!
//! What:
//! [`Asked`] is a snapshot of what a question needs,
//! [`ask`] answers it with file-system calls,
//! and [`Answer`] is what comes back.
//! Nothing here touches the controller.
//! Why:
//! a network drive or a sleeping disk can take minutes to answer,
//! and the controller's thread fills one second of audio.

/// The planner of queue edits and its plan.
use crate::change_plan::{
    Plan,
    plan_changes,
};
/// The file-system answers the planner asks for.
use crate::disk_view::RealDisk;
/// Import what a walk could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gaps } from './drive_answer';
/// ```
use crate::drive_answer::Gaps;
/// The private cache,
/// which a plain open's walk reports its listings to.
use crate::peakcache::CacheHandle;
/// One folder's page rows for the private cache.
use crate::peakcache::pages::PageListingChunk;
/// A list with its pages,
/// made on the asking thread.
use crate::prepared_track_list::PreparedList;
/// The folder walk and its listener.
use crate::scan_stream::scan_streaming;
/// What:
/// `use monochromatic_debounced_folder_watch::{Change, DirtyPaths};` imports from the folder watcher's crate (`package/debounced-folder-watch/core-rust`).
/// Why:
/// a question carries the change the watcher reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Change, DirtyPaths } from "monochromatic-debounced-folder-watch";
/// ```
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};
/// Observed size and time by path,
/// and the set the facts need.
use std::collections::{
    HashMap,
    HashSet,
};
/// Paths of the folder and its files.
use std::path::{
    Path,
    PathBuf,
};
/// The channel the answers come back through.
use std::sync::mpsc::Sender;
/// The list is shared without a copy,
/// and the flag is shared with the thread.
use std::sync::{
    Arc,
    Mutex,
};
/// The questions' size and time record of one file.
use truepeak_core::facts_of_a_library::ObservedFile;

/// A test's stand-in for a drive that does not answer.
#[cfg(test)]
#[path = "folder_question_hung_drive.rs"]
pub(crate) mod hung_drive;

/// Comparing a finished walk with a list that changed meanwhile.
#[path = "walk_over_a_newer_list.rs"]
mod newer_list;
/// What:
///     `pub(crate) use` passes the function on under this module's name.
/// Why:
///     the controller starts the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { overANewerList } from './walk_over_a_newer_list';
/// ```
pub(crate) use newer_list::over_a_newer_list;

/// The listener of a folder walk and the walk that reports to it.
#[path = "folder_question_walk.rs"]
mod walk;
/// Import the walk's listener and helpers.
use walk::{
    Listener,
    drive_now,
    listener,
    walk_again,
};

/// What is to be found out.
pub(crate) enum Question {
    /// What the named paths,
    /// or the whole folder,
    /// hold now.
    Changed(
        /// The change the watcher reported.
        Change,
    ),
    /// What a folder opened without a music-folder cache holds.
    PlainOpen {
        /// Told once the private cache has the listing,
        /// which the answer does not wait for.
        settled: Sender<()>,
    },
}

/// A question with everything it needs,
/// copied so that the thread borrows nothing from the controller.
pub(crate) struct Asked {
    /// The opened folder.
    pub(crate) root: PathBuf,
    /// What to find out.
    pub(crate) question: Question,
    /// The list as it stood when asked.
    /// `Arc<T>` is a shared pointer with a thread-safe owner count (not `Rc<T>`,
    /// which stays on one thread),
    /// so a million paths are lent and not copied.
    pub(crate) tracks: Arc<Vec<PathBuf>>,
    /// The file whose audio is loaded,
    /// to be looked at again.
    pub(crate) loaded: Option<PathBuf>,
    /// The files that failed to decode,
    /// each with the version that failed,
    /// shared with the controller so that the thread and not the controller copies them out.
    /// `Mutex<T>` is a lock around a value and `Arc<..>` lets two threads own it.
    pub(crate) reported: ReportedFailures,
    /// The drive the folder was first seen on,
    /// to tell an empty folder from a mount point its drive has left.
    pub(crate) device: Option<u64>,
}

/// What the drive said about single files,
/// beside the listing itself.
#[derive(Default)]
pub(crate) struct DriveNow {
    /// The loaded file and its version now,
    /// when it could be looked at.
    pub(crate) loaded: Option<(PathBuf, u64)>,
    /// The files that failed to decode before and are still there,
    /// to be tried again.
    pub(crate) failed_before: HashSet<PathBuf>,
}

/// What:
///     `type` gives a long type a short name.
///     It is the map of files that failed to decode to the version that failed,
///     behind a lock,
///     shared between threads.
/// Why:
///     the controller,
///     the sweep reports and the asking thread use one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedFailures = Map<string, number | undefined>;
/// ```
pub(crate) type ReportedFailures = Arc<Mutex<HashMap<PathBuf, Option<u64>>>>;

/// What:
///     `still_failing` forgets the failed files that are gone and answers the others.
///     `&Path` and `&ReportedFailures` borrow the folder and the map.
/// Why:
///     it asks the drive once for each failed file and copies their paths,
///     neither of which the controller's thread may pay for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillFailing(root: string, reported: ReportedFailures): Set<string>
/// ```
pub(crate) fn still_failing(
    root: &Path,
    reported: &ReportedFailures,
) -> HashSet<PathBuf> {
    // The paths are copied out so that the lock is not held while the drive is asked.
    let asked: Vec<PathBuf> = crate::mutex_poison_recovery::lock_recovering_from_poison(reported)
        .keys()
        .cloned()
        .collect();
    crate::walked::note(asked.len());
    let mut vanished: Vec<PathBuf> = Vec::new();
    for path in asked {
        if matches!(std::fs::symlink_metadata(&path), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        {
            vanished.push(path);
        }
    }
    // A drive that went silent finds every file "not found"; that forgets nothing.
    // `&&` asks the opened folder only when something seemed gone.
    if !vanished.is_empty() && !monochromatic_drive_answer::opened_folder_answers(root) {
        vanished.clear();
    }
    let mut left = crate::mutex_poison_recovery::lock_recovering_from_poison(reported);
    for path in &vanished {
        left.remove(path);
    }
    // What:     `.take(n)` stops after the first `n` paths.
    // Why:      A refresh of more named files than `MAX_DIRTY_PATHS` looks at every track instead,
    //           so one path more than that says all there is to say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Set([...left.keys()].slice(0, MAX_DIRTY_PATHS + 1));
    // ```
    return left
        .keys()
        .take(monochromatic_debounced_folder_watch::MAX_DIRTY_PATHS + 1)
        .cloned()
        .collect();
}

/// A walk's result,
/// compared with the list it was asked about on the walking thread.
pub(crate) struct Relisted {
    /// The list it was compared with.
    pub(crate) base: Arc<Vec<PathBuf>>,
    /// The new list with its pages;
    /// `None` when the walk found the list as it was.
    pub(crate) list: Option<PreparedList>,
    /// The tracks of `base` that are not in the new list.
    pub(crate) removed: Vec<PathBuf>,
}

/// Compare what a walk of `root` found with `base`,
/// keeping the tracks under places that did not answer.
/// It passes over both lists,
/// so it belongs on the walking thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relist(base: string[], root: string, fresh: string[], unanswered: string[]): Relisted
/// ```
pub(crate) fn relist(
    base: Arc<Vec<PathBuf>>,
    root: &Path,
    mut fresh: Vec<PathBuf>,
    unanswered: &[PathBuf],
) -> Relisted {
    // `&base` lends the old list and `&mut fresh` lets the call add to the new one.
    crate::drive_answer::keep_what_gave_no_answer(root, &base, &mut fresh, unanswered);
    // `crate::walked::note` counts this pass for the tests.
    crate::walked::note(base.len());
    // `fresh == *base` compares the two arrays element by element; `*base` reads through the shared pointer.
    if fresh == *base {
        // `Vec::new()` is an empty array and `None` is "nothing".
        return Relisted {
            base,
            list: None,
            removed: Vec::new(),
        };
    }
    // What:     `HashSet<&Path>` is a set of borrowed paths; `.collect()` fills it from the new list,
    //           and `.cloned()` copies each old path that the set does not hold.
    // Why:      the listings of the tracks that left are removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Set(fresh); const removed = base.filter((p) => !present.has(p));
    // ```
    let removed: Vec<PathBuf> = {
        let present: HashSet<&Path> = fresh.iter().map(PathBuf::as_path).collect();
        let mut gone: Vec<PathBuf> = Vec::new();
        for path in base.iter() {
            if !present.contains(path.as_path()) {
                // `clone()` copies the path, which the old list keeps.
                gone.push(path.clone());
            }
        }
        gone
    };
    let list: PreparedList = PreparedList::prepare(fresh, Some(root));
    // `Some(list)` wraps the new list.
    return Relisted {
        base,
        list: Some(list),
        removed,
    };
}

/// One message from the thread.
pub(crate) enum Answer {
    /// The opened folder is no longer there,
    /// so nothing that was found about it counts.
    Gone,
    /// A plain open found more tracks.
    Batch {
        /// Position of the first name in the list.
        first_index: usize,
        /// Names to show.
        names: Vec<String>,
        /// The files of those names,
        /// so that one can be played before the walk ends.
        paths: Vec<PathBuf>,
        /// Whether the walk sends it because it waits for a folder,
        /// so the window lists what it has although the rows have not doubled.
        walk_waits: bool,
    },
    /// The whole folder was walked again.
    Walked {
        /// What the walk found,
        /// compared with the list it was asked about.
        relisted: Relisted,
        /// Size and time of every audio file seen.
        observed: Vec<ObservedFile>,
        /// Page rows,
        /// sent to the cache only if the folder is still open.
        chunks: Vec<PageListingChunk>,
        /// What single files are like now.
        drive: DriveNow,
    },
    /// The named paths were planned against `tracks`.
    Planned {
        /// The list the plan's positions count in.
        tracks: Arc<Vec<PathBuf>>,
        /// The named paths,
        /// asked again when the list has changed.
        dirty: DirtyPaths,
        /// The edits.
        plan: Plan,
        /// The list after the edits,
        /// with its pages;
        /// `None` when the plan leaves the list as it is.
        list: Option<PreparedList>,
        /// Size and time of the files the plan looked at.
        observed: HashMap<PathBuf, (u64, i128)>,
        /// What single files are like now.
        drive: DriveNow,
    },
    /// A plain open ended.
    Opened {
        /// Every track,
        /// with its pages.
        list: PreparedList,
        /// Size and time of every audio file seen.
        observed: Vec<ObservedFile>,
        /// What the walk could not read.
        gaps: Gaps,
        /// Whether a folder was walked;
        /// a single file has no listing to tell the library about.
        was_folder: bool,
    },
}

/// The sending end of a question (`folder_question_reply.rs`).
#[path = "folder_question_reply.rs"]
mod reply;
/// Passed on to the controller.
pub(crate) use reply::Reply;

/// Answer one question.
/// Every call here may block for as long as the drive likes.
pub(crate) fn ask(
    asked: Asked,
    cache: &CacheHandle,
    reply: &Reply,
) {
    let Asked {
        root,
        question,
        tracks,
        loaded,
        reported,
        device,
    } = asked;
    // A test's stand-in for a drive that does not answer.
    #[cfg(test)]
    hung_drive::wait_for(&root);
    // A folder closed while the drive was silent is asked nothing more:
    // a late plain open would otherwise clear the new folder's page rows.
    if reply.is_abandoned() {
        return;
    }
    // `match` picks the arm by the question's kind,
    // like a `switch` on a tag.
    match question {
        Question::Changed(Change::Everything) => walk_again(&root, tracks, loaded, device, reply),
        Question::Changed(Change::Paths(dirty)) => {
            // A root that is gone or became a file cannot be planned against.
            if !root.is_dir() {
                walk_again(&root, tracks, loaded, device, reply);
                return;
            }
            let disk: RealDisk = RealDisk::new(&root);
            let plan: Plan = plan_changes(&tracks, &root, &dirty, &disk);
            // Only a touched loaded file needs a look.
            let loaded_touched: Option<PathBuf> = match loaded {
                Some(path) if plan.touched.contains(&path) => Some(path),
                _ => None,
            };
            let mut drive: DriveNow = drive_now(loaded_touched);
            drive.failed_before = still_failing(&root, &reported);
            let list: Option<PreparedList> = PreparedList::edited(&tracks, &root, &plan);
            // As after a walk, a plan made as the drive left is not applied.
            if crate::folder_presence::is_gone(&root, device) {
                reply.send(Answer::Gone);
                return;
            }
            reply.send(Answer::Planned {
                tracks,
                dirty,
                plan,
                list,
                observed: disk.observed(),
                drive,
            });
        }
        Question::PlainOpen {
            settled,
        } => {
            let mut listening: Listener<'_> = listener(&root, reply, Some(cache));
            // `Ok` carries whether it is a folder, `Err` why that cannot be told. `&` lends the path.
            let kind: std::io::Result<bool> = monochromatic_drive_answer::is_folder(&root);
            // A named audio file that is missing is still handed to the player, which says why it cannot play it.
            // Any other silent path is read as a folder that gave no answer, so no track is made of the folder's name.
            let was_folder: bool = match kind {
                Ok(is_folder) => is_folder,
                Err(_) => !crate::playback::is_audio_file(&root),
            };
            let found: Vec<PathBuf> = if was_folder {
                cache.begin_listing();
                scan_streaming(&root, crate::scan_stream::STREAM_BATCH, &mut listening)
            } else {
                crate::playback::expand_paths(vec![root.clone()])
            };
            // What the walk could not read is put in the controller's terms here, so the controller walks no list.
            let gaps: Gaps = Gaps::of(&root, &listening.unanswered, &listening.denied);
            // `was_folder.then_some(..)` gives the folder for a walked folder and nothing for a single file.
            let list: PreparedList =
                PreparedList::prepare(found, was_folder.then_some(root.as_path()));
            reply.send(Answer::Opened {
                list,
                observed: listening.observed,
                gaps,
                was_folder,
            });
            // The private cache may wait for the keyring, so the list is answered first.
            if was_folder && !reply.is_abandoned() {
                cache.finish_listing();
            }
            // `send` fails only when nobody listens any more.
            let _ = settled.send(());
            reply.wake.unpark();
        }
    }
}

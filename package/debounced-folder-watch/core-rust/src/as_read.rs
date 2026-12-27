//! Watching a folder that its program reads itself
//!
//! What:
//!     `KnownFolders` is what a program's own walk tells each folder it is about to list,
//!     and `Watched` is what the registration thread keeps of them.
//! Why:
//!     a recursive inotify registration reads every folder of the tree,
//!     and the change made meanwhile can only be caught by reading everything once more.
//!     A program that reads the tree anyway has each folder watched before it lists it:
//!     nothing is read twice,
//!     and a change made after a listing is told.
//!     FSEvents and `ReadDirectoryChangesW` register a whole tree at once,
//!     so there the walk only waits for that one registration.

/// The watcher this file adds `watch_as_read` to.
use crate::watch::FolderWatcher;
/// The raw watcher's mode and the trait with `watch` and `unwatch`.
use notify_debouncer_mini::notify::{
    Event,
    EventKind,
    RecommendedWatcher,
    RecursiveMode,
    Watcher,
    event::{
        CreateKind,
        ModifyKind,
        RemoveKind,
        RenameMode,
    },
};
/// The sorted set of watched folders,
/// so that everything below one folder stands together.
use std::collections::BTreeSet;
/// Path types for the folders.
use std::path::{
    Path,
    PathBuf,
};
/// The shared pointer,
/// the flag and the channels.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};

/// Whether this system watches one folder at a time:
/// inotify does,
/// the others take a whole tree in one request.
pub(crate) const ONE_FOLDER_AT_A_TIME: bool = cfg!(any(target_os = "linux", target_os = "android"));

/// What:
///     `enum AppearedFolders` has two variants and picks what a folder that appears after the walk gets watched with.
///     Its sibling ways a `watch_as_read` call can treat such a folder are:
///     `WithEverythingBelow` watches its whole tree,
///     and `OnlyWhenNamed` watches no folder that merely appears.
/// Why:
///     The music player lists a whole library and wants every new album folder watched with its songs,
///     while the picker server follows single source folders and must not watch a `git clone` in the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppearedFolders = 'withEverythingBelow' | 'onlyWhenNamed';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum AppearedFolders {
    /// A folder that appears later is watched with all below it.
    WithEverythingBelow,
    /// A folder that appears later is watched only when the program names it in `about_to_list`.
    OnlyWhenNamed,
}

/// What:
///      `enum WatchRequest { .. }`.
///  The things the registration thread is asked to do.
/// Why:
///       The caller only sends a request,
/// so it never waits for a registration.
pub(crate) enum WatchRequest {
    /// Watch this folder as its program reads it,
    /// after unwatching the previous one.
    WatchAsRead {
        /// Which request of the kind this is.
        opening: u64,
        /// The new folder.
        root: PathBuf,
        /// What a folder that appears after the walk gets watched with.
        appeared: AppearedFolders,
        /// Set when this watch or any watch below its root was refused.
        refused: Arc<AtomicBool>,
    },
    /// A folder is about to be listed.
    AboutToList {
        /// The `WatchAsRead` whose walk asks.
        opening: u64,
        /// The folder.
        folder: PathBuf,
        /// Told once the folder is watched;
        /// the answer says whether the watch stands.
        done: mpsc::Sender<bool>,
    },
    /// An event named a path that may be a new folder.
    Appeared(
        /// The path.
        PathBuf,
    ),
    /// An event said a folder left its place.
    Left(
        /// The path it had.
        PathBuf,
    ),
    /// Take the watch away,
    /// for a drive that is leaving.
    Unwatch,
    /// Watch this root recursively,
    /// after unwatching the previous one.
    Watch(
        /// The new folder to watch.
        PathBuf,
    ),
    /// Stop the thread.
    Stop,
}

/// The watcher's side of a folder that its program reads.
impl FolderWatcher {
    /// Watch `root` and what lies below it as the program itself reads it:
    /// the program calls `KnownFolders::about_to_list` before it lists each folder,
    /// and no catch-up report of everything is made.
    /// A folder the program never tells is not watched where folders are watched one by one.
    /// A folder that appears later is watched with all below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchAsRead(root: string): KnownFolders
    /// ```
    pub fn watch_as_read(
        &mut self,
        root: &Path,
    ) -> KnownFolders {
        return self.watch_as_read_for_appeared(root, AppearedFolders::WithEverythingBelow);
    }

    /// Watch `root` and only the folders the program names in `KnownFolders::about_to_list`,
    /// as a program that reads its own list of folders does.
    /// A folder that appears later is not watched by itself until the program names it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchAsReadOnlyNamedFolders(root: string): KnownFolders
    /// ```
    pub fn watch_as_read_only_named_folders(
        &mut self,
        root: &Path,
    ) -> KnownFolders {
        return self.watch_as_read_for_appeared(root, AppearedFolders::OnlyWhenNamed);
    }

    /// Watch `root` as the program reads it,
    /// with `appeared` deciding what a folder that appears after the walk gets watched with.
    fn watch_as_read_for_appeared(
        &mut self,
        root: &Path,
        appeared: AppearedFolders,
    ) -> KnownFolders {
        self.openings += 1;
        // `Arc::default()` is a shared flag that is not set.
        let refused: Arc<AtomicBool> = Arc::default();
        let _sent = self.requests.send(WatchRequest::WatchAsRead {
            opening: self.openings,
            root: root.to_path_buf(),
            appeared,
            refused: Arc::clone(&refused),
        });
        return KnownFolders {
            requests: self.requests.clone(),
            opening: self.openings,
            root_watched: Arc::new(Mutex::new(None)),
            refused,
        };
    }
}

/// What a program's walk tells the watcher of one `watch_as_read`.
/// It may be copied to several threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KnownFolders { aboutToList(folder: string): void }
/// ```
#[derive(Clone)]
pub struct KnownFolders {
    /// Requests to the registration thread.
    pub(crate) requests: mpsc::Sender<WatchRequest>,
    /// Which `watch_as_read` this belongs to;
    /// a later watch makes it say nothing.
    pub(crate) opening: u64,
    /// The answer whether the one root watch stands,
    /// kept after the first question on macOS and Windows.
    pub(crate) root_watched: Arc<Mutex<Option<bool>>>,
    /// Set when this watch or a watch below its root was refused.
    pub(crate) refused: Arc<AtomicBool>,
}

/// The walk's side.
impl KnownFolders {
    /// Watch `folder` before it is listed;
    /// returns once the watch stands.
    /// A folder below a tree the watcher registered in one request is watched already.
    /// Call it after the folder answered,
    /// so that a silent folder never holds up the registration thread.
    /// Answers whether the folder is watched;
    /// false when the system refused the watch or the watcher is gone.
    pub fn about_to_list(
        &self,
        folder: &Path,
    ) -> bool {
        if !ONE_FOLDER_AT_A_TIME {
            let mut answer = self
                .root_watched
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(kept) = *answer {
                return kept;
            }
            // `mpsc::channel` makes a sender and a receiver; the thread answers whether the root watch stands.
            let (done_in, done) = mpsc::channel::<bool>();
            let _sent = self.requests.send(WatchRequest::AboutToList {
                opening: self.opening,
                folder: folder.to_path_buf(),
                done: done_in,
            });
            // `recv` fails only when the watcher is gone, and then no folder is watched.
            let watched = done.recv().unwrap_or(false);
            *answer = Some(watched);
            return watched;
        }
        // `mpsc::channel` makes a sender and a receiver; the thread answers whether the folder's watch stands.
        let (done_in, done) = mpsc::channel::<bool>();
        let _sent = self.requests.send(WatchRequest::AboutToList {
            opening: self.opening,
            folder: folder.to_path_buf(),
            done: done_in,
        });
        // `recv` fails only when the watcher is gone, and then the folder is not watched.
        let Ok(watched) = done.recv() else {
            return false;
        };
        return watched;
    }

    /// Whether this watch or a watch below its root was refused.
    pub fn was_refused(&self) -> bool {
        return self.refused.load(Ordering::Acquire);
    }
}

/// The folders watched for one `watch_as_read`.
pub(crate) struct Watched {
    /// Which `watch_as_read`.
    pub(crate) opening: u64,
    /// The folder that was opened.
    pub(crate) root: PathBuf,
    /// Folders watched one by one.
    folders: BTreeSet<PathBuf>,
    /// Folders that appeared later,
    /// each watched with all below it.
    trees: BTreeSet<PathBuf>,
    /// What a folder that appears after the walk gets watched with.
    appeared: AppearedFolders,
    /// Whether a refused watch was logged,
    /// so a full table of watches is told once.
    logged_refusal: bool,
    /// Set when a watch of this walk was refused.
    refused: Arc<AtomicBool>,
    /// Whether the root's own watch was accepted;
    /// a refused root watches nothing.
    root_watched: bool,
}

/// The registration thread's side.
impl Watched {
    /// Nothing watched below `root` yet.
    pub(crate) fn new(
        opening: u64,
        root: PathBuf,
        appeared: AppearedFolders,
        refused: Arc<AtomicBool>,
        root_watched: bool,
    ) -> Watched {
        return Watched {
            opening,
            root,
            folders: BTreeSet::new(),
            trees: BTreeSet::new(),
            appeared,
            logged_refusal: false,
            refused,
            root_watched,
        };
    }

    /// Whether `folder` is watched already,
    /// itself or as part of a tree.
    fn covers(
        &self,
        folder: &Path,
    ) -> bool {
        // `.ancestors()` gives the path and every folder above it.
        for above in folder.ancestors() {
            if self.trees.contains(above) {
                return true;
            }
        }
        // Windows (`ReadDirectoryChangesW`) and the Mac (FSEvents) take the whole tree in one registration,
        // so the root's watch covers every folder below it while its registration stands.
        if !ONE_FOLDER_AT_A_TIME && self.root_watched && folder.starts_with(&self.root) {
            return true;
        }
        if folder == self.root {
            return self.root_watched;
        }
        return self.folders.contains(folder);
    }

    /// Watch one folder that is about to be listed;
    /// answers whether it is watched.
    pub(crate) fn folder_is_read(
        &mut self,
        watcher: &mut RecommendedWatcher,
        folder: PathBuf,
    ) -> bool {
        if !ONE_FOLDER_AT_A_TIME {
            return self.root_watched;
        }
        if self.covers(&folder) {
            return true;
        }
        match watcher.watch(&folder, RecursiveMode::NonRecursive) {
            Ok(()) => {
                self.folders.insert(folder);
                return true;
            }
            Err(error) => {
                self.refused.store(true, Ordering::Release);
                if !self.logged_refusal {
                    tracing::warn!(folder = %folder.display(), error = %error, "watch failed; changes in this folder and others may not be told");
                    self.logged_refusal = true;
                }
                return false;
            }
        }
    }

    /// A folder appeared after the walk:
    /// watch it with all below it when this watch wants appeared folders watched,
    /// or leave it unwatched when the program must name each folder it reads.
    /// Answers whether a watch was made.
    pub(crate) fn folder_appeared(
        &mut self,
        watcher: &mut RecommendedWatcher,
        path: PathBuf,
    ) -> bool {
        // What:     `matches!` asks which variant `self.appeared` holds; `OnlyWhenNamed` leaves with no watch.
        // Why:      A folder made in the home folder, such as a `git clone`, must add no watch when only named folders are followed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.appeared === 'onlyWhenNamed') return false;
        // ```
        if matches!(self.appeared, AppearedFolders::OnlyWhenNamed) {
            return false;
        }
        // `symlink_metadata` does not follow a link, as the walk does not.
        if self.covers(&path) {
            return false;
        }
        // `let .. else` leaves when the path cannot be asked about.
        let Ok(found) = std::fs::symlink_metadata(&path) else {
            return false;
        };
        if !found.is_dir() {
            return false;
        }
        if let Err(error) = watcher.watch(&path, RecursiveMode::Recursive) {
            self.refused.store(true, Ordering::Release);
            tracing::warn!(folder = %path.display(), error = %error, "watch failed");
            return false;
        }
        self.trees.insert(path);
        return true;
    }

    /// A folder left its place:
    /// take its watches away,
    /// so that nothing is told under the old path.
    pub(crate) fn folder_left(
        &mut self,
        watcher: &mut RecommendedWatcher,
        path: &Path,
    ) {
        for set in [&mut self.folders, &mut self.trees] {
            let mut left: Vec<PathBuf> = Vec::new();
            // `.range(..)` starts at `path`; all below it follow without a gap.
            for below in set.range(path.to_path_buf()..) {
                if !below.starts_with(path) {
                    break;
                }
                left.push(below.clone());
            }
            for folder in left {
                // A deleted folder's watch is gone already, so the refusal says nothing.
                let _unwatched = watcher.unwatch(&folder);
                set.remove(&folder);
            }
        }
    }

    /// Take every watch away,
    /// the root's too.
    pub(crate) fn unwatch_all(
        self,
        watcher: &mut RecommendedWatcher,
    ) {
        for folder in self.folders.iter().chain(self.trees.iter()) {
            let _unwatched = watcher.unwatch(folder);
        }
        let _unwatched = watcher.unwatch(&self.root);
    }
}

/// What one event means for the watched folders:
/// which paths may be new folders and which left their place.
/// `told` holds the paths that are not ignored.
pub(crate) fn follow_folders(
    event: &Event,
    told: &[PathBuf],
    requests: &mpsc::Sender<WatchRequest>,
) {
    // `match` picks by the event's kind; `..` and `_` take no notice of the rest.
    let left: bool = matches!(
        event.kind,
        EventKind::Remove(RemoveKind::Folder)
            | EventKind::Modify(ModifyKind::Name(RenameMode::From))
    );
    let came: bool = matches!(
        event.kind,
        EventKind::Create(CreateKind::Folder)
            | EventKind::Modify(ModifyKind::Name(RenameMode::To))
            // A folder that may be read now was passed over by the walk.
            | EventKind::Modify(ModifyKind::Metadata(_))
    );
    if !left && !came {
        return;
    }
    for path in &event.paths {
        if !told.contains(path) {
            continue;
        }
        let request: WatchRequest = if left {
            WatchRequest::Left(path.clone())
        } else {
            WatchRequest::Appeared(path.clone())
        };
        let _sent = requests.send(request);
    }
}

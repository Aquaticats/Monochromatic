//! Who a walk asks for its folders,
//! and how

/// Import what the asking threads share,
/// from `folders_read_ahead.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shared } from './folders_read_ahead.ts';
/// ```
use super::Shared;
/// Import the answers a walk can get,
/// from `folders_read_ahead.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Waited } from './folders_read_ahead.ts';
/// ```
use super::Waited;
/// Import the count of what is open on the drive,
/// from this crate's `files_on_the_drive.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenOnTheDrive } from './files_on_the_drive.ts';
/// ```
use crate::files_on_the_drive::OpenOnTheDrive;
/// Import the answer of one folder.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     a question is answered with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderRead } from './folder_listing';
/// ```
use crate::folder_listing::FolderRead;
/// Import the sign that what is heard goes first.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     a walk gives way to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeardFirst } from './what_is_heard_goes_first';
/// ```
use crate::what_is_heard_goes_first::HeardFirst;
/// Import what a walk tells the folder watcher.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     each folder is watched before it is listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFolders } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::KnownFolders;
/// Import the borrowed path.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     a folder is named by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::Path;
/// Import the shared,
/// counted pointer.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     the drive is asked from threads that may outlive the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::sync::Arc;
/// Import the flag that needs no lock.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     the controller says that a folder was closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { closed: boolean }
/// ```
use std::sync::atomic::AtomicBool;
/// Import the length of a time.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     a silent question stops counting after one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds.
/// ```
use std::time::Duration;
/// Import the moment on a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// How often a walk that waits looks whether its drive stays.
const LOOK_WHETHER_HELD: Duration = Duration::from_millis(20);

/// Something that can be asked what a folder holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AsksFolders { ask(folder: string, opened: string): FolderRead }
/// ```
pub(crate) trait AsksFolders: Send + Sync + 'static {
    /// What `folder` holds;
    /// `opened` is the folder the person opened.
    fn ask(
        &self,
        folder: &Path,
        opened: &Path,
    ) -> FolderRead;
}

/// The real drive:
/// every question is a listing of the file system.
pub(crate) struct TheDrive {
    /// Who is told of each folder listed.
    pub(crate) known: Option<KnownFolders>,
}

/// The real drive answers with `read_folder_listing`.
impl AsksFolders for TheDrive {
    /// List the folder.
    fn ask(
        &self,
        folder: &Path,
        opened: &Path,
    ) -> FolderRead {
        // `.as_ref()` lends what the `Option` holds.
        return crate::folder_listing::read_folder_listing_telling(
            folder,
            opened,
            self.known.as_ref(),
        );
    }
}

/// How one walk asks for its folders.
pub(crate) struct HowFoldersAreAsked {
    /// Who answers.
    /// `Arc<dyn AsksFolders>` is a shared pointer to any value that can be asked.
    pub(crate) drive: Arc<dyn AsksFolders>,
    /// Set when the folder was closed:
    /// nothing more is asked and the walk ends.
    pub(crate) abandoned: Arc<AtomicBool>,
    /// Raised while what is to be heard is being read:
    /// nothing new is asked meanwhile.
    pub(crate) heard: Arc<HeardFirst>,
    /// A question older than this no longer counts among those in flight.
    pub(crate) silent_after: Duration,
}

/// A walk that says nothing else asks the real drive and is never closed.
impl Default for HowFoldersAreAsked {
    /// The real drive.
    fn default() -> HowFoldersAreAsked {
        // `Arc::new` moves a value behind a shared pointer; `AtomicBool::new(false)` is a flag not set.
        return HowFoldersAreAsked {
            drive: Arc::new(TheDrive {
                known: None,
            }),
            abandoned: Arc::new(AtomicBool::new(false)),
            heard: HeardFirst::shared(),
            silent_after: crate::measure::STALLED_AFTER,
        };
    }
}

/// How a walk of a watched folder asks.
impl HowFoldersAreAsked {
    /// The real drive,
    /// telling `known` of each folder.
    pub(crate) fn telling(known: Option<KnownFolders>) -> HowFoldersAreAsked {
        // `..Default::default()` fills the other fields as `default` does.
        return HowFoldersAreAsked {
            drive: Arc::new(TheDrive {
                known,
            }),
            ..Default::default()
        };
    }
}

/// Ask on the walk's own thread,
/// waiting while the drive of the walk is leaving.
/// `Closed` once the walk is over,
/// `SongsDue` when the songs the walk holds are due while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOnceItMay(shared: Shared, folder: string, heldDueAt?: number): Promise<Waited>
/// ```
pub(super) fn ask_once_it_may(
    shared: &Shared,
    folder: &Path,
    held_due_at: Option<Instant>,
) -> Waited {
    loop {
        // What: `if let Some(_open)` holds the count until the block ends.
        if let Some(_open) = OpenOnTheDrive::unless_held_still(&shared.opened) {
            return Waited::Answered(shared.how.drive.ask(folder, &shared.opened));
        }
        if shared.is_over(&shared.lock()) {
            return Waited::Closed;
        }
        // What: `if let Some(at) = .. && ..` asks whether there is a time and it has come.
        if let Some(at) = held_due_at
            && Instant::now() >= at
        {
            return Waited::SongsDue;
        }
        std::thread::sleep(LOOK_WHETHER_HELD);
    }
}

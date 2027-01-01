//! What:
//!     The folder watcher that turns a change on the disk into a hint for the runtime loop.
//! Why:
//!     A notice names a place where a program may have come or gone,
//!     and only that place is looked at.
//!     A folder on a drive that is not there keeps its rules,
//!     and is watched again when the drive returns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class FolderWatcher { constructor(folders: WatchedFolder[], sender: Sender) }
//! ```

/// What:
///     `notify::event::{ ModifyKind, RenameMode }` tell a new name from other changes.
/// Why:
///     A folder that is moved here arrives with its new name,
///     and nothing is reported about the files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `eventType` of the callback of `watch`: 'rename' or 'change'.
/// ```
use notify::event::{
    ModifyKind,
    RenameMode,
};
/// What:
///     `notify` is the most used file watching library for Rust,
///     and on Windows it stands on `ReadDirectoryChangesW`.
///     `WatchPathConfig` holds the settings of one watched folder,
///     with a number of our own that comes back with each notice.
/// Why:
///     An error names no path,
///     and the number then says which folder is not watched any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watch } from 'node:fs';
/// ```
use notify::{
    Event,
    EventKind,
    RecommendedWatcher,
    RecursiveMode,
    WatchPathConfig,
    Watcher,
    recommended_watcher,
};
/// What:
///     `std::os::windows::fs::FileTypeExt` adds the question whether something is a link to a folder.
/// Why:
///     Only Windows tells links to folders from links to files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node asks the link and then its target.
/// ```
use std::os::windows::fs::FileTypeExt;
/// What:
///     `std::path::Path` is a borrowed path.
/// Why:
///     The library takes folders in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; paths have no type of their own.
/// ```
use std::path::Path;
/// What:
///     `std::sync::mpsc::Sender` hands notices to the runtime's single event queue.
/// Why:
///     The watcher calls back on a thread of its own and never touches the state of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `port.postMessage` of a worker.
/// ```
use std::sync::mpsc::Sender;

/// What:
///     `crate::folder_checks::notice_matters` says whether a change can concern a program.
/// Why:
///     Nearly all changes do not,
///     and those end here without waking the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noticeMatters } from '../folder_checks.ts';
/// ```
use crate::folder_checks::notice_matters;
/// What:
///     `crate::paths::{ WatchedFolder, openable_folder }` are a folder to watch
///     and the text that opens it.
/// Why:
///     Some folders are watched without what lies below them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchedFolder, openableFolder } from '../paths.ts';
/// ```
use crate::paths::{
    WatchedFolder,
    openable_folder,
};
/// What:
///     `RuntimeEvent` is the runtime loop's single event type.
/// Why:
///     A watcher notice wakes the same loop that handles clients and folder checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RuntimeEvent } from './runtime.ts';
/// ```
use crate::win::runtime::RuntimeEvent;
/// What:
///     `wfwc_rule_core::WindowsPath` is a path that compares without regard to letter case.
/// Why:
///     Notices and the watched folders are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_windows_access::folder_identity_windows::{ FolderIdentity, folder_identity }` tell one folder
///     from another at the same path.
/// Why:
///     A watch belongs to the folder and not to its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderIdentity, folderIdentity } from 'wfwc_windows_access/folder_identity_windows';
/// ```
use wfwc_windows_access::folder_identity_windows::{
    FolderIdentity,
    folder_identity,
};

/// What:
///     `FolderWatcher` watches the folders that the decisions need.
/// Why:
///     It is replaced when a decision changes them,
///     and dropping the old one ends its watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class FolderWatcher {
///   #watcher: FSWatcher; #folders: WatchedFolder[]; #active: boolean[]; #identities: (FolderIdentity | undefined)[];
/// }
/// ```
pub struct FolderWatcher {
    /// The watcher of the library,
    /// which works for as long as this value lives.
    watcher: RecommendedWatcher,
    /// The folders to watch.
    folders: Vec<WatchedFolder>,
    /// Whether each of these folders is watched now.
    /// One on a missing drive is not.
    active: Vec<bool>,
    /// Which folder was at each path when its watch began.
    identities: Vec<Option<FolderIdentity>>,
}

/// What:
///     `runtime_events_for` turns one report of the watcher into hints for the runtime.
///     `folders` are the watched folders,
///     and the number in the report is a position in them.
/// Why:
///     A watch that ended is started again,
///     and a changed place is looked at.
///     Nothing is done when Windows lost notices:
///     nobody knows what they said,
///     and the next full check finds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeEventsFor(report: Event | Error, folders: WatchedFolder[]): RuntimeEvent[]
/// ```
fn runtime_events_for(
    report: notify::Result<Event>,
    folders: &[WatchedFolder],
) -> Vec<RuntimeEvent> {
    // The folder with this number, or every folder when the report has none.
    let concerned = |number: Option<u64>| -> Vec<WindowsPath> {
        let position: Option<usize> = number.and_then(|value| return usize::try_from(value).ok());
        return match position.and_then(|index| return folders.get(index)) {
            Some(folder) => vec![folder.path.clone()],
            None => folders
                .iter()
                .map(|folder| return folder.path.clone())
                .collect(),
        };
    };
    let event: Event = match report {
        Ok(event) => event,
        // The library ends a watch when it reports an error.
        Err(error) => {
            return vec![RuntimeEvent::FolderWatchEnded {
                folders: concerned(error.user_data()),
            }];
        }
    };
    let adds_something: bool = matches!(
        event.kind,
        EventKind::Any
            | EventKind::Create(_)
            | EventKind::Modify(ModifyKind::Name(
                RenameMode::Any | RenameMode::To | RenameMode::Both
            ))
    );
    let mut hints: Vec<RuntimeEvent> = Vec::new();
    for path in &event.paths {
        let text: String = path.to_string_lossy().into_owned();
        let place: WindowsPath = WindowsPath::new(text.as_str());
        let is_a_watched_folder: bool = folders.iter().any(|folder| return folder.path == place);
        // This is how the library says that the watched folder itself is gone.
        if is_a_watched_folder && matches!(event.kind, EventKind::Remove(_)) {
            hints.push(RuntimeEvent::FolderWatchEnded {
                folders: vec![place],
            });
            continue;
        }
        let matters: bool = notice_matters(
            text.as_str(),
            adds_something,
            || return path.is_dir(),
            || {
                // `symlink_metadata` describes the link itself, and a junction counts as one here.
                return path
                    .symlink_metadata()
                    .is_ok_and(|own| return own.file_type().is_symlink_dir());
            },
        );
        if matters {
            hints.push(RuntimeEvent::FolderNotice {
                path: text,
            });
        }
    }
    return hints;
}

/// What:
///     `create_folder_watcher` starts watching every folder that is there.
/// Why:
///     A folder is searched once when it is decided on,
///     and then only its changes are looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createFolderWatcher(folders: WatchedFolder[], sender: Sender): FolderWatcher
/// ```
pub fn create_folder_watcher(
    folders: Vec<WatchedFolder>,
    sender: Sender<RuntimeEvent>,
) -> Result<FolderWatcher, String> {
    let known_folders: Vec<WatchedFolder> = folders.clone();
    // `move` gives the callback its own list and sender, because it runs on another thread.
    let callback = move |report: notify::Result<Event>| {
        for hint in runtime_events_for(report, known_folders.as_slice()) {
            // Sending fails only while the service ends, and then nobody needs the hint.
            if sender.send(hint).is_err() {
                return;
            }
        }
    };
    let watcher: RecommendedWatcher = recommended_watcher(callback)
        .map_err(|error| return format!("cannot start the folder watcher: {error}"))?;
    let active: Vec<bool> = vec![false; folders.len()];
    let identities: Vec<Option<FolderIdentity>> = vec![None; folders.len()];
    let mut created: FolderWatcher = FolderWatcher {
        watcher,
        folders,
        active,
        identities,
    };
    created.watch_missing();
    return Ok(created);
}

/// Keeping the watches alive.
impl FolderWatcher {
    /// What:
    ///     `folders` lends the list this watcher was made from.
    /// Why:
    ///     The runtime makes a new watcher only when the decisions need another list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get folders(): readonly WatchedFolder[]
    /// ```
    pub fn folders(&self) -> &[WatchedFolder] {
        return self.folders.as_slice();
    }

    /// What:
    ///     `has_missing` says whether a folder is not watched now.
    /// Why:
    ///     The service then wakes up now and then to try again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasMissing(): boolean
    /// ```
    pub fn has_missing(&self) -> bool {
        return self.active.contains(&false);
    }

    /// What:
    ///     `watch_ended` remembers that these folders are not watched any more.
    /// Why:
    ///     A drive was removed or the folder was deleted,
    ///     and it may come back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchEnded(ended: WindowsPath[]): void
    /// ```
    pub fn watch_ended(
        &mut self,
        ended: &[WindowsPath],
    ) {
        for (index, folder) in self.folders.iter().enumerate() {
            if ended.contains(&folder.path) {
                self.active[index] = false;
            }
        }
    }

    /// What:
    ///     `forget_replaced` finds folders where another one lies at the same path now,
    ///     and counts them as not watched.
    /// Why:
    ///     An installer can rename a folder and put a new one in its place.
    ///     The old watch stays with the renamed one,
    ///     and nothing would be reported from the new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetReplaced(): void
    /// ```
    pub fn forget_replaced(&mut self) {
        for (index, folder) in self.folders.iter().enumerate() {
            let text: String = openable_folder(&folder.path);
            if folder_identity(Path::new(text.as_str())) != self.identities[index] {
                self.active[index] = false;
            }
        }
    }

    /// What:
    ///     `watch_missing` tries to watch the folders that are not watched now.
    /// Why:
    ///     A drive can come back,
    ///     and a deleted folder can be made again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchMissing(): void
    /// ```
    pub fn watch_missing(&mut self) {
        for (index, folder) in self.folders.iter().enumerate() {
            if self.active[index] {
                continue;
            }
            let mode: RecursiveMode = if folder.with_subfolders {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            // A position in a list always fits into 64 bits.
            let number: u64 = u64::try_from(index).unwrap_or(u64::MAX);
            let settings: WatchPathConfig = WatchPathConfig::new(mode).with_user_data(number);
            let text: String = openable_folder(&folder.path);
            let path: &Path = Path::new(text.as_str());
            // Asked before the watch begins: a folder that is replaced in between is found out next time.
            self.identities[index] = folder_identity(path);
            self.active[index] = self.watcher.watch_with(path, settings).is_ok();
        }
    }
}

/// What:
///     `mod tests` declares the tests of the watcher,
///     which run on Windows.
/// Why:
///     What Windows reports about moved folders and lost drives is only known there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `watch.test.ts` beside this file.
/// ```
#[cfg(all(test, windows))]
#[path = "watch_tests.rs"]
mod tests;

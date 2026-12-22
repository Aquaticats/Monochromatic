//! What:
//!     The folder watcher that turns a change notice into a hint for the runtime loop.
//! Why:
//!     Notices are only hints:
//!     the runtime still scans the folder gently,
//!     and a missing drive only makes a watch fail quietly while its rules stay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class FolderWatcher { constructor(roots: string[], sender: Sender): void }
//! ```

/// What:
///     `notify::{ notify::RecommendedWatcher, RecursiveMode, Watcher }` provide the platform folder watch.
/// Why:
///     The service needs a cheap notice when a watched folder's contents change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Platform directory watcher.
/// ```
use notify::{
    RecommendedWatcher,
    RecursiveMode,
    Watcher,
    recommended_watcher,
};
/// What:
///     `std::sync::mpsc::Sender` hands notices to the runtime's single event queue.
/// Why:
///     The watcher callback runs on its own thread and never touches service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Channel sender for watcher notices.
/// ```
use std::sync::mpsc::Sender;

/// What:
///     `RuntimeEvent` is the runtime loop's single event type.
/// Why:
///     A watcher notice wakes the same loop that handles clients and folder checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RuntimeEvent } from './runtime';
/// ```
use crate::win::runtime::RuntimeEvent;

/// What:
///     `FolderWatcher` owns one active recursive watcher over the current watch roots.
/// Why:
///     Replacing it when rules change stops watching folders no rule needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class FolderWatcher { private watcher: RecommendedWatcher; roots: string[]; }
/// ```
pub struct FolderWatcher {
    /// The platform watcher kept alive for as long as these roots are watched.
    watcher: RecommendedWatcher,
    /// The roots this watcher attempted to watch.
    roots: Vec<String>,
}

/// What:
///     `FolderWatcher::new` starts a watcher on every existing root and sends path hints.
/// Why:
///     A rule's watch roots are scanned once and then only watched for changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createFolderWatcher(roots: string[], sender: Sender): FolderWatcher
/// ```
pub fn create_folder_watcher(
    roots: &[String],
    sender: Sender<RuntimeEvent>,
) -> Result<FolderWatcher, String> {
    let event_sender: Sender<RuntimeEvent> = sender;
    let callback = move |result: notify::Result<notify::Event>| {
        let event = match result {
            Ok(event) => event,
            Err(_) => return,
        };
        for path in event.paths {
            let text: String = path.to_string_lossy().into_owned();
            if event_sender
                .send(RuntimeEvent::FolderNotice {
                    path: text,
                })
                .is_err()
            {
                return;
            }
        }
    };
    let mut watcher: RecommendedWatcher = match recommended_watcher(callback) {
        Ok(watcher) => watcher,
        Err(error) => return Err(format!("cannot start the folder watcher: {error}")),
    };
    for root in roots {
        let path: &std::path::Path = std::path::Path::new(root.as_str());
        let _ = watcher.watch(path, RecursiveMode::Recursive);
    }
    return Ok(FolderWatcher {
        watcher,
        roots: roots.to_vec(),
    });
}

/// What:
///     `FolderWatcher::roots` returns the roots passed when it was created.
/// Why:
///     The runtime compares them with the roots current rules need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watcherRoots(watcher: FolderWatcher): string[]
/// ```
impl FolderWatcher {
    /// What:
    ///     `roots` borrows the watched root list for comparison with desired roots.
    /// Why:
    ///     The runtime rebuilds the watcher only when the rule set changes its roots.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function roots(roots: string[]): string[]
    /// ```
    pub fn roots(&self) -> &[String] {
        let _keep_watcher_alive: &RecommendedWatcher = &self.watcher;
        return &self.roots;
    }
}

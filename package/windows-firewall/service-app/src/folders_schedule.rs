//! What:
//!     Which watched folder to check next and which files could need a signature.
//! Why:
//!     The scheduling decisions live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Folder scheduling methods of ServiceCore.
//! ```

/// What:
///     `crate::core::ServiceCore` is the core state these methods read.
/// Why:
///     The scheduling methods live beside the core type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ FULL_FOLDER_CHECK_SECONDS, FolderCheckTime }` hold the five-minute gap and check times.
/// Why:
///     The next folder is chosen from the stored check times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_FOLDER_CHECK_SECONDS, FolderCheckTime } from './data';
/// ```
use crate::data::FULL_FOLDER_CHECK_SECONDS;
/// What:
///     `crate::folders::check_time_for` reads one root's stored check time.
/// Why:
///     The scheduler counts the gap from the last completed scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkTimeFor } from './folders';
/// ```
use crate::folders::{
    check_time_for,
    lowercase_name,
};
/// What:
///     `crate::paths::{ all_watch_roots, version_roots }` list watched roots and version roots.
/// Why:
///     Scheduling uses every watched root and program rules also watch version folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allWatchRoots, versionRoots } from './paths';
/// ```
use crate::paths::{
    all_watch_roots,
    version_roots,
};
/// What:
///     `wfwc_rule_core::{ Target, WindowsPath, follows_update }` are the rule targets and path matching.
/// Why:
///     Signature need is decided from program answers and update following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, WindowsPath, followsUpdate } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Target,
    WindowsPath,
    follows_update,
};

/// The scheduling methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `next_folder_to_check` returns one folder to scan now:
    ///     a queued notice first,
    ///     then the least recently checked root past its five-minute gap.
    /// Why:
    ///     Checks run one at a time and gently,
    ///     while a notice is looked at shortly after it arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextFolderToCheck(now: number): WindowsPath | undefined
    /// ```
    pub fn next_folder_to_check(
        &mut self,
        now_unix_seconds: i64,
    ) -> Option<WindowsPath> {
        if !self.notice_checks.is_empty() {
            return Some(self.notice_checks.remove(0));
        }
        let roots: Vec<WindowsPath> = all_watch_roots(self.data.rules.as_slice());
        let mut chosen: Option<WindowsPath> = None;
        let mut chosen_time: Option<i64> = None;
        for root in roots {
            let checked_at: Option<i64> =
                check_time_for(self.data.last_folder_checks.as_slice(), &root);
            let due: bool = match checked_at {
                None => true,
                Some(at) => now_unix_seconds.saturating_sub(at) >= FULL_FOLDER_CHECK_SECONDS,
            };
            if !due {
                continue;
            }
            let better: bool = match chosen_time {
                None => true,
                Some(time) => checked_at.unwrap_or(i64::MIN) < time,
            };
            if better {
                chosen = Some(root);
                chosen_time = Some(checked_at.unwrap_or(i64::MIN));
            }
        }
        return chosen;
    }
    /// What:
    ///     `signature_might_be_needed` says whether one scanned file could match a stored program answer by update.
    /// Why:
    ///     Signatures cost reading the whole file,
    ///     so only files that could depend on one are read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signatureMightBeNeeded(path: WindowsPath): boolean
    /// ```
    pub fn signature_might_be_needed(
        &self,
        candidate: &WindowsPath,
    ) -> bool {
        let file_name: Option<String> = lowercase_name(candidate.as_str());
        for rule in &self.data.rules {
            let Target::Program {
                path: stored_path,
                signer: Some(company),
                ..
            } = &rule.target
            else {
                continue;
            };
            if candidate == stored_path {
                return true;
            }
            let stored_name: String = match stored_path.file_name() {
                Some(name) => name.to_lowercase(),
                None => continue,
            };
            if file_name.as_deref() != Some(stored_name.as_str()) {
                continue;
            }
            if follows_update(
                stored_path,
                Some(company.as_str()),
                candidate,
                Some(company.as_str()),
            ) {
                return true;
            }
        }
        return false;
    }
    /// What:
    ///     `version_paths_under_root` lists the version roots a program rule watches.
    /// Why:
    ///     The driver arms a watcher for the place where a program's version folders appear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// versionPathsUnderRoot(root: WindowsPath): WindowsPath[]
    /// ```
    pub fn version_roots_for_path(path: &WindowsPath) -> Vec<WindowsPath> {
        return version_roots(path);
    }
}

//! What:
//!     The older folder checks and reasons that decide whether one watch becomes a new folder answer.
//! Why:
//!     Every limitation is checked on the actual older file fields so no folder loses its decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function oldWatchProblem(watch: OldWatch, duplicate: boolean): string | null
//! export function watchCanBeScanned(watch: OldWatch): boolean
//! ```

/// What:
///     `ALL_PROFILES_MASK, OLD_DEFAULT_EXTENSION, OldAction, OldDirection, OldWatch` hold the older watch list,
///     rule metadata and id readers.
/// Why:
///     Takeover reads older files directly without calling the older code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_PROFILES_MASK, OLD_DEFAULT_EXTENSION, OldAction, OldDirection, OldWatch } from 'crate::takeover_old';
/// ```
use crate::takeover_old::{
    ALL_PROFILES_MASK,
    OLD_DEFAULT_EXTENSION,
    OldAction,
    OldDirection,
    OldWatch,
};
/// What:
///     `Action` provide the answer,
///     target and Windows-rule values takeover plans with.
/// Why:
///     The new service state and desired rules use the shared rule model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Action;

/// What:
///     `FOLDER_OFF_REASON` says an older folder rule was switched off.
/// Why:
///     Taking it over would turn a disabled folder into active blocks.
pub const FOLDER_OFF_REASON: &str = "the folder rule is switched off";
/// What:
///     `FOLDER_EXCLUDES_REASON` says an older folder rule has exception globs.
/// Why:
///     The new folder answer has no exceptions and would change which programs are covered.
pub const FOLDER_EXCLUDES_REASON: &str = "the folder rule has exceptions";
/// What:
///     `FOLDER_DEPTH_REASON` says an older folder rule limits how deep it searches.
/// Why:
///     The new folder answer covers the whole folder tree.
pub const FOLDER_DEPTH_REASON: &str = "the folder rule has a depth limit";
/// What:
///     `FOLDER_FLAT_REASON` says an older folder rule covers only the top folder.
/// Why:
///     The new folder answer covers subfolders too.
pub const FOLDER_FLAT_REASON: &str = "the folder rule covers only the top folder";
/// What:
///     `FOLDER_EXT_REASON` says an older folder rule watches files other than .exe.
/// Why:
///     The new folder answer covers only .exe programs.
pub const FOLDER_EXT_REASON: &str = "the folder rule watches files other than .exe";
/// What:
///     `FOLDER_NETWORKS_REASON` says an older folder rule applies only to some networks.
/// Why:
///     The new folder answer applies on every network.
pub const FOLDER_NETWORKS_REASON: &str = "the folder rule applies only to some networks";
/// What:
///     `FOLDER_IN_ONLY_REASON` says an older folder rule covers only traffic coming in.
/// Why:
///     The new folder answer makes an outgoing decision too.
pub const FOLDER_IN_ONLY_REASON: &str = "the folder rule only covers traffic coming in";
/// What:
///     `FOLDER_NO_DIRECTIONS_REASON` says an older folder rule covers no direction.
/// Why:
///     Taking it over would add traffic coverage the older folder never had.
pub const FOLDER_NO_DIRECTIONS_REASON: &str = "the folder rule covers no direction";
/// What:
///     `FOLDER_DUPLICATE_REASON` says the same folder appears more than once in the older watch list.
/// Why:
///     Two folder decisions for one folder cannot become one answer without guessing.
pub const FOLDER_DUPLICATE_REASON: &str =
    "the folder appears more than once in the older watch list";
/// What:
///     `FOLDER_NO_ID_REASON` says an older folder rule has no usable id.
/// Why:
///     The new folder answer needs an id to name its rules.
pub const FOLDER_NO_ID_REASON: &str = "the folder rule has no id";

/// What:
///     `WatchAvailability` says whether one older folder became an answer or stays unchanged.
/// Why:
///     Coverage uses it to keep rules of unsupported folders with the folder's reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchAvailability = { ok: true; action: Action } | { ok: false; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WatchAvailability {
    /// The old folder became one new answer with the same action.
    Supported {
        /// The action the new folder answer stores.
        action: Action,
    },
    /// The old folder could not become one answer.
    Unsupported {
        /// Why the folder rules stay unchanged.
        reason: String,
    },
}

/// What:
///     `old_profiles_cover_all` says whether an old watch applied to every Windows network profile.
/// Why:
///     Only all-network folders can become a new folder answer without narrowing its scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldProfilesCoverAll(mask: number): boolean
/// ```
pub(crate) fn old_profiles_cover_all(mask: i64) -> bool {
    return mask == ALL_PROFILES_MASK || (mask & !7) == 0 && (mask & 7) == 7;
}

/// What:
///     `old_watch_problem` returns why one older folder cannot become a new folder answer,
///     if any.
/// Why:
///     Every condition is checked on the actual older file fields so no limitation is guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldWatchProblem(watch: OldWatch, duplicate: boolean): string | null
/// ```
pub fn old_watch_problem(
    watch: &OldWatch,
    duplicate: bool,
) -> Option<String> {
    if watch.id.trim().is_empty() {
        return Some(FOLDER_NO_ID_REASON.to_string());
    }
    if duplicate {
        return Some(FOLDER_DUPLICATE_REASON.to_string());
    }
    if !watch.enabled {
        return Some(FOLDER_OFF_REASON.to_string());
    }
    if !watch.exclude.is_empty() {
        return Some(FOLDER_EXCLUDES_REASON.to_string());
    }
    if watch.max_depth.is_some() {
        return Some(FOLDER_DEPTH_REASON.to_string());
    }
    if !watch.recursive {
        return Some(FOLDER_FLAT_REASON.to_string());
    }
    let exe_only: bool = watch.ext.len() == 1
        && watch.ext[0]
            .trim()
            .eq_ignore_ascii_case(OLD_DEFAULT_EXTENSION);
    if !exe_only {
        return Some(FOLDER_EXT_REASON.to_string());
    }
    if !old_profiles_cover_all(watch.profiles) {
        return Some(FOLDER_NETWORKS_REASON.to_string());
    }
    if watch.directions.is_empty() {
        return Some(FOLDER_NO_DIRECTIONS_REASON.to_string());
    }
    if !watch.directions.contains(&OldDirection::Out) {
        return Some(FOLDER_IN_ONLY_REASON.to_string());
    }
    return None;
}

/// What:
///     `watch_can_be_scanned` says whether an older folder has every property a new folder answer keeps.
/// Why:
///     Takeover scans only folders it will turn into answers,
///     without walking unsupported folders wastefully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchCanBeScanned(watch: OldWatch): boolean
/// ```
pub fn watch_can_be_scanned(watch: &OldWatch) -> bool {
    let exe_only: bool = watch.ext.len() == 1
        && watch.ext[0]
            .trim()
            .eq_ignore_ascii_case(OLD_DEFAULT_EXTENSION);
    return !watch.id.trim().is_empty()
        && watch.enabled
        && watch.exclude.is_empty()
        && watch.max_depth.is_none()
        && watch.recursive
        && exe_only
        && old_profiles_cover_all(watch.profiles)
        && !watch.directions.is_empty()
        && watch.directions.contains(&OldDirection::Out);
}

/// What:
///     `old_watch_action` maps the older allow or block word to the new action type.
/// Why:
///     A folder keeps the same action forever in its new answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldWatchAction(action: OldAction): Action
/// ```
pub fn old_watch_action(action: OldAction) -> Action {
    return match action {
        OldAction::Allow => Action::Allow,
        OldAction::Block => Action::Block,
    };
}

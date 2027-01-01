//! The complete planted guard-removal table in its captured order.
//!
//! What:
//!  `plantedControls` is the entry table followed by the commit table and the landing table.
//! Why:
//!  Evidence digests,
//!  campaign runs and results logs all index one combined table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.ts: plantedControls
//! ```

/// Import the shared control record owned by the combined list.
///
/// What:
///     `PlantedControl` owns one control's five text fields.
///     Its sibling borrowed `&'static PlantedControl` would require a static allocation for the joined list.
/// Why:
///     the combined function returns owned rows assembled from the three family functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlantedControl } from './native-planted-controls.ts';
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the commit-path control table.
///
/// What:
///     `planted_commit_controls` owns the eighteen replay,
///     capture,
///     shadow,
///     maintenance and push removals.
///     Its siblings are the entry and landing tables.
/// Why:
///     these rows follow the entry rows in the combined table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedCommitControls } from './native-planted-controls-commit.ts';
/// ```
use crate::planted_guards_commit_controls::planted_commit_controls;
/// Import the entry-point control table.
///
/// What:
///     `planted_entry_controls` owns the twelve entry and configuration guard removals.
///     Its siblings are the commit and landing tables,
///     which follow it in the combined list.
/// Why:
///     the combined table starts with these rows in their captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedEntryControls } from './native-planted-controls-entry.ts';
/// ```
use crate::planted_guards_entry_controls::planted_entry_controls;
/// Import the landing control table.
///
/// What:
///     `planted_landing_controls` owns the fifteen worktree-copy and post-commit removals.
///     Its siblings are the entry and commit tables.
/// Why:
///     these rows end the combined table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedLandingControls } from './native-planted-controls-landing.ts';
/// ```
use crate::planted_guards_landing_controls::planted_landing_controls;

/// All planted guard-removal controls in captured table order.
///
/// What:
///     `planted_controls() -> Vec<PlantedControl>` joins the entry,
///     commit and landing tables in that order.
///     Its sibling a constant slice cannot own rows returned by the three family functions.
/// Why:
///     the campaign runner indexes this one table and preserves its order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plantedControls: readonly PlantedControl[] = [
///   ...plantedEntryControls,
///   ...plantedCommitControls,
///   ...plantedLandingControls,
/// ];
/// ```
pub fn planted_controls() -> Vec<PlantedControl> {
    // What: `all` collects the three family tables in spread order.
    // Why:  The row index decides context file names, console order and results order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all: PlantedControl[] = [];
    // ```
    let mut all: Vec<PlantedControl> = Vec::new();
    // What: `extend` appends every entry control row first.
    // Why:  The captured spread places the entry table at the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...plantedEntryControls);
    // ```
    all.extend(planted_entry_controls());
    // What: `extend` appends every commit control row second.
    // Why:  The captured spread places the commit table after the entry rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...plantedCommitControls);
    // ```
    all.extend(planted_commit_controls());
    // What: `extend` appends every landing control row last.
    // Why:  The captured spread places the landing table at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(...plantedLandingControls);
    // ```
    all.extend(planted_landing_controls());
    // What: `return all` hands the assembled owned list to the caller.
    // Why:  The campaign iterates and indexes the complete table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return all;
    // ```
    return all;
}

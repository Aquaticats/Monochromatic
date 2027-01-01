//! What:
//!  The planner's mode for one candidate mode.
//! Why:
//!  The two enumerations name the same four Git modes,
//!  and the merge compares modes read from a tree listing with the planner's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const trackedMode = (mode) => mode === 'gitlink' ? 'submodule' : mode;
//! ```

use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::TrackedMode;

/// What:
///  The planner's mode for one candidate mode.
/// Why:
///  The two enumerations name the same four Git modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackedMode = (mode) => mode === 'gitlink' ? 'submodule' : mode;
/// ```
pub(super) fn tracked_mode(mode: CandidateMode) -> TrackedMode {
    match mode {
        CandidateMode::Regular => return TrackedMode::Regular,
        CandidateMode::Executable => return TrackedMode::Executable,
        CandidateMode::Symlink => return TrackedMode::Symlink,
        CandidateMode::Gitlink => return TrackedMode::Submodule,
    }
}

//! Fixtures that compare the in-process path reset with `git reset` on copies of one repository.
//!
//! A scene is a repository whose branch has moved on by one commit made through a second index file,
//! so the main index
//! still holds the old commit's entries with real stat data,
//! as it does when the commit service lands a commit.
//!
//!  The fixtures are split across siblings because this file is over the line
//!  limit,
//!  and a reader of one control reads only the part it uses:
//!  this one re-exports them,
//!  `index_reset_support_types.rs` holds what a control asks a scene to hold,
//!  `index_reset_support_git.rs` runs real Git and the `git reset` the controls
//!  compare with,
//!  `index_reset_support_scene.rs` builds the scene and its copy,
//!  `index_reset_support_index_reads.rs` reads the index a reset wrote,
//!  and `index_reset_support_landing.rs` runs the update as the landing does.
//!

/// What one control asks a scene to hold,
/// and the repository it becomes.
#[path = "index_reset_support_types.rs"]
pub(crate) mod scene_asked_for;

/// Real Git in the fixture,
/// and the `git reset --no-refresh` the controls compare against.
#[path = "index_reset_support_git.rs"]
pub(crate) mod git_starts;

/// The scene built from one plan,
/// and the copy of it a control compares over.
#[path = "index_reset_support_scene.rs"]
pub(crate) mod scene_and_copy;

/// The index file,
/// its entries and the stat data a control reads after a reset.
#[path = "index_reset_support_index_reads.rs"]
pub(crate) mod reads_after_a_reset;

/// The update run as the landing runs it,
/// and one commit holding a raw tree entry.
#[path = "index_reset_support_landing.rs"]
pub(crate) mod the_landings_reset;

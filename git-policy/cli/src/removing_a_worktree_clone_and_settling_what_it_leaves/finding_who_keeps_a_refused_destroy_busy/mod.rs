//! What:
//!  The search for who keeps a dataset busy that the pool refused to destroy,
//!  and the words a person reads about it.
//! Why:
//!  A mount that names no dataset,
//!  an overlay whose layer lies inside the worktree,
//!  keeps it busy,
//!  and only a read of every process and mount table finds it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_layers_an_overlay_mount_names.rs`:
//!   the folders an overlay's mount table row names.
//!
//! - `who_keeps_a_refused_destroy_busy.rs`:
//!   the search of every process and mount table for who keeps the dataset.
//!
//! - `the_words_about_who_keeps_a_dataset_busy.rs`:
//!   the lines a person reads about what that search found and did not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(theLinesAbout(whoKeepsItBusy(search)).join('\n'));
//! ```

/// The folders an overlay's mount row names as its layers.
mod the_layers_an_overlay_mount_names;

/// The search for who keeps a refused dataset busy.
pub mod who_keeps_a_refused_destroy_busy;

/// The lines a person reads about what that search found.
pub(crate) mod the_words_about_who_keeps_a_dataset_busy;

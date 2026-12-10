//! What:
//! Reads what a commit would save,
//! scans it,
//! and writes the corrected files into the private index.
//! Why:
//! A candidate is read once, judged, and corrected in one place,
//! so the folders of that one reading stand together.
//!
//! Child folders,
//! each using only child folders listed before it:
//!
//! - `putting_corrected_files_into_the_private_index/`
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // reading_what_a_commit_would_save/index.ts: one `export * from './child'` per child folder below.
//! ```

pub mod building_the_private_index_keeping_the_timing_figures_and_making_the_message;
pub mod putting_corrected_files_into_the_private_index;
pub mod reading_the_bytes_a_commit_would_save;
pub mod scanning_those_bytes_for_forbidden_strings;
pub mod the_facts_a_policy_asks_and_the_work_a_command_would_throw_away;
pub mod the_records_a_correction_install_hands_between_its_steps;

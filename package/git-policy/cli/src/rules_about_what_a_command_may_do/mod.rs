//! The rules that refuse a command,
//! add words to it,
//! or say where it may run,
//! including whether the repository's own path is a usable link right now,
//! and the shapes a layout already read from files is turned into for the wrapper's own callers.

pub mod checking_the_repository_link;
pub mod rules_about_what_a_commit_may_contain;
pub mod rules_about_where_a_command_may_run;
pub mod rules_that_add_flags_to_a_command;
pub mod turning_a_read_layout_into_the_shapes_callers_hold;

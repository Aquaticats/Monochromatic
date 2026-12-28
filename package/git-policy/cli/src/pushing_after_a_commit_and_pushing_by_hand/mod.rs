//! The push the wrapper makes after each commit,
//! the push you type,
//! and what happens when someone else pushed first,
//! with the note that tells the helper which repositories still owe after-commit work,
//! the Git directories a woken helper keeps,
//! the worktree each helper instance belongs to,
//! and the automatic push a landed commit still owes.

pub mod finding_which_worktree_each_commit_service_instance_belongs_to;
pub mod keeping_the_git_directories_the_service_was_woken_for;
pub mod pushing_what_the_commit_service_saved;
pub mod the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes;
pub mod the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names;
pub mod working_out_what_a_typed_push_would_send;

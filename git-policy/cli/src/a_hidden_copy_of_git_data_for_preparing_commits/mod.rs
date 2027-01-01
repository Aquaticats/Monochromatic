//! Prepares a commit in a hidden second Git folder,
//! re-applies prepared changes onto commits that landed meanwhile,
//! keeps the references that hold a commit reachable until it lands,
//! and keeps the record of the work a landed commit leaves the helper to finish later.

pub mod keeping_the_queue_of_work_a_landed_commit_leaves;
pub mod replaying_changes_onto_new_commits;
pub mod the_hidden_second_git_folder;
pub mod the_references_kept_for_unlanded_commits;

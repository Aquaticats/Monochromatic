//! Prepares a commit in a hidden second Git folder, re-applies prepared changes onto commits that landed meanwhile, and keeps the references that hold a commit reachable until it lands.

pub mod replaying_changes_onto_new_commits;
pub mod the_hidden_second_git_folder;

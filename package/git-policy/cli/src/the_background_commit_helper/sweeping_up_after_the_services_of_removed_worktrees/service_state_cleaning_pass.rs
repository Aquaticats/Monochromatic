//! Stub.
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders;
use std::time::{
    Duration,
    SystemTime,
};

pub(crate) struct PassLimits {
    pub(crate) folders_per_pass: usize,
    pub(crate) between_passes: Duration,
    pub(crate) between_rounds: Duration,
    pub(crate) unmapped_untouched_for: Duration,
}

#[derive(Debug, Default)]
pub(crate) struct Pass {
    pub(crate) was_due: bool,
    pub(crate) removed: Vec<String>,
    pub(crate) said: Vec<String>,
}

pub(crate) fn is_where_drives_are_mounted(_folder: &std::path::Path) -> bool {
    return false;
}

pub(crate) fn cleaning_pass(
    _folders: &UnitFolders<'_>,
    _own_instance: Option<&str>,
    _limits: &PassLimits,
    _now: SystemTime,
) -> Pass {
    return Pass::default();
}

#[cfg(test)]
#[path = "service_state_cleaning_pass_tests.rs"]
mod tests;

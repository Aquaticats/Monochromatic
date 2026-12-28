//! While a repository is shallow the service's upkeep starts no maintenance and says so once.

use super::*;
use super::super::service_work_maintenance::{
    maintenance,
    maintenance_while_shallow,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    git_context,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

#[test]
fn a_shallow_spell_is_said_once_and_a_later_one_again() {
    let common: PathBuf = fixture("upkeep-shallow-said-once");
    let said: AtomicBool = AtomicBool::new(false);
    assert_eq!(
        maintenance_while_shallow(common.as_path(), &said),
        (false, None)
    );
    std::fs::write(common.join("shallow"), "").expect("shallow");
    let (skip, line) = maintenance_while_shallow(common.as_path(), &said);
    assert!(skip);
    let words: String = line.expect("the first skip is said");
    assert!(words.contains("shallow"), "{words}");
    assert!(words.contains("git fetch --unshallow"), "{words}");
    assert_eq!(
        maintenance_while_shallow(common.as_path(), &said),
        (true, None)
    );
    std::fs::remove_file(common.join("shallow")).expect("whole again");
    assert_eq!(
        maintenance_while_shallow(common.as_path(), &said),
        (false, None)
    );
    std::fs::write(common.join("shallow"), "").expect("shallow again");
    assert!(
        maintenance_while_shallow(common.as_path(), &said)
            .1
            .is_some()
    );
    remove(common.as_path());
}

/// The handler itself:
/// a shallow repository is answered without maintenance,
/// a whole one is maintained.
#[test]
fn the_upkeep_of_a_shallow_repository_starts_no_maintenance() {
    let root: PathBuf = fixture("upkeep-shallow-handler");
    let context: GitContext = git_context();
    let run = |words: &[&str]| {
        return crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git(
            &context,
            &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest::new(
                root.as_path(),
                words,
            ),
        )
        .expect("git");
    };
    run(&["init", "--quiet", "--initial-branch=main"]);
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
        repository: root.clone(),
        git_dir: root.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: "0".repeat(crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1.hex_length()),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    assert_eq!(maintenance(&handlers, &item), Verdict::Done);
    std::fs::write(root.join(".git/shallow"), "").expect("shallow");
    assert_eq!(
        maintenance(&handlers, &item),
        Verdict::Skipped(String::from("the repository is shallow"))
    );
    remove(root.as_path());
}

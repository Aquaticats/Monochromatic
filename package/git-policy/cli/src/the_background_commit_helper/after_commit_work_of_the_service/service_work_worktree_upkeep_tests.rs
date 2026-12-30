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
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    COMMIT_TIMING_LOG,
    WORKTREE_ADD_TIMING_LOG,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::LOG_HISTORY_BYTES;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::ROTATE_AT_BYTES;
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

/// One day in milliseconds.
const ONE_DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// A main checkout with one saved copy two days old and one made now.
struct SavedCopies {
    /// The main checkout.
    root: PathBuf,
    /// The copy made two days ago.
    old: PathBuf,
    /// The copy made now.
    fresh: PathBuf,
}

/// Make a main checkout whose settings file holds `settings`,
/// with an old and a fresh saved copy.
fn a_checkout_with_saved_copies(
    name: &str,
    settings: &str,
) -> SavedCopies {
    let root: PathBuf = fixture(name);
    crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git(
        &git_context(),
        &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest::new(
            root.as_path(),
            &["init", "--quiet", "--initial-branch=main"],
        ),
    )
    .expect("git init");
    crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::a_fixture_configuration_only_this_account_may_write::write_a_fixture_configuration_only_this_account_may_write(
        root.join("monochromatic-git-policy-cli.config.jsonc").as_path(),
        settings,
    );
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            return i64::try_from(elapsed.as_millis()).unwrap_or(0);
        });
    let discarded: PathBuf = root.join(".git/monochromatic-git-policy-cli/discarded");
    let made_at = |millis: i64| -> PathBuf {
        let made: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds(millis)
            .chars()
            .take(19)
            .map(|each| return if each == ':' { '-' } else { each })
            .collect();
        let copy: PathBuf = discarded.join(made);
        std::fs::create_dir_all(copy.as_path()).expect("the folder of a saved copy");
        std::fs::write(copy.join("index.lock-inode-1"), b"lock").expect("a saved copy");
        return copy;
    };
    return SavedCopies {
        old: made_at(now - 2 * ONE_DAY_MS),
        fresh: made_at(now),
        root,
    };
}

/// Run the upkeep of a commit made in `worktree` of the main checkout `root`.
fn run_the_upkeep_of(
    root: &std::path::Path,
    worktree: PathBuf,
) {
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
        repository: worktree,
        git_dir: root.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: "0".repeat(crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1.hex_length()),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    let _verdict: Verdict = maintenance(&handlers, &item);
}

/// The old copy goes by the age the settings file gives,
/// the fresh one stays,
/// and the audit log names what went.
#[test]
fn the_upkeep_prunes_old_discarded_copies_with_the_repository_limits() {
    let made: SavedCopies = a_checkout_with_saved_copies(
        "upkeep-discarded-copies",
        "{ \"discardedCopies\": { \"maxAgeDays\": 1 } }\n",
    );
    run_the_upkeep_of(made.root.as_path(), made.root.clone());
    assert!(!made.old.exists(), "the old discarded copy is removed");
    assert!(made.fresh.exists(), "the fresh discarded copy stays");
    let lines: Vec<serde_json::Value> =
        crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::audit_records(
            made.root.join(".git").as_path(),
        );
    assert!(
        lines.iter().any(|line| {
            return line["outcome"] == "pruned"
                && line["path"] == made.old.to_string_lossy().as_ref();
        }),
        "the removal audit line names the old copy: {lines:?}"
    );
    remove(made.root.as_path());
}

/// A settings file with a mistake in it may say that copies are kept for longer,
/// so nothing goes until it can be read.
#[test]
fn the_upkeep_removes_no_saved_copy_while_the_settings_cannot_be_read() {
    let made: SavedCopies = a_checkout_with_saved_copies(
        "upkeep-discarded-copies-unreadable",
        "{ \"discardedCopies\": { \"maxAgeDays\": 1 }\n",
    );
    run_the_upkeep_of(made.root.as_path(), made.root.clone());
    assert!(made.old.exists(), "the old copy stays");
    assert!(made.fresh.exists(), "the fresh copy stays");
    remove(made.root.as_path());
}

/// The worktree of a commit is often gone when its upkeep runs:
/// the main checkout's settings decide then,
/// and not the defaults.
#[test]
fn the_upkeep_reads_the_main_checkout_when_the_worktree_is_gone() {
    let made: SavedCopies = a_checkout_with_saved_copies(
        "upkeep-discarded-copies-gone-worktree",
        "{ \"discardedCopies\": { \"maxAgeDays\": 1 } }\n",
    );
    run_the_upkeep_of(made.root.as_path(), made.root.join("gone"));
    assert!(
        !made.old.exists(),
        "the age of the main checkout removes a copy the defaults keep"
    );
    assert!(made.fresh.exists(), "the fresh copy stays");
    remove(made.root.as_path());
}

/// The upkeep after a commit brings both timing logs under their bound,
/// the oldest generations first,
/// also when the command that rotated a log ended before its own pass did,
/// and leaves a person's file with a similar name alone.
#[test]
fn the_upkeep_trims_the_timing_logs_a_short_command_left_too_long() {
    let made: SavedCopies = a_checkout_with_saved_copies("upkeep-timing-logs", "{}\n");
    let common: PathBuf = made.root.join(".git");
    let fitting: u64 = LOG_HISTORY_BYTES / ROTATE_AT_BYTES;
    let above: u64 = 3;
    let persons: PathBuf = common.join(format!("{}.kept-by-me", COMMIT_TIMING_LOG.current));
    std::fs::write(persons.as_path(), b"mine").expect("a person's file");
    for log in [COMMIT_TIMING_LOG.current, WORKTREE_ADD_TIMING_LOG.current] {
        for number in 1..=(fitting + above) {
            let generation: std::fs::File =
                std::fs::File::create(common.join(format!("{log}.{number}")))
                    .expect("a generation");
            generation.set_len(ROTATE_AT_BYTES).expect("its length");
        }
    }
    run_the_upkeep_of(made.root.as_path(), made.root.clone());
    for log in [COMMIT_TIMING_LOG.current, WORKTREE_ADD_TIMING_LOG.current] {
        for number in 1..=(fitting + above) {
            assert_eq!(
                common.join(format!("{log}.{number}")).exists(),
                number > above,
                "generation {number} of {log}"
            );
        }
    }
    assert!(persons.exists(), "a person's file stays");
    remove(made.root.as_path());
}

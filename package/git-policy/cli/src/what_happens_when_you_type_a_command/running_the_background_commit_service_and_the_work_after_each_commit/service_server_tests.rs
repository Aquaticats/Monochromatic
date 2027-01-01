//! Controls for how the service opens its listening socket.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::BATCH_COST_KNEE;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::IDLE_EXIT;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::MAX_BATCH;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::{
    GroupKey,
    place_in_groups,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind;
use std::os::unix::net::UnixStream;

/// A directory of this test's own,
/// short enough for a socket path:
/// a socket path holds about a hundred bytes,
/// which a fixture root the person points the tests at would not leave.
fn short_directory(name: &str) -> std::path::PathBuf {
    let home: std::path::PathBuf = std::path::PathBuf::from(
        std::env::var_os("HOME").expect("a home directory for the short directory"),
    );
    let directory: std::path::PathBuf = home
        .join("temp/agent")
        .join(format!("ss-{}-{name}", std::process::id()));
    let _stale = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("short directory");
    return directory;
}

/// Removes a directory made by `short_directory`.
fn remove_short(directory: &std::path::Path) {
    let _removed = std::fs::remove_dir_all(directory);
}

/// A socket file nobody listens on any more,
/// as a service that was killed leaves it.
fn stale_socket(directory: &std::path::Path) -> std::path::PathBuf {
    let path: std::path::PathBuf = directory.join("service.sock");
    let listener: UnixListener = UnixListener::bind(&path).expect("first bind");
    drop(listener);
    assert!(
        path.exists(),
        "a dropped listener leaves its socket file behind"
    );
    return path;
}

/// A service run bound to a path takes over a socket file that no service listens on.
#[test]
fn a_path_whose_socket_file_is_stale_is_bound_again() {
    let root = short_directory("stale");
    let path = stale_socket(root.as_path());
    let listener: UnixListener =
        bind(&Bind::Path(path.clone())).expect("a stale socket file does not stop the bind");
    assert!(
        UnixStream::connect(&path).is_ok(),
        "the new listener answers"
    );
    drop(listener);
    remove_short(root.as_path());
}

/// A socket some service still listens on is never taken over:
/// the second bind fails and the first keeps answering.
#[test]
fn a_path_whose_socket_a_service_listens_on_is_not_taken_over() {
    let root = short_directory("live");
    let path = root.join("service.sock");
    let live: UnixListener = bind(&Bind::Path(path.clone())).expect("first bind");
    assert!(
        bind(&Bind::Path(path.clone())).is_err(),
        "a live socket stays with its service"
    );
    assert!(
        UnixStream::connect(&path).is_ok(),
        "the first service still answers"
    );
    drop(live);
    remove_short(root.as_path());
}

/// A path that is not a socket (a regular file the person owns) is never removed.
#[test]
fn a_path_that_holds_a_regular_file_is_left_alone() {
    let root = short_directory("file");
    let path = root.join("service.sock");
    std::fs::write(&path, b"mine").expect("write");
    assert!(
        bind(&Bind::Path(path.clone())).is_err(),
        "a regular file is not a socket to replace"
    );
    assert_eq!(
        std::fs::read(&path).expect("read"),
        b"mine",
        "the file is untouched"
    );
    remove_short(root.as_path());
}

/// The documented idle exit:
/// three hours with nothing to do,
/// the default of Bazel's `--max_idle_secs`
///  (`package/git-policy/cli/README.md`,
/// `doc/planning/cli-git-resident-service.md`).
const DOCUMENTED_IDLE_EXIT: Duration = Duration::from_secs(3 * 60 * 60);

/// A service that exits after a few minutes would restart for nearly every commit,
/// and one that never exits would hold a repository's memory for good;
/// the default is the documented three hours.
#[test]
fn the_default_idle_exit_is_the_documented_three_hours() {
    assert_eq!(IDLE_EXIT, DOCUMENTED_IDLE_EXIT);
    assert_eq!(ServeSettings::new(IDLE_EXIT).idle, DOCUMENTED_IDLE_EXIT);
}

/// The process the activation variables are checked against in the controls.
const OWN_PID: u32 = 4242;

/// The variables of a manager that passed this process `count` descriptors are accepted for one or more and refused for none.
#[test]
fn the_manager_passed_at_least_one_descriptor_to_this_process() {
    let own: String = OWN_PID.to_string();
    for (count, passed) in [("0", false), ("1", true), ("2", true), ("-1", false)] {
        let outcome: std::io::Result<()> =
            ensure_socket_passed_in(Some(own.as_str()), Some(count), OWN_PID);
        assert_eq!(outcome.is_ok(), passed, "{count} descriptors: {outcome:?}");
    }
}

/// A count the manager set for another process,
/// or no variables,
/// or a count that is not a number,
/// passes nothing to this one.
#[test]
fn activation_variables_for_another_process_or_unreadable_pass_nothing() {
    let own: String = OWN_PID.to_string();
    let other: String = (OWN_PID + 1).to_string();
    assert!(
        ensure_socket_passed_in(Some(other.as_str()), Some("1"), OWN_PID).is_err(),
        "another process's descriptors"
    );
    assert!(
        ensure_socket_passed_in(None, Some("1"), OWN_PID).is_err(),
        "no process named"
    );
    assert!(
        ensure_socket_passed_in(Some(own.as_str()), None, OWN_PID).is_err(),
        "no count"
    );
    assert!(
        ensure_socket_passed_in(Some(own.as_str()), Some("one"), OWN_PID).is_err(),
        "a count that is not a number"
    );
    let refused: std::io::Error =
        ensure_socket_passed_in(None, None, OWN_PID).expect_err("nothing was passed in");
    assert!(
        refused.to_string().contains("no socket was passed in"),
        "{refused}"
    );
}

/// A group key for the branch `reference` of `common`,
/// landing alone or not.
fn key(
    common: &str,
    reference: &str,
    alone: bool,
) -> GroupKey {
    return (
        std::path::PathBuf::from(common),
        String::from(reference),
        alone,
    );
}

/// The members of each group,
/// in group order,
/// for comparing with what a queue should have made.
fn members_of(groups: &[(GroupKey, Vec<u32>)]) -> Vec<Vec<u32>> {
    return groups
        .iter()
        .map(|(_, members)| {
            return members.clone();
        })
        .collect();
}

/// Requests of one branch that do not land alone share a batch in arrival order.
#[test]
fn requests_of_one_branch_share_a_group_in_arrival_order() {
    let mut groups: Vec<(GroupKey, Vec<u32>)> = Vec::new();
    for member in [1, 2, 3] {
        place_in_groups(
            &mut groups,
            key("/repo/.git", "refs/heads/main", false),
            member,
        );
    }
    assert_eq!(members_of(groups.as_slice()), vec![vec![1, 2, 3]]);
}

/// A request never lands in a batch of another branch or of another repository,
/// even when the branch name is the same.
#[test]
fn a_request_never_joins_another_branchs_or_repositorys_group() {
    let mut groups: Vec<(GroupKey, Vec<u32>)> = Vec::new();
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", false), 1);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/side", false), 2);
    place_in_groups(&mut groups, key("/other/.git", "refs/heads/main", false), 3);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", false), 4);
    assert_eq!(
        members_of(groups.as_slice()),
        vec![vec![1, 4], vec![2], vec![3]]
    );
}

/// An amend is a group of its own:
/// it joins none,
/// and what arrives after it starts another group instead of joining it,
/// so the order on one branch is the order of arrival.
#[test]
fn a_request_that_lands_alone_neither_joins_nor_is_joined() {
    let mut groups: Vec<(GroupKey, Vec<u32>)> = Vec::new();
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", false), 1);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", true), 2);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", false), 3);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", true), 4);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", true), 5);
    place_in_groups(&mut groups, key("/repo/.git", "refs/heads/main", false), 6);
    assert_eq!(
        members_of(groups.as_slice()),
        vec![vec![1], vec![2], vec![3], vec![4], vec![5], vec![6]]
    );
}

/// A batch an earlier service left open and the restart settled is said,
/// once each,
/// at the `warning` priority with the batch number as a field:
/// an open batch means a service stopped between its intent and its end.
/// The commit the drop keeps on a side ref is said before it,
/// at the `info` priority with the ref's name,
/// because that is where the person finds the commit.
#[test]
fn a_restart_says_each_batch_it_settled() {
    use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
    use crate::the_background_commit_helper::landing_commits::service_journal::write_intent;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("server-settled");
    let journal = root.join("journal");
    std::fs::create_dir_all(&journal).expect("journal");
    // A real repository whose branch is still at the intent's old value: the batch never landed and Git says so. (A repository
    //  Git cannot read gives no answer, and the batch then stays open with an error entry instead.)
    let worktree = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
        root.as_path(),
        "worktree",
    );
    let git_dir = worktree.join(".git");
    let head = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(worktree.as_path(), &["rev-parse", "HEAD"]);
    // The batch's commit, which the intent names because the objects are written before it: nothing points at it while the
    //  branch stays where it was.
    let built = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(
        worktree.as_path(),
        &[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            head.as_str(),
            "-m",
            "the batch's commit",
        ],
    );
    let intent: Intent = Intent {
        seq: 41,
        repository: worktree.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: head,
        new: built,
        ids: vec![String::from("r")],
        commits: vec![String::from("c")],
        holders: vec![String::new()],
        paths: Vec::new(),
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    write_intent(journal.as_path(), &intent).expect("an open batch");
    let context: LandContext = LandContext {
        git: GitContext {
            real_git: std::path::PathBuf::from("/usr/bin/git"),
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        },
        journal,
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let _reports = settle_open_batches(&context, None, None);
    });
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(entries[0].priority, Priority::Info);
    // The line says which repository the batch is in before anything about it,
    //  so a reader looking at a whole machine's journal cannot take it for a batch of another repository.
    let named: String = format!("batch 41 in the repository at {}", worktree.display());
    assert!(
        entries[0]
            .message
            .starts_with(format!("{named} is not on its branch, so its commit ").as_str()),
        "{}",
        entries[0].message
    );
    assert!(
        entries[0]
            .message
            .contains(" is kept at refs/cli-git/kept/41"),
        "{}",
        entries[0].message
    );
    assert_eq!(entries[1].priority, Priority::Warning);
    let settled_words: String = format!(
        "settled the batch an earlier service left open in the repository at {} batch=41 decision=",
        worktree.display()
    );
    assert!(
        entries[1].message.starts_with(settled_words.as_str()),
        "the line about the settled batch names the repository: {}",
        entries[1].message
    );
    assert!(
        entries[1]
            .fields
            .contains(&(String::from("CLI_GIT_BATCH"), String::from("41"))),
        "{:?}",
        entries[1].fields
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// The batch cap is the size the measured landing cost had not yet doubled at,
/// so a change of either is made with the other.
#[test]
fn the_batch_cap_is_the_measured_cost_knee() {
    assert_eq!(MAX_BATCH, BATCH_COST_KNEE);
}

/// The tree a request names is still there while the landing that reads it runs,
/// and goes once that landing is over:
/// nothing else in the service removes it,
/// and nothing removes it earlier.
#[test]
fn a_requests_tree_goes_only_after_the_landing_that_reads_it() {
    let root: std::path::PathBuf = short_directory("landed");
    let git_dir: std::path::PathBuf = root.join("repo/.git");
    let tree: std::path::PathBuf = git_dir.join(
        "monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-0",
    );
    std::fs::create_dir_all(&tree).expect("the tree a request names");
    std::fs::write(tree.join("conclusion"), b"copies the cleanup reads")
        .expect("a conclusion copy");
    let index: std::path::PathBuf = tree.join("commit.index");
    std::fs::write(&index, b"the private index").expect("a private index");
    let named: Vec<std::path::PathBuf> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_scratch_release_removal::the_tree_of(
            tree.as_path(),
            git_dir.as_path(),
        )
        .into_iter()
        .collect();
    assert_eq!(
        named,
        vec![tree.clone()],
        "a request names its tree in the field it carries for it"
    );
    let trees: Vec<(String, std::path::PathBuf)> = named
        .into_iter()
        .map(|path| {
            return (String::from("a-request"), path);
        })
        .collect();
    // The landing reads the tree; only after it is over does the service start the removal.
    assert!(
        index.exists() && tree.exists(),
        "the landing has the tree it reads"
    );
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::remove_the_trees(
        trees.as_slice(),
        &std::collections::HashSet::new(),
    );
    let began: std::time::Instant = std::time::Instant::now();
    while tree.exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(30),
            "the removal the landing started did not finish"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    remove_short(root.as_path());
}

/// What:
///  The service holds the tree of every request it queues against a collection,
///  and lets it go when the group that request is in is over,
///  whether the landing landed it or handed it back.
/// Why:
///   A tree the service forgets to release is one no collection ever removes again,
///  and a tree it lets go while the request is queued is one the landing it waits for reads as it goes
///  (`service_scratch_trees_of_queued_requests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// note(id, tree); expect(isHeld(tree)).toBe(true); removeTheTrees(trees, new Set()); expect(isHeld(tree)).toBe(false);
/// ```
#[test]
fn a_queued_tree_is_held_until_the_group_that_request_is_in_is_over() {
    let root: std::path::PathBuf = short_directory("held-until-over");
    let git_dir: std::path::PathBuf = root.join("repo/.git");
    let tree: std::path::PathBuf = git_dir.join(
        "monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-2",
    );
    std::fs::create_dir_all(tree.as_path()).expect("the tree a request names");
    let trees: Vec<(String, std::path::PathBuf)> = vec![(String::from("a-request"), tree.clone())];
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::note("a-request", tree.as_path());
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held(tree.as_path()),
        "the landing of the queued request has still to read the tree"
    );
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::remove_the_trees(
        trees.as_slice(),
        &std::collections::HashSet::new(),
    );
    assert!(
        !crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held(tree.as_path()),
        "the tree goes back to the age rule with the request that named it"
    );
    // A tree handed back to its client is the client's to remove, so the service holds it no longer either.
    let sent_back: Vec<(String, std::path::PathBuf)> =
        vec![(String::from("sent-back"), tree.clone())];
    let handed_back: std::collections::HashSet<String> =
        [String::from("sent-back")].into_iter().collect();
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::note("sent-back", tree.as_path());
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::remove_the_trees(
        sent_back.as_slice(),
        &handed_back,
    );
    assert!(
        !crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held(tree.as_path()),
        "a tree the service handed back is its client's"
    );
    remove_short(root.as_path());
}

/// What:
///  The hold of the next attempt of a request the group handed back,
///  after that group's own release.
/// Why:
///   `remove_the_trees` runs after `land_group` has already sent the group's answers
///  and after `board.end_group` has written and removed the journal's entries for it,
///  so a client told to prepare again can queue the same identity with the next attempt's tree
///  before this release runs (`service_scratch_trees_of_queued_requests.rs`).
///  A release that named the identity alone took the hold off that attempt's tree,
///  and a client killed while the attempt waited left the private index and the conclusion copies
///  the landing was about to read to a collection of their age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// note(id, left); note(id, retried); removeTheTrees([[id, left]], new Set([id])); expect(isHeld(retried)).toBe(true);
/// ```
#[test]
fn a_group_that_is_over_leaves_the_tree_of_the_next_attempt_held() {
    let root: std::path::PathBuf = short_directory("next-attempt");
    let git_dir: std::path::PathBuf = root.join("repo/.git");
    let scratch: std::path::PathBuf = git_dir.join("monochromatic-git-policy-cli-scratch");
    let left: std::path::PathBuf = scratch.join("monochromatic-git-policy-cli-service-5c6d7e8f-0");
    let retried: std::path::PathBuf =
        scratch.join("monochromatic-git-policy-cli-service-5c6d7e8f-1");
    std::fs::create_dir_all(left.as_path()).expect("the tree of the attempt the group landed");
    std::fs::create_dir_all(retried.as_path()).expect("the tree of the next attempt");
    let request: String = String::from("a-request-prepared-again");
    // The group's attempt was noted when it was queued, and the next attempt was noted when the client sent it inside the window.
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::note(
        request.as_str(),
        left.as_path(),
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::note(
        request.as_str(),
        retried.as_path(),
    );
    // The group answered this attempt by handing it back, so its tree is the client's and the service removes nothing.
    let trees: Vec<(String, std::path::PathBuf)> = vec![(request.clone(), left.clone())];
    let handed_back: std::collections::HashSet<String> = [request.clone()].into_iter().collect();
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::remove_the_trees(
        trees.as_slice(),
        &handed_back,
    );
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held(retried.as_path()),
        "the attempt that is still queued keeps the tree its landing reads"
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::release(request.as_str());
    remove_short(root.as_path());
}

/// A tree the service handed back to a request it did not land is left where it is,
/// so the client can read the change it prepared from it.
#[test]
fn a_handed_back_tree_is_not_removed_by_the_service() {
    let root: std::path::PathBuf = short_directory("handed-back");
    let git_dir: std::path::PathBuf = root.join("repo/.git");
    let tree: std::path::PathBuf = git_dir.join(
        "monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-1",
    );
    std::fs::create_dir_all(&tree).expect("the tree a request names");
    let index: std::path::PathBuf = tree.join("commit.index");
    std::fs::write(&index, b"the private index a rebuild reads").expect("a private index");
    let trees: Vec<(String, std::path::PathBuf)> = vec![(String::from("sent-back"), tree.clone())];
    let handed_back: std::collections::HashSet<String> =
        [String::from("sent-back")].into_iter().collect();
    crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::remove_the_trees(
        trees.as_slice(),
        &handed_back,
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(
        index.exists(),
        "the client reads the private index of the attempt it makes again"
    );
    remove_short(root.as_path());
}

/// A request that names a directory the wrapper did not make names no tree,
/// so nothing removes it.
#[test]
fn a_request_that_names_a_foreign_directory_names_no_tree() {
    let root: std::path::PathBuf = short_directory("foreign");
    let git_dir: std::path::PathBuf = root.join("repo/.git");
    let precious: std::path::PathBuf = git_dir.join("precious.index");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    std::fs::write(&precious, b"not the wrapper's").expect("a file the wrapper did not make");
    assert_eq!(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_scratch_release_removal::the_tree_of(
            precious.as_path(),
            git_dir.as_path()
        ),
        None
    );
    remove_short(root.as_path());
}

/// What:
///  The trees a group's requests name,
/// minus the ones the service handed back to their clients.
/// Why:
///  A client told to prepare again still reads the tree it named,
///  so that one is the client's to remove;
///  every other answer ends the landing that read the tree,
///  and the service removes it beside the loop.
#[test]
fn only_a_tree_no_client_still_reads_is_released_to_the_service() {
    let trees: Vec<(String, std::path::PathBuf)> = vec![
        (
            String::from("landed"),
            std::path::PathBuf::from("/trees/landed"),
        ),
        (
            String::from("moved"),
            std::path::PathBuf::from("/trees/moved"),
        ),
        (
            String::from("again"),
            std::path::PathBuf::from("/trees/again"),
        ),
    ];
    let handed_back: std::collections::HashSet<String> =
        [String::from("moved"), String::from("again")]
            .into_iter()
            .collect();
    let released: Vec<&std::path::PathBuf> =
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::released_trees(
            trees.as_slice(),
            &handed_back,
        );
    assert_eq!(
        released,
        vec![&std::path::PathBuf::from("/trees/landed")],
        "only the landed request's tree is the service's to remove"
    );
    let nothing_kept: std::collections::HashSet<String> = std::collections::HashSet::new();
    assert_eq!(
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_scratch_trees_of_a_group::released_trees(
            trees.as_slice(),
            &nothing_kept
        )
        .len(),
        trees.len(),
        "a group none of whose requests was handed back releases every tree"
    );
}

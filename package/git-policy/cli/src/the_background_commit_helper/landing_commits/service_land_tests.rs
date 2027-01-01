//! Controls for landing a batch with real Git:
//! order and content,
//! the index,
//! conflicting and moving branches,
//! hostile names,
//! and the restart decisions for batches left open.

use super::*;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::Handled;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover_instance;
use crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::batch_text::{
    commits_from_marks,
    overlaps,
};
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::Announce;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_the_failure_a_person_reads::LANDING_ATTEMPTS;
use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    DONE_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::parse_intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ALLOWED_MODES,
    Change,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc::RecvTimeoutError;

/// How long the child this control started is waited for,
/// once it is a program as short as `true`.
/// Why:
///  `FIXTURE_GIT_BOUND`,
///  the bound the crate gives one child a control waits on,
///  and the measurement that sizes it is the same one:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so sixty seconds is more than ten times it.
///  `true` is reaped at once,
///  so only a hang reaches this bound.
const A_CHILD_ENDS_WITHIN: std::time::Duration = FIXTURE_GIT_BOUND;

const COMMITTER: &str = "T <t@example.invalid> 1793535889 +0000";

pub(crate) struct World {
    pub(crate) root: PathBuf,
    pub(crate) repo: PathBuf,
    pub(crate) context: LandContext,
}

/// What:
///  Runs `run` with no reference lock wait,
///  and gives the thread the shipped wait back afterwards.
/// Why:
///  A control whose subject is the refusal itself does not need the landing to retry the refused write for seven seconds;
///  the shipped limit stays unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withNoReferenceLockWait(() => landBatch(...))
/// ```
pub(super) fn without_reference_lock_wait<T>(run: impl FnOnce() -> T) -> T {
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::REFERENCE_LOCK_WAIT_FOR_THIS_THREAD.with(|cell| {
        cell.set(Some(std::time::Duration::ZERO));
    });
    let ended: T = run();
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::REFERENCE_LOCK_WAIT_FOR_THIS_THREAD.with(|cell| {
        cell.set(None);
    });
    return ended;
}

pub(crate) fn world(name: &str) -> World {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir(&journal).expect("journal");
    let context: LandContext = LandContext {
        git: git_context(),
        journal,
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    return World {
        root,
        repo,
        context,
    };
}

/// Writes a foreign lock holding the repository's whole index at `lock`,
/// as a person's editor-phase commit leaves it.
fn write_a_foreign_whole_index_lock(
    world: &World,
    lock: &Path,
) {
    git(world.repo.as_path(), &["read-tree", "HEAD"]);
    let whole: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("the whole index");
    std::fs::write(lock, whole).expect("foreign lock");
}

/// Lands `requests` as batch `seq` with the index build made to fail after the branch moved:
/// the commits are on the branch,
/// the lock is given up,
/// and the batch stays open for a restart,
/// as after a build that ran out of space.
/// The landing runs inside a landing of its own,
/// as the service's loop runs every landing,
/// so each record it writes is flushed by the background thread and not on this control's own thread:
/// a host other sessions fill makes one flush wait for seconds,
/// and this control's subject is the batch a killed landing leaves,
/// not the disk.
pub(super) fn land_with_failed_index(
    world: &World,
    seq: u64,
    requests: &[CommitRequest],
) {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        land_with_failed_index_in_a_landing(world, seq, requests);
    });
}

/// `land_with_failed_index` with the landing already begun by its caller.
fn land_with_failed_index_in_a_landing(
    world: &World,
    seq: u64,
    requests: &[CommitRequest],
) {
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::fail_at("build-index");
    let outcomes = land_batch(&world.context, seq, requests)
        .expect("the commits land whatever the index does");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear_failures();
    assert!(
        outcomes.iter().all(|outcome| {
            return matches!(outcome, Outcome::Landed { .. });
        }),
        "{outcomes:?}"
    );
    assert!(
        batch_path(
            world.context.journal.as_path(),
            seq,
            crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION
        )
        .exists(),
        "the batch stays open"
    );
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "the lock was given up"
    );
}

/// A request that sets `path` to `content`,
/// prepared against the branch as it is now.
pub(crate) fn request(
    world: &World,
    id: &str,
    path: &str,
    content: &str,
) -> CommitRequest {
    let file: PathBuf = world.repo.join(path);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("directories");
    std::fs::write(&file, content).expect("write");
    let blob: String = git_text(world.repo.as_path(), &["hash-object", "-w", "--", path]);
    return CommitRequest {
        id: String::from(id),
        repository: world.repo.clone(),
        common_dir: world.repo.join(".git"),
        git_dir: world.repo.join(".git"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        base: git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        changes: vec![Change {
            path: PathBuf::from(path),
            mode: ALLOWED_MODES[0],
            blob: Some(blob),
        }],
        message: format!("message of {id}\n"),
        author: None,
        committer: String::from(COMMITTER),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: world.repo.join(".git/index"),
        scratch: world
            .repo
            .join(".git/monochromatic-git-policy-cli-scratch")
            .join(format!("monochromatic-git-policy-cli-service-{id}-0")),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// Moves the branch the way a plain `update-ref` does,
/// which takes no index lock:
/// the landing holds that lock,
/// so a commit by `git commit` cannot happen while it works.
fn move_branch(
    repo: &Path,
    message: &str,
) {
    let tree: String = git_text(repo, &["rev-parse", "HEAD^{tree}"]);
    let head: String = git_text(repo, &["rev-parse", "HEAD"]);
    let made: String = git_text(
        repo,
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            head.as_str(),
            "-m",
            message,
        ],
    );
    git(repo, &["update-ref", "refs/heads/main", made.as_str()]);
}

fn subjects(
    world: &World,
    since: &str,
) -> Vec<String> {
    return git_text(
        world.repo.as_path(),
        &[
            "log",
            "--reverse",
            "--format=%s",
            format!("{since}..HEAD").as_str(),
        ],
    )
    .lines()
    .map(str::to_string)
    .collect();
}

/// A batch becomes one commit per request,
/// in request order,
/// each holding its content,
/// the branch ends at the last,
///  and the index shows nothing staged against it.
#[test]
fn a_batch_lands_in_order_with_its_content_and_a_clean_index() {
    let world: World = world("service-land-order");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let batch: Vec<CommitRequest> = ["one", "two", "three"]
        .iter()
        .map(|id| {
            return request(
                &world,
                id,
                format!("{id}.txt").as_str(),
                format!("{id}\n").as_str(),
            );
        })
        .collect();
    let outcomes = land_batch(&world.context, 1, &batch).expect("landed");
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["message of one", "message of two", "message of three"]
    );
    for (id, outcome) in ["one", "two", "three"].iter().zip(&outcomes) {
        let Outcome::Landed {
            commit,
        } = outcome
        else {
            panic!("{outcome:?}")
        };
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["show", format!("{commit}:{id}.txt").as_str()]
            ),
            *id
        );
    }
    assert_eq!(git_text(world.repo.as_path(), &["status", "--short"]), "");
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        match outcomes.last() {
            Some(Outcome::Landed {
                commit,
            }) => commit.clone(),
            other => panic!("{other:?}"),
        }
    );
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "the batch is journaled and finished"
    );
    remove(world.root.as_path());
}

/// A path that changed on the branch since the request's base sends the request back;
/// an unrelated path still lands.
#[test]
fn a_changed_path_is_sent_back_and_an_unrelated_one_lands() {
    let world: World = world("service-land-conflict");
    let stale: CommitRequest = request(&world, "stale", "shared.txt", "mine\n");
    let unrelated: CommitRequest = request(&world, "unrelated", "other.txt", "other\n");
    git(world.repo.as_path(), &["add", "shared.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=someone else"],
    );
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let outcomes = land_batch(&world.context, 1, &[stale, unrelated]).expect("landed");
    assert_eq!(
        outcomes[0],
        Outcome::RetryPrepare {
            base: head
        }
    );
    assert!(
        matches!(outcomes[1], Outcome::Landed { .. }),
        "{:?}",
        outcomes[1]
    );
    remove(world.root.as_path());
}

/// Two requests on one base that change one path cannot both put their bytes in one batch unless the later arrival captured
///  later:
/// it would replace the earlier member's bytes with older ones.
/// The one that captured earlier is sent back.
#[test]
fn a_member_that_overlaps_an_earlier_one_stays_only_if_it_captured_later() {
    let cases: [(u64, u64, bool); 4] = [
        (10, 20, true),
        (20, 10, false),
        (0, 20, false),
        (10, 10, false),
    ];
    for (first_stamp, second_stamp, both_land) in cases {
        let world: World =
            world(format!("service-land-shadow-{first_stamp}-{second_stamp}").as_str());
        let first: CommitRequest = CommitRequest {
            captured: first_stamp,
            programs: None,
            ..request(&world, "first", "shared.txt", "one\n")
        };
        let second: CommitRequest = CommitRequest {
            captured: second_stamp,
            programs: None,
            ..request(&world, "second", "shared.txt", "two\n")
        };
        let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
        let outcomes = land_batch(&world.context, 1, &[first, second]).expect("landed");
        assert!(
            matches!(outcomes[0], Outcome::Landed { .. }),
            "{outcomes:?}"
        );
        if both_land {
            assert!(
                matches!(outcomes[1], Outcome::Landed { .. }),
                "{first_stamp} then {second_stamp}: {outcomes:?}"
            );
        } else {
            assert_eq!(
                outcomes[1],
                Outcome::RetryPrepare {
                    base: head
                },
                "{first_stamp} then {second_stamp}"
            );
        }
        remove(world.root.as_path());
    }
}

/// What:
///  The changes a commit makes are read as the bytes of the names Git lists.
/// Why:
///   The listing was decoded as text,
/// so one file whose name is not text sent the whole commit to native Git instead of the service,
/// which is the route that answers late and the route that must never fail.
#[test]
fn the_changes_of_a_worktree_hold_a_name_that_is_not_text() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::landing_commits::service_land::tests::the_changes_of_a_worktree_hold_a_name_that_is_not_text",
    ) {
        return;
    }
    use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
    use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_changes_config_and_pathspec_steps::changes_of;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let world: World = world("service-changes-bytes");
    let name: PathBuf = PathBuf::from(OsStr::from_bytes(b"caf\xff.txt"));
    std::fs::write(world.repo.join(name.as_path()), "x\n").expect("write");
    let arguments: Vec<&OsStr> = vec![OsStr::new("add"), OsStr::new("--"), name.as_os_str()];
    git(world.repo.as_path(), arguments.as_slice());
    let git_dir: PathBuf = world.repo.join(".git");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: git_dir.join("captured.index"),
        commit_index: git_dir.join("commit.index"),
        object_directory: git_dir.join("objects"),
    };
    std::fs::copy(git_dir.join("index"), indexes.commit_index.as_path())
        .expect("the private index");
    let changes: Vec<Change> =
        changes_of(&world.context.git, world.repo.as_path(), &indexes, "HEAD")
            .expect("the listing")
            .expect("the embedded route carries the name");
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, name);
    assert_eq!(changes[0].mode, ALLOWED_MODES[0]);
    assert!(
        changes[0].blob.is_some(),
        "the object of the staged content: {changes:?}"
    );
    remove(world.root.as_path());
}

/// What:
///  A name that is not text is quoted for `fast-import` as the bytes it holds.
/// Why:
///   The quoted form is written as text in the stream,
/// so a byte above 0x7f written as a Rust character would be two bytes on the wire,
/// which is another name;
/// a byte that could end the line is the octal escape `fast-import` reads.
#[test]
fn a_name_that_is_not_text_is_quoted_as_its_bytes() {
    use crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::batch_text::quoted;
    assert_eq!(
        quoted(b"caf\xff.txt"),
        b"\"caf\xff.txt\"".to_vec(),
        "one byte above 0x7f stays one byte"
    );
    assert_eq!(
        quoted(b"a \"b\"\\c\nd"),
        b"\"a \\042b\\042\\134c\\012d\"".to_vec(),
        "a quote, a backslash and a line break are escaped"
    );
}

/// A directory and a file of the same name overlap,
/// so a request for one is sent back when the other changed.
#[test]
fn a_file_and_a_directory_of_one_name_overlap() {
    assert!(overlaps(b"a", b"a/b"));
    assert!(overlaps(b"a/b", b"a"));
    assert!(overlaps(b"a/b", b"a/b"));
    assert!(!overlaps(b"a/b", b"a/bc"));
    assert!(!overlaps(b"ab", b"a"));
}

/// Names that need quoting in the import stream land as themselves.
#[test]
fn awkward_names_land_as_themselves() {
    let world: World = world("service-land-names");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let names = [
        "a \"quoted\" name.txt",
        "back\\slash.txt",
        "\"leading-quote.txt",
        "sp ace/dir with space/f.txt",
        "ünï.txt",
    ];
    let batch: Vec<CommitRequest> = names
        .iter()
        .enumerate()
        .map(|(n, name)| {
            return request(&world, format!("n{n}").as_str(), name, "x\n");
        })
        .collect();
    land_batch(&world.context, 1, &batch).expect("landed");
    let listing: String = git_text(
        world.repo.as_path(),
        &["ls-tree", "-r", "--name-only", "-z", "HEAD"],
    );
    let _ = base;
    for name in names {
        assert!(
            listing.split('\0').any(|entry| {
                return entry == name;
            }),
            "{name:?} in {listing:?}"
        );
    }
    remove(world.root.as_path());
}

/// A deletion removes the path from the tree.
#[test]
fn a_deletion_removes_the_path() {
    let world: World = world("service-land-delete");
    let add: CommitRequest = request(&world, "add", "gone.txt", "x\n");
    land_batch(&world.context, 1, &[add]).expect("added");
    let mut delete: CommitRequest = request(&world, "delete", "stays.txt", "y\n");
    delete.changes = vec![Change {
        path: PathBuf::from("gone.txt"),
        mode: ALLOWED_MODES[0],
        blob: None,
    }];
    land_batch(&world.context, 2, &[delete]).expect("deleted");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-tree", "-r", "--name-only", "HEAD"]
        )
        .lines()
        .filter(|name| {
            return *name == "gone.txt";
        })
        .count(),
        0
    );
    remove(world.root.as_path());
}

/// The branch moving under a batch is retried:
/// a plain commit between the objects and the branch update makes the first attempt lose,
/// and the next one lands on top of the plain commit.
#[test]
fn a_branch_that_moves_under_the_batch_is_built_again() {
    let mut world: World = world("service-land-race");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let first: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let repo: PathBuf = world.repo.clone();
    let moves: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let counter: Arc<AtomicUsize> = moves.clone();
    world.context.on_objects_written = Some(std::sync::Arc::new(move || {
        if counter.fetch_add(1, Ordering::SeqCst) == 0 {
            move_branch(repo.as_path(), "moved by someone");
        }
    }));
    let mut outcomes: Vec<Outcome> = Vec::new();
    // The batch is built again under the number it already holds, so the record its first attempt wrote is the one that stays, and
    //  a second write of it is no failure to report.
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        outcomes = land_batch(&world.context, 1, &[first]).expect("landed after a second attempt");
    });
    assert!(matches!(outcomes[0], Outcome::Landed { .. }));
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["moved by someone", "message of mine"]
    );
    assert!(
        entries.iter().all(|entry| {
            return !entry
                .message
                .contains("record of its scratch reference could not be written");
        }),
        "the record of a batch built again is written once: {:?}",
        entries
            .iter()
            .map(|entry| {
                return entry.message.clone();
            })
            .collect::<Vec<String>>()
    );
    assert!(
        !crate::the_background_commit_helper::landing_commits::service_scratch_ref_marker_of_a_batch::record_path(
            world.context.journal.as_path(),
            1
        )
        .exists(),
        "the record of a landed batch goes with its landing"
    );
    remove(world.root.as_path());
}

/// A branch that moves on every attempt ends in the failure the user is told about,
/// after the attempts there are.
#[test]
fn a_branch_that_never_stops_moving_fails_after_the_attempts() {
    let mut world: World = world("service-land-race-forever");
    let first: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let repo: PathBuf = world.repo.clone();
    let moves: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let counter: Arc<AtomicUsize> = moves.clone();
    world.context.on_objects_written = Some(std::sync::Arc::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        move_branch(repo.as_path(), "moved again");
    }));
    assert_eq!(
        land_batch(&world.context, 1, &[first]),
        Err(FailureCode::BranchKeepsChanging)
    );
    assert_eq!(moves.load(Ordering::SeqCst), LANDING_ATTEMPTS);
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        0,
        "no intent is left behind"
    );
    remove(world.root.as_path());
}

/// An amend request for `path` set to `content`:
/// the tree is the tip's tree with that file,
/// written to the object store,
///  and the real index is left as it was.
fn amend_request(
    world: &World,
    id: &str,
    path: &str,
    content: &str,
) -> CommitRequest {
    let mut amend: CommitRequest = request(world, id, path, content);
    git(world.repo.as_path(), &["add", "--", path]);
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    amend.amend = true;
    amend.tree = Some(tree);
    return amend;
}

/// An amend replaces the tip:
/// same parents as the replaced commit,
/// the tree it names,
/// its own message and identities,
/// and the index shows nothing staged against it.
#[test]
fn an_amend_replaces_the_tip_with_the_parents_of_the_replaced_commit() {
    let world: World = world("service-land-amend");
    let parent: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let first: CommitRequest = request(&world, "first", "first.txt", "first\n");
    land_batch(&world.context, 1, &[first]).expect("landed");
    let replaced: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut amend: CommitRequest =
        amend_request(&world, "amended", "first.txt", "first, amended\n");
    amend.author = Some(String::from("Old <old@example.invalid> 1700000000 +0200"));
    let outcomes = land_batch(&world.context, 2, &[amend.clone()]).expect("landed");
    let Outcome::Landed {
        commit,
    } = outcomes[0].clone()
    else {
        panic!("{:?}", outcomes[0])
    };
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        commit
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-parse", format!("{commit}^").as_str()]
        ),
        parent,
        "the replaced commit's parent"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-parse", format!("{commit}^{{tree}}").as_str()]
        ),
        amend.tree.clone().unwrap_or_default()
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s|%an|%ad|%cn", "--date=raw"]
        ),
        "message of amended|Old|1700000000 +0200|T"
    );
    assert_eq!(git_text(world.repo.as_path(), &["status", "--short"]), "");
    assert_ne!(commit, replaced);
    remove(world.root.as_path());
}

/// Amending a root commit makes a root commit;
/// amending a merge keeps both parents.
#[test]
fn an_amend_of_a_root_commit_and_of_a_merge_keeps_their_parents() {
    let world: World = world("service-land-amend-shapes");
    git(
        world.repo.as_path(),
        &["checkout", "--quiet", "--orphan", "fresh"],
    );
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=orphan root",
        ],
    );
    let mut amend: CommitRequest = amend_request(&world, "root", "r.txt", "r\n");
    amend.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/fresh");
    let outcomes = land_batch(&world.context, 1, &[amend]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{:?}",
        outcomes[0]
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-list", "--parents", "--max-count=1", "fresh"]
        )
        .split_whitespace()
        .count(),
        1,
        "still a root commit"
    );
    git(world.repo.as_path(), &["checkout", "--quiet", "main"]);
    git(
        world.repo.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--allow-unrelated-histories",
            "--message=merge",
            "fresh",
        ],
    );
    let parents: String = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "--max-count=1", "HEAD"],
    );
    let amend_merge: CommitRequest = amend_request(&world, "merge", "m.txt", "m\n");
    let merged = land_batch(&world.context, 2, &[amend_merge]).expect("landed");
    assert!(
        matches!(merged[0], Outcome::Landed { .. }),
        "{:?}",
        merged[0]
    );
    let after: String = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "--max-count=1", "HEAD"],
    );
    assert_eq!(
        parents.split_whitespace().skip(1).collect::<Vec<&str>>(),
        after.split_whitespace().skip(1).collect::<Vec<&str>>()
    );
    remove(world.root.as_path());
}

/// An amend whose base is no longer the tip is not made,
/// and nothing changes:
/// it cannot be built on another tip.
#[test]
fn an_amend_is_not_made_when_the_branch_is_not_at_its_base() {
    let world: World = world("service-land-amend-moved");
    let amend: CommitRequest = amend_request(&world, "late", "late.txt", "late\n");
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=moved by someone",
        ],
    );
    let moved: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        land_batch(&world.context, 1, &[amend]).expect("answered"),
        vec![Outcome::BranchMoved]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        moved
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        0
    );
    remove(world.root.as_path());
}

/// An amend whose branch moves between the check and the branch update is not made either,
/// and leaves no intent.
#[test]
fn an_amend_is_not_made_when_the_branch_moves_under_it() {
    let mut world: World = world("service-land-amend-race");
    let amend: CommitRequest = amend_request(&world, "racing", "racing.txt", "racing\n");
    let repo: PathBuf = world.repo.clone();
    world.context.on_objects_written = Some(std::sync::Arc::new(move || {
        move_branch(repo.as_path(), "moved by someone");
    }));
    assert_eq!(
        land_batch(&world.context, 1, &[amend]).expect("answered"),
        vec![Outcome::BranchMoved]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "-1", "--format=%s"]),
        "moved by someone"
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        0,
        "no intent is left behind"
    );
    remove(world.root.as_path());
}

/// An amend shares no batch:
/// a neighbour would move the tip it requires.
#[test]
fn an_amend_in_a_batch_with_others_is_refused() {
    let world: World = world("service-land-amend-mixed");
    let plain: CommitRequest = request(&world, "plain", "plain.txt", "p\n");
    let amend: CommitRequest = amend_request(&world, "amend", "amend.txt", "a\n");
    assert_eq!(
        land_batch(&world.context, 1, &[plain, amend]),
        Err(FailureCode::Rejected)
    );
    remove(world.root.as_path());
}

/// A request carrying a commit Git built:
/// `commit-tree` makes it on `parents` with the tip's tree plus `path`,
/// and the request names it whole.
pub(super) fn built_request(
    world: &World,
    id: &str,
    path: &str,
    parents: &[&str],
) -> CommitRequest {
    let mut built: CommitRequest = request(world, id, path, format!("{id}\n").as_str());
    git(world.repo.as_path(), &["add", "--", path]);
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    let mut arguments: Vec<String> = vec![
        String::from("commit-tree"),
        tree,
        String::from("-m"),
        format!("typed {id}"),
    ];
    for parent in parents {
        arguments.push(String::from("-p"));
        arguments.push((*parent).to_string());
    }
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    built.commit = Some(git_text(world.repo.as_path(), words.as_slice()));
    return built;
}

/// A commit Git built lands as it is while the branch is at its base:
/// the branch points at that very commit,
/// nothing else is made,
/// and the index shows nothing staged.
#[test]
fn a_commit_git_built_lands_as_it_is_while_the_branch_is_at_its_base() {
    let world: World = world("service-land-built");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "typed", "typed.txt", &[base.as_str()]);
    let commit: String = built.commit.clone().unwrap_or_default();
    let outcomes = land_batch(&world.context, 1, &[built]).expect("landed");
    assert_eq!(
        outcomes,
        vec![Outcome::Landed {
            commit: commit.clone()
        }]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        commit
    );
    assert_eq!(git_text(world.repo.as_path(), &["status", "--short"]), "");
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "journaled and finished"
    );
    remove(world.root.as_path());
}

/// A commit Git built is never moved onto another tip:
/// with the branch away from its base it is not landed,
/// and the branch stays.
#[test]
fn a_commit_git_built_is_not_landed_when_the_branch_is_not_at_its_base() {
    let world: World = world("service-land-built-moved");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "typed", "typed.txt", &[base.as_str()]);
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=moved by someone",
        ],
    );
    let moved: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        land_batch(&world.context, 1, &[built]).expect("answered"),
        vec![Outcome::BranchMoved]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        moved
    );
    remove(world.root.as_path());
}

/// The service lands only what the request's rule allows:
/// a commit made on other parents,
/// a name that is not a commit,
/// a
///  and an amend whose parents are not the replaced commit's are all refused untouched.
/// A name that is not in the store is content a prune took,
/// which `a_built_commit_that_was_pruned_is_unavailable_not_refused` covers.
#[test]
fn a_commit_git_built_is_checked_before_the_branch_moves() {
    let world: World = world("service-land-built-checked");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=second"],
    );
    let second: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut on_other_parents: CommitRequest =
        built_request(&world, "other", "other.txt", &[base.as_str()]);
    on_other_parents.base = second.clone();
    let mut not_a_commit: CommitRequest =
        built_request(&world, "tree", "tree.txt", &[second.as_str()]);
    not_a_commit.commit = Some(git_text(
        world.repo.as_path(),
        &["rev-parse", "HEAD^{tree}"],
    ));
    let mut wrong_amend: CommitRequest =
        built_request(&world, "amend", "amend.txt", &[second.as_str()]);
    wrong_amend.amend = true;
    for (label, refused) in [
        ("other parents", on_other_parents),
        ("a tree", not_a_commit),
        ("an amend on the base itself", wrong_amend),
    ] {
        assert_eq!(
            land_batch(&world.context, 1, &[refused]),
            Err(FailureCode::Rejected),
            "{label}"
        );
        assert_eq!(
            git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
            second,
            "{label}: the branch did not move"
        );
    }
    remove(world.root.as_path());
}

/// A foreign program holds the index lock while it moves the branch,
/// as Git's own commit does:
/// the landing waits for it,
/// builds on what it left,
/// and installs an index that shows the landing,
/// not the state before the foreign commit.
#[test]
fn a_landing_waits_for_a_foreign_index_lock_and_builds_on_what_the_holder_left() {
    let world: World = world("service-land-foreign-lock");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    // The holder moves the branch and lets go when the landing first says that it waits: the landing has then found the lock
    //  held and has not read the branch, whatever the host's speed, with no clock deciding it.
    let held: std::cell::Cell<bool> = std::cell::Cell::new(true);
    let holder = |_: Announce| {
        if held.replace(false) {
            move_branch(world.repo.as_path(), "foreign commit");
            std::fs::remove_file(&lock).expect("the holder lets go");
        }
    };
    let outcomes = land_batch_announcing(&world.context, 1, &[request], &holder)
        .expect("landed after the holder let go");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["foreign commit", "message of mine"]
    );
    assert!(!lock.exists(), "the landing gave the lock up");
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(world.root.as_path());
}

/// The index lock is not held while the batch's objects are made:
/// it is asked for only once everything that needs no index is done,
/// so a program that wants the index meanwhile (a `git add`) is not made to wait for the import.
#[test]
fn the_index_lock_is_not_held_while_the_objects_are_made() {
    let mut world: World = world("service-land-lock-after-objects");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let seen_held: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let seen_free: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let (held, free, watched) = (seen_held.clone(), seen_free.clone(), lock.clone());
    world.context.on_objects_written = Some(std::sync::Arc::new(move || {
        let counter: &Arc<AtomicUsize> = if watched.exists() { &held } else { &free };
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    let outcomes = land_batch(&world.context, 1, &[request]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_eq!(
        seen_held.load(Ordering::SeqCst),
        0,
        "the lock stood while the objects were being made"
    );
    assert_eq!(
        seen_free.load(Ordering::SeqCst),
        1,
        "the seam ran once, with no lock in the Git directory"
    );
    assert!(!lock.exists(), "the landing gave the lock up");
    remove(world.root.as_path());
}

/// A foreign holder that is still there when the landing asks for the lock does not keep the landing from making its
/// objects:
/// they are made first,
/// and the lock is waited for after,
/// so a holder that lets go while they are made costs no wait.
#[test]
fn a_foreign_holder_is_waited_for_after_the_objects_are_made_not_before() {
    let mut world: World = world("service-land-wait-after-objects");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let watched: PathBuf = lock.clone();
    world.context.on_objects_written = Some(std::sync::Arc::new(move || {
        std::fs::remove_file(&watched).expect("the holder lets go while the objects are made");
    }));
    let waited: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let outcomes = land_batch_announcing(&world.context, 1, &[request], &|_: Announce| {
        waited.set(true);
    })
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert!(
        !waited.get(),
        "the holder was gone before the lock was asked for, so nothing was waited for"
    );
    remove(world.root.as_path());
}

/// An index lock whose Git lock PID file names a number this process table does not have:
/// the landing is waited for within the ceiling as a live holder is,
/// then it fails before anything moves,
/// the lock stands,
/// and no intent is left.
/// Why:
///  Git records a number and no PID namespace,
///  so a live Git of another PID namespace writes a number this table has never had while it holds the
///  lock through its editor:
///  ending the wait at once failed a commit that only had to keep waiting
///  (cross-vendor review of 2026-11-09,
/// finding 2).
/// The ceiling is short here,
/// so the control reads the ending rather than waiting a whole one.
#[test]
fn an_absent_pid_number_is_waited_for_and_changes_nothing() {
    let world: World = world("service-land-dead-owner-lock");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let gone =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut std::process::Command::new("true"))
            .expect("a short process");
    let gone_pid: u32 = gone.id();
    // What: the child is this control's own and is waited for by `wait_within` under a ceiling, while `git_with_index`
    //       below hands a built `Command` to `output_of_within_bound`.
    // Why: a child waited on with no end would hold the control.
    wait_within(gone, A_CHILD_ENDS_WITHIN).expect("it ends");
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.repo.join(".git/index").as_path()),
        format!("pid {gone_pid}\n"),
    )
    .expect("PID file");
    let context: LandContext = LandContext {
        git: git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: SHORT_CEILING,
    };
    let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
    let answered = land_batch_announcing(
        &context,
        1,
        std::slice::from_ref(&request),
        &|note: Announce| {
            said.lock().expect("a poisoned lock").push(note);
        },
    );
    let heard: Vec<Announce> = said.lock().expect("a poisoned lock").clone();
    assert!(
        matches!(&answered, Ok(outcomes) if matches!(outcomes.as_slice(), [Outcome::Held { .. }])),
        "the commit is held at its ceiling: {answered:?}"
    );
    assert!(
        heard.iter().any(|note| { return matches!(note, Announce::Waiting(text) if text.contains(format!("PID {gone_pid}").as_str()) && text.contains("another PID namespace")); }),
        "the number the PID file holds is said, and why it proves nothing: {heard:?}"
    );
    assert!(
        heard.iter().any(|note| {
            return matches!(note, Announce::Waiting(text) if text.contains("still held after"));
        }),
        "the wait ends at its ceiling, not before it: {heard:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert!(
        std::fs::read(&lock)
            .expect("the foreign lock stands")
            .starts_with(b"DIRC"),
        "the whole index lock still stands"
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        1,
        "the held batch keeps its intent for the settlement"
    );
    assert!(
        git_text(
            world.repo.as_path(),
            &[
                "for-each-ref",
                "--format=%(refname)",
                "refs/worktree/cli-git-service/"
            ]
        )
        .trim()
        .starts_with("refs/worktree/cli-git-service/1"),
        "the held commit stays on the scratch branch"
    );
    remove(world.root.as_path());
}

/// Owner's rule "never discard user data":
/// a service killed between its intent and its branch write leaves the batch's commit on the scratch branch,
/// and nothing else names it.
/// The restart that drops the batch keeps that commit on `refs/cli-git/kept/<seq>` and then removes the scratch branch,
/// so no reference of the wrapper keeps objects alive for ever and no commit is lost.
#[test]
fn a_restart_keeps_the_commit_of_a_batch_that_did_not_land_and_removes_its_scratch_branch() {
    let world: World = world("service-land-dropped-scratch");
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    // The kill, at the instant a real service is killed at (`service_fault::FAULT_POINTS`, "after-intent"): the objects are
    //  imported, the intent is written and the process ends before the branch write. A control cannot kill itself and go on,
    //  so the landing ends there instead, which leaves the same files behind.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-ref",
        std::rc::Rc::new(|| panic!("the service was killed before its branch write")),
    );
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return land_batch(&world.context, 1, std::slice::from_ref(&mine));
    }));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(
        killed.is_err(),
        "the landing of the killed service never answered"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert!(
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the intent is open"
    );
    let scratch: String = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/worktree/cli-git-service/",
        ],
    );
    assert!(
        scratch.starts_with("refs/worktree/cli-git-service/1 "),
        "the killed landing left its commit on the scratch branch: {scratch:?}"
    );
    let reports: Vec<RecoveryReport> = recover(&world.context);
    assert!(
        reports.iter().any(|report| {
            return report.seq == 1
                && report.decision == Recovery::Drop
                && report.handled == Handled::Dropped;
        }),
        "the branch never moved, so the restart drops the batch: {reports:?}"
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the dropped batch keeps no intent"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "refs/worktree/cli-git-service/"]
        ),
        "",
        "no scratch branch is left"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept/"]
        ),
        "refs/cli-git/kept/1",
        "the commit of the batch that did not land is kept where the person can find it"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "message of mine",
        "the kept reference holds the batch's own commit"
    );
    // Nothing is lost that only the removed reference held: the kept commit survives a maintenance that drops unreachable objects.
    git(world.repo.as_path(), &["prune", "--expire=now"]);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["cat-file", "-t", "refs/cli-git/kept/1"]
        ),
        "commit",
        "the kept commit is still in the object store after a prune"
    );
    remove(world.root.as_path());
}

/// A landing killed at `after-objects` (`service_fault::FAULT_POINTS`)
/// leaves the batch's commit on `refs/worktree/cli-git-service/<seq>` with nothing that names it:
/// the objects are imported,
/// and no intent was written,
/// so no restart can decide the batch from the branch.
/// The landing records the worktree beside its batch before it imports,
/// so the restart finds that record,
/// keeps the commit the reference holds on `refs/cli-git/kept/<seq>` and only then removes the reference.
#[test]
fn a_restart_keeps_the_commit_of_a_batch_whose_intent_was_never_written_and_removes_its_scratch_branch()
 {
    let world: World = world("service-land-killed-import-scratch");
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "after-objects",
        std::rc::Rc::new(|| panic!("the service was killed between the import and its intent")),
    );
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return land_batch(&world.context, 1, std::slice::from_ref(&mine));
    }));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(
        killed.is_err(),
        "the landing of the killed service never answered"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert!(
        !batch_path(
            world.context.journal.as_path(),
            1,
            crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION
        )
        .exists(),
        "no intent names the batch"
    );
    let scratch: String = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/worktree/cli-git-service/",
        ],
    );
    assert!(
        scratch.starts_with("refs/worktree/cli-git-service/1 "),
        "the killed landing left its commit on the scratch branch: {scratch:?}"
    );
    assert_eq!(
        recover(&world.context),
        Vec::new(),
        "no intent is open, so nothing is settled from the branch"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "refs/worktree/cli-git-service/"]
        ),
        "",
        "no scratch branch is left"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept/"]
        ),
        "refs/cli-git/kept/1",
        "the commit of a batch no record named is kept where the person can find it"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "message of mine",
        "the kept reference holds the batch's own commit"
    );
    // Nothing is lost that only the removed reference held: the kept commit survives a maintenance that drops unreachable objects.
    git(world.repo.as_path(), &["prune", "--expire=now"]);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["cat-file", "-t", "refs/cli-git/kept/1"]
        ),
        "commit",
        "the kept commit is still in the object store after a prune"
    );
    assert!(
        !crate::the_background_commit_helper::landing_commits::service_scratch_ref_marker_of_a_batch::record_path(
            world.context.journal.as_path(),
            1
        )
        .exists(),
        "the record of the batch's scratch reference goes with the reference"
    );
    remove(world.root.as_path());
}

/// The owner's rule "never discard user data":
/// a kept reference that already names another commit is no proof that the commit the scratch branch holds is safe elsewhere,
/// so the restart removes neither the scratch branch nor the record that names it.
#[test]
fn a_kept_reference_that_names_another_commit_leaves_the_scratch_branch_and_its_record() {
    let world: World = world("service-land-killed-import-kept-clash");
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "after-objects",
        std::rc::Rc::new(|| panic!("the service was killed between the import and its intent")),
    );
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return land_batch(&world.context, 1, std::slice::from_ref(&mine));
    }));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(
        killed.is_err(),
        "the landing of the killed service never answered"
    );
    let scratch_before: String = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/worktree/cli-git-service/",
        ],
    );
    let elsewhere: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/cli-git/kept/1", elsewhere.as_str()],
    );
    assert_eq!(recover(&world.context), Vec::new(), "no intent is open");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &[
                "for-each-ref",
                "--format=%(refname) %(objectname)",
                "refs/worktree/cli-git-service/"
            ]
        ),
        scratch_before,
        "a kept reference that names another commit proves nothing about the batch's commit, so the scratch branch stays"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
        elsewhere,
        "and the kept reference is not moved"
    );
    assert!(
        crate::the_background_commit_helper::landing_commits::service_scratch_ref_marker_of_a_batch::record_path(
            world.context.journal.as_path(),
            1
        )
        .exists(),
        "the record stays for the next restart to try again"
    );
    remove(world.root.as_path());
}

/// The ceiling the controls give the lock wait:
/// short,
/// so the control ends in a moment.
const SHORT_CEILING: std::time::Duration = std::time::Duration::from_millis(300);

/// Runs `land_batch_announcing` for `requests` with a ceiling of `SHORT_CEILING`,
/// and returns what it answered and said.
/// The wait ends by itself at that ceiling,
/// so the control reads the ending rather than timing it,
/// and a wait that never ends is the whole run's watchdog to report.
fn land_at_the_ceiling(
    world: &World,
    requests: Vec<CommitRequest>,
) -> (Result<Vec<Outcome>, FailureCode>, Vec<Announce>) {
    let context: LandContext = LandContext {
        git: git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: SHORT_CEILING,
    };
    let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
    let answered = land_batch_announcing(&context, 1, requests.as_slice(), &|note: Announce| {
        said.lock().expect("lock").push(note);
    });
    let heard: Vec<Announce> = said.lock().expect("lock").clone();
    return (answered, heard);
}

/// A foreign lock that keeps `index.lock` past the ceiling:
/// the commit is held before anything moved,
/// the held record names the lock and the branch has not moved,
/// the person's index and the foreign lock stand,
/// the intent stays for the settlement,
///  and a restart while the lock still stands moves nothing.
#[test]
fn a_foreign_index_lock_at_the_ceiling_withdraws_the_commit_and_keeps_it_on_a_side_ref() {
    let world: World = world("service-land-ceiling-withdraws");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let (answered, said) = land_at_the_ceiling(&world, vec![request]);
    assert!(
        matches!(&answered, Ok(outcomes) if matches!(outcomes.as_slice(), [Outcome::Held { .. }])),
        "the commit is held at its ceiling: {answered:?}"
    );
    let scratch: String = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/worktree/cli-git-service/",
        ],
    );
    assert!(
        scratch
            .trim()
            .starts_with("refs/worktree/cli-git-service/1"),
        "the held commit stays on the scratch branch: {scratch:?}"
    );
    let subject: String = git_text(
        world.repo.as_path(),
        &["log", "-1", "--format=%s", scratch.trim()],
    );
    assert_eq!(
        subject, "message of mine",
        "the scratch branch holds the commit that was built"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert!(
        std::fs::read(&lock)
            .expect("the foreign lock stands")
            .starts_with(b"DIRC"),
        "the whole index lock still stands"
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        1,
        "the held batch keeps its intent to land later"
    );
    let texts: Vec<String> = said
        .iter()
        .filter_map(|note| {
            return match note {
                Announce::Waiting(text) | Announce::Holder(text) => Some(text.clone()),
            };
        })
        .collect();
    let ending: String = texts.join("");
    assert!(
        ending.contains("is held") && ending.contains("index.lock"),
        "the held answer and the lock are named: {ending}"
    );
    assert!(
        ending.contains("an owner nothing proves alive"),
        "the blocker is named with its evidence: {ending}"
    );
    let _recovered = recover(&world.context);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "a restart while the lock stands moves nothing"
    );
    remove(world.root.as_path());
}

/// The same with the owner proven alive (Git's lock PID file names this process):
/// the message names it.
#[test]
fn a_proven_holder_at_the_ceiling_is_named_in_the_withdrawal() {
    let world: World = world("service-land-ceiling-proven");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let program_dir: PathBuf = world.root.join("live-holder");
    std::fs::create_dir_all(program_dir.as_path()).expect("holder folder");
    let program: PathBuf = program_dir.join("git");
    // The stand-in is a copy of `/bin/sh` named `git`: a copy of `sleep` named so refuses its unknown program name
    // on Ubuntu 26.04's uutils coreutils. It opens the lock on descriptor 3,
    // says so in one word, and blocks on the pipe this control holds.
    std::fs::copy("/bin/sh", program.as_path()).expect("a copy named git");
    let holds_it: &str = "held";
    let script: String = format!("exec 3< \"$1\"\necho {holds_it}\nread _");
    let mut holder = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new(program.as_path())
            .args(["-c", script.as_str(), "stand-in-git"])
            .arg(lock.as_os_str())
            .current_dir(world.repo.as_path())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null()),
    )
    .expect("a live Git holding the lock");
    let holder_pid: u32 = holder.id();
    // What: wait for the stand-in's word, which it says once the lock is open.
    // Why:  a shell that is slow to start would hold nothing yet when the landing looks for a holder.
    let mut said_by_the_holder: String = String::new();
    let _read: usize = std::io::BufRead::read_line(
        &mut std::io::BufReader::new(holder.stdout.take().expect("the stand-in's output")),
        &mut said_by_the_holder,
    )
    .expect("the stand-in's word");
    assert_eq!(
        said_by_the_holder.trim_end(),
        holds_it,
        "the stand-in holds the lock before the landing looks"
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.repo.join(".git/index").as_path()),
        format!("pid {holder_pid}\n"),
    )
    .expect("PID file");
    let (answered, said) = land_at_the_ceiling(&world, vec![request]);
    assert!(
        matches!(&answered, Ok(outcomes) if matches!(outcomes.as_slice(), [Outcome::Held { .. }])),
        "the commit is held at its ceiling: {answered:?}"
    );
    let texts: Vec<String> = said
        .iter()
        .filter_map(|note| {
            return match note {
                Announce::Waiting(text) | Announce::Holder(text) => Some(text.clone()),
            };
        })
        .collect();
    let ending: String = texts.join("");
    assert!(
        ending.contains(format!("PID {holder_pid}").as_str()) && ending.contains("still held"),
        "{ending}"
    );
    holder.kill().expect("holder ends");
    let _waited = wait_within(holder, A_CHILD_ENDS_WITHIN);
    remove(world.root.as_path());
}

/// The ceiling the controls give the steps that have one:
/// short,
/// so a control that needs a step ended ends it in moments.
const SHORT_STEP_CEILING: std::time::Duration = std::time::Duration::from_secs(3);

/// A Git whose reference update of the landing (`update-ref --stdin`) is slow but ends:
/// it waits `seconds`,
/// then does what the real one does.
/// Finite on purpose,
/// so a control that finds the update ended early or never fails in moments and never hangs.
fn late_reference_git(
    world: &World,
    seconds: u64,
) -> PathBuf {
    let program: PathBuf = world.root.join("late-update-ref-git");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" update-ref --stdin \"*) sleep {seconds}; exec '{real}' \"$@\";;\n  *) exec '{real}' \"$@\";;\nesac\n",
        real = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    std::fs::write(&program, script).expect("script");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return program;
}

/// Owner,
/// 2026-11-04:
/// "Never cut a branch write (Recommended)".
/// A branch write that outlasts the ceiling the other steps have is not ended:
/// the update finishes,
/// the commit is on the branch,
/// the answer is `Landed`,
/// and nothing was ended,
/// kept on a side ref or withdrawn.
/// The control shortens the ceiling of the steps that have one to a few seconds and delays the update past it.
#[test]
fn a_branch_write_that_outlasts_the_step_ceiling_is_not_ended() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-branch-write-not-ended");
        let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
        let mut context: LandContext = LandContext {
            git: git_context(),
            journal: world.context.journal.clone(),
            on_objects_written: None,
            lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
        };
        // The write outlasts the bound of its class and the extra wait together (3 s and 1 s against 6 s), and runs on the landing
        // thread, which waits for it without a bound; a command that left it running would have given up at 4 s.
        context.git.real_git = late_reference_git(&world, SHORT_STEP_CEILING.as_secs() * 2);
        // What: the board this landing's words would read, and the record that says this run is a landing.
        // Why:  the bound a step gets is read from the run's own record, so the control puts the landing's folder there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const board = LandingBoard.new(world.root.join('busy-journal'), NEVER_ENDED_STEP_SLOW_AFTER);
        // context.git.stepRecord = CurrentStepRecord.inTheLandingAt(board.directory);
        // ```
        let board: std::sync::Arc<crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard> =
            crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard::new(
                world.root.join("busy-journal"),
                crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::NEVER_ENDED_STEP_SLOW_AFTER,
            );
        context.git.step_record =
            crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::in_the_landing_at(
                board.directory.clone(),
            );
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::EXTRA_WAIT_FOR_THIS_THREAD.with(|cell| {
            cell.set(Some(std::time::Duration::from_secs(1)));
        });
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(
            |cell| {
                cell.set(Some(SHORT_STEP_CEILING));
            },
        );
        let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
        let answered = land_batch_announcing(&context, 1, &[request], &|note: Announce| {
            said.lock().expect("lock").push(note);
        });
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(
            |cell| {
                cell.set(None);
            },
        );
        let outcomes = answered.expect("the branch write was waited for, so the commit landed");
        let Outcome::Landed {
            commit,
        } = &outcomes[0]
        else {
            panic!("{outcomes:?}")
        };
        assert_eq!(
            &git_text(world.repo.as_path(), &["rev-parse", "refs/heads/main"]),
            commit,
            "the branch is at the commit the answer names"
        );
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["for-each-ref", "refs/cli-git/kept/"]
            ),
            "",
            "nothing was kept on a side ref: nothing was withdrawn"
        );
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["for-each-ref", "refs/worktree/cli-git-service/"]
            ),
            "",
            "the scratch branch is gone"
        );
        assert_eq!(
            list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
            0
        );
        assert!(
            said.lock().expect("lock").iter().all(|note| {
                return !matches!(note, Announce::Waiting(text) if text.contains("was not made"));
            }),
            "no step was ended"
        );
        remove(world.root.as_path());
    });
}

/// A Git whose `subcommand` never returns and whose other commands are the real one's.
fn git_that_hangs_on(
    world: &World,
    subcommand: &str,
) -> PathBuf {
    let program: PathBuf = world.root.join(format!("hang-on-{subcommand}-git"));
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" {subcommand} \"*) sleep 600;;\n  *) exec '{}' \"$@\";;\nesac\n",
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    std::fs::write(&program, script).expect("script");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return program;
}

/// A read step of the landing that never returns is ended at its ceiling,
/// though it shows no fault:
/// the landing ends with the step named,
/// nothing moved,
/// no intent is open,
/// and the clients are told that this commit was not made.
#[test]
fn a_read_step_ended_at_its_ceiling_ends_the_landing_with_the_step_named() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-read-ceiling");
        let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
        let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
        let mut context: LandContext = LandContext {
            git: git_context(),
            journal: world.context.journal.clone(),
            on_objects_written: None,
            lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
        };
        context.git.real_git = git_that_hangs_on(&world, "rev-parse");
        // The landing reads the branch in process when it can, which starts no Git to hang; the readers are off here so that the step
        //  under test is the one that starts Git.
        context
            .git
            .overlay
            .extend(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off());
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(
            |cell| {
                cell.set(Some(SHORT_STEP_CEILING));
            },
        );
        let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
        let answered = land_batch_announcing(&context, 1, &[request], &|note: Announce| {
            said.lock().expect("lock").push(note);
        });
        crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(
            |cell| {
                cell.set(None);
            },
        );
        assert_eq!(answered, Err(FailureCode::StepTooSlow));
        assert_eq!(git_text(world.repo.as_path(), &["rev-parse", "HEAD"]), head);
        assert_eq!(
            list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
            0
        );
        let line: String = said
            .lock()
            .expect("lock")
            .iter()
            .filter_map(|note| {
                return if let Announce::Waiting(text) = note {
                    Some(text.clone())
                } else {
                    None
                };
            })
            .collect::<Vec<String>>()
            .join("");
        assert!(
            line.contains("rev-parse") && line.contains("was not made"),
            "{line}"
        );
        remove(world.root.as_path());
    });
}

/// The hold is measured from the placement of the lock to its release,
/// so it covers the branch move and the index build and nothing before them.
#[test]
fn the_hold_covers_the_branch_move_and_the_index_build() {
    let world: World = world("service-land-hold");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let mut timing: LandTiming = LandTiming::default();
    land_batch_timed(&world.context, 1, &[request], &|_| {}, &mut timing).expect("landed");
    assert!(
        timing.hold >= timing.ref_update + timing.index_update,
        "{timing:?}"
    );
    assert!(timing.hold > std::time::Duration::ZERO, "{timing:?}");
    remove(world.root.as_path());
}

/// Requests of different branches or repositories cannot share a batch.
#[test]
fn a_mixed_batch_is_refused() {
    let world: World = world("service-land-mixed");
    let one: CommitRequest = request(&world, "one", "one.txt", "1\n");
    let mut other: CommitRequest = request(&world, "two", "two.txt", "2\n");
    other.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/other");
    assert_eq!(
        land_batch(&world.context, 1, &[one, other]),
        Err(FailureCode::Rejected)
    );
    assert_eq!(
        land_batch(&world.context, 2, &[]),
        Err(FailureCode::Rejected)
    );
    remove(world.root.as_path());
}

/// A restart finishes a batch whose branch moved but whose index update was lost,
/// drops one whose branch never moved,
///  and removes a torn one;
/// the finished batch's identities are remembered.
#[test]
fn a_restart_finishes_drops_and_removes_what_a_kill_left() {
    let world: World = world("service-land-recover");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    // The index update was lost after the branch moved: the index shows the file as reverted.
    land_with_failed_index(&world, 1, &[landed]);
    let new: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(new, base);
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"])
            .lines()
            .count(),
        2,
        "staged deletion and untracked file"
    );
    let mut never: Intent = parse_intent(
        std::fs::read_to_string(batch_path(
            world.context.journal.as_path(),
            1,
            OPEN_EXTENSION,
        ))
        .expect("read")
        .as_str(),
    )
    .expect("parse");
    never.seq = 2;
    never.old = new.clone();
    never.new = "f".repeat(40);
    crate::the_background_commit_helper::landing_commits::service_journal::write_intent(
        world.context.journal.as_path(),
        &never,
    )
    .expect("second intent");
    std::fs::write(
        batch_path(world.context.journal.as_path(), 3, OPEN_EXTENSION),
        "seq=3\nrepos",
    )
    .expect("torn");
    let mut reports: Vec<RecoveryReport> = Vec::new();
    let entries: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            reports = recover(&world.context);
        });
    let by_seq: Vec<(u64, Recovery)> = reports
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert!(by_seq.contains(&(1, Recovery::Finish)), "{by_seq:?}");
    assert!(by_seq.contains(&(2, Recovery::Drop)), "{by_seq:?}");
    // The second batch names a commit that is no object, so its kept ref cannot be written, and Git's own words say why; the
    //  third is a record this build cannot read, which is kept and named rather than destroyed.
    let failures: Vec<&crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> = entries
        .iter()
        .filter(|entry| {
            return entry.priority
                == crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority::Error;
        })
        .collect();
    assert_eq!(failures.len(), 2, "{entries:?}");
    assert!(
        failures.iter().any(|failure| {
            return failure.message.contains("refs/cli-git/kept/2")
                && failure.message.contains("fatal:");
        }),
        "Git's words are logged: {entries:?}"
    );
    assert!(
        failures.iter().any(|failure| {
            return failure.message.contains("batch 3")
                && failure.message.contains("cannot be read")
                && failure.message.contains("kept");
        }),
        "the unreadable record is named and kept: {entries:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing again"
    );
    assert!(
        crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::landed_commits(
            world.context.journal.as_path()
        )
        .contains_key("landed")
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        1,
        "the record that cannot be read is left for a person, and no other intent is"
    );
    remove(world.root.as_path());
}

/// A batch whose branch never moved keeps its commit on `refs/cli-git/kept/<number>` when a restart drops its intent.
/// This is the shape a stop of the service leaves when the branch write outlasts the stop bound:
///  the stop never cuts that write,
/// the service ends inside it,
/// so the landing cannot unwind and keep the commit itself,
/// the branch stands where it was,
/// the commit is on the landing's scratch branch,
/// and the intent is open (`a_stop_during_a_hung_branch_write_ends_the_service_within_the_bound_and_keeps_the_commit_on_its_side_ref`).
/// The restart keeps that commit on the ref the wrapper names,
/// and only then removes the scratch branch the killed landing left
/// (`service_scratch_ref_of_a_dropped_batch.rs`),
/// so no commit is lost and no reference of the wrapper pins objects for ever.
#[test]
fn a_restart_keeps_the_commit_of_a_batch_whose_branch_never_moved_on_a_kept_ref() {
    let world: World = world("service-land-recover-kept");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let stopped: CommitRequest = request(&world, "stopped", "stopped.txt", "stopped\n");
    let outcomes: Vec<Outcome> =
        land_batch(&world.context, 1, &[stopped]).expect("the batch lands");
    let built: String = match &outcomes[0] {
        Outcome::Landed {
            commit,
        } => commit.clone(),
        other => panic!("{other:?}"),
    };
    // The branch writes only at the end of its transaction, which also deletes the scratch branch: a kill inside it
    //  leaves the branch where it was and the commit on the scratch branch, with the intent already written.
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", base.as_str()],
    );
    git(
        world.repo.as_path(),
        &[
            "update-ref",
            "refs/worktree/cli-git-service/1",
            built.as_str(),
        ],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    std::fs::rename(
        &done,
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION),
    )
    .expect("the intent is open again");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-parse", "refs/worktree/cli-git-service/1"]
        ),
        built,
        "the commit is on the scratch branch the landing made"
    );
    let reports: Vec<RecoveryReport> = recover(&world.context);
    let by_seq: Vec<(u64, Recovery)> = reports
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(
        by_seq,
        vec![(1, Recovery::Drop)],
        "nothing landed, so nothing lands later"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
        built,
        "the commit is kept on the ref the wrapper names"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "message of stopped"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &[
                "for-each-ref",
                "--format=%(refname)",
                "refs/worktree/cli-git-service/"
            ]
        ),
        "",
        "the scratch branch goes once its commit is kept"
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the intent is gone"
    );
    // Nothing the removed reference held is lost: the kept commit outlives a maintenance that drops unreachable objects.
    git(world.repo.as_path(), &["prune", "--expire=now"]);
    assert_eq!(
        git_text(world.repo.as_path(), &["cat-file", "-t", built.as_str()]),
        "commit",
        "the kept commit is still in the object store after a prune"
    );
    remove(world.root.as_path());
}

/// A restart keeps a batch's commit under its number only where nothing is kept there yet:
/// a kept ref that already names another commit is another batch's work,
/// so the restart leaves it,
/// leaves the scratch branch that holds the dropped commit as it is,
/// and says both.
#[test]
fn a_restart_does_not_replace_a_kept_ref_that_names_another_commit() {
    let world: World = world("service-land-recover-kept-collision");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let stopped: CommitRequest = request(&world, "stopped", "stopped.txt", "stopped\n");
    let outcomes: Vec<Outcome> =
        land_batch(&world.context, 1, &[stopped]).expect("the batch lands");
    let built: String = match &outcomes[0] {
        Outcome::Landed {
            commit,
        } => commit.clone(),
        other => panic!("{other:?}"),
    };
    // A commit an earlier batch was kept under: the same number, another commit.
    let other: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            base.as_str(),
            "-m",
            "kept from another batch",
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", base.as_str()],
    );
    git(
        world.repo.as_path(),
        &[
            "update-ref",
            "refs/worktree/cli-git-service/1",
            built.as_str(),
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "refs/cli-git/kept/1", other.as_str()],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    std::fs::rename(
        &done,
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION),
    )
    .expect("the intent is open again");
    let reports: Vec<RecoveryReport> = recover(&world.context);
    let by_seq: Vec<(u64, Recovery)> = reports
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(
        by_seq,
        vec![(1, Recovery::Drop)],
        "nothing landed, so nothing lands later"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
        other,
        "the commit kept under this number is not replaced"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-parse", "refs/worktree/cli-git-service/1"]
        ),
        built,
        "the scratch branch keeps the commit nothing else holds"
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the intent is gone"
    );
    remove(world.root.as_path());
}

/// A batch that lands a commit Git built makes no scratch branch:
/// the commit is written by the client's own `git commit`,
/// and the landing's transaction only moves the branch.
/// A stop inside that branch write therefore leaves the commit on no ref at all,
/// and the restart that drops the batch keeps it on `refs/cli-git/kept/<number>`:
/// without that,
/// only `git fsck` would find it,
/// and only until maintenance prunes it.
#[test]
fn a_restart_keeps_a_commit_git_built_that_landed_no_ref_on_a_kept_ref() {
    let world: World = world("service-land-recover-kept-built");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let built: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            base.as_str(),
            "-m",
            "the stopped built commit",
        ],
    );
    let mut stopped: CommitRequest = request(&world, "built", "built.txt", "built\n");
    stopped.commit = Some(built.clone());
    stopped.changes = Vec::new();
    let outcomes: Vec<Outcome> =
        land_batch(&world.context, 1, &[stopped]).expect("the commit Git built lands");
    assert_eq!(
        outcomes,
        vec![Outcome::Landed {
            commit: built.clone()
        }]
    );
    // The kill inside the branch write: the branch where it was, the intent open, and no scratch branch ever made.
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", base.as_str()],
    );
    let scratch: String = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/worktree/cli-git-service",
        ],
    );
    assert_eq!(
        scratch, "",
        "a commit Git built is on no ref while it lands"
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    std::fs::rename(
        &done,
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION),
    )
    .expect("the intent is open again");
    let reports: Vec<RecoveryReport> = recover(&world.context);
    let by_seq: Vec<(u64, Recovery)> = reports
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(
        by_seq,
        vec![(1, Recovery::Drop)],
        "nothing of the batch is on the branch"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
        built,
        "the commit Git built is kept on the ref the wrapper names"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "the stopped built commit"
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the intent is gone"
    );
    remove(world.root.as_path());
}

/// An instance takes over the open batches of its own worktree even when the batch used an index outside the Git
///  directory (`GIT_INDEX_FILE`):
/// the worktree is named by the Git directory the request carried,
/// not by the index's parent.
#[test]
fn an_instance_recovers_a_batch_that_used_an_index_outside_its_git_directory() {
    let world: World = world("service-land-recover-alternate");
    let mut landed: CommitRequest = request(&world, "alternate", "alternate.txt", "alternate\n");
    landed.index = world.root.join("alternate.index");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    std::fs::rename(
        &done,
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION),
    )
    .expect("reopen");
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            world.repo.join(".git").as_path(),
        );
    let by_seq: Vec<(u64, Recovery)> = recover_instance(&world.context, instance.as_str())
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(
        by_seq,
        vec![(1, Recovery::Finish)],
        "the worktree's own instance found the batch"
    );
    remove(world.root.as_path());
}

/// A batch written before the intent named its Git directory is still found by its repository.
#[test]
fn an_intent_without_a_git_directory_is_found_by_its_repository() {
    let world: World = world("service-land-recover-older");
    let landed: CommitRequest = request(&world, "older", "older.txt", "older\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    let text: String = std::fs::read_to_string(&done).expect("read");
    let older: String = text
        .lines()
        .filter(|line| {
            return !line.starts_with("gitdir=");
        })
        .collect::<Vec<&str>>()
        .join("\n")
        + "\n";
    std::fs::write(&open, older).expect("older intent");
    std::fs::remove_file(&done).expect("reopen");
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            world.repo.join(".git").as_path(),
        );
    let by_seq: Vec<(u64, Recovery)> = recover_instance(&world.context, instance.as_str())
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(by_seq, vec![(1, Recovery::Finish)]);
    remove(world.root.as_path());
}

/// A batch written before the intent named its Git directory,
/// with an index outside it,
/// is still found by its repository:
///  the directory the index sits in is not the worktree's Git directory.
#[test]
fn an_older_intent_with_an_index_outside_its_git_directory_is_found_by_its_repository() {
    let world: World = world("service-land-recover-older-alternate");
    let mut landed: CommitRequest =
        request(&world, "older-alternate", "older-alternate.txt", "older\n");
    landed.index = world.root.join("alternate.index");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    let text: String = std::fs::read_to_string(&done).expect("read");
    let older: String = text
        .lines()
        .filter(|line| {
            return !line.starts_with("gitdir=");
        })
        .collect::<Vec<&str>>()
        .join("\n")
        + "\n";
    std::fs::write(&open, older).expect("older intent");
    std::fs::remove_file(&done).expect("reopen");
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            world.repo.join(".git").as_path(),
        );
    let by_seq: Vec<(u64, Recovery)> = recover_instance(&world.context, instance.as_str())
        .iter()
        .map(|report| {
            return (report.seq, report.decision);
        })
        .collect();
    assert_eq!(
        by_seq,
        vec![(1, Recovery::Finish)],
        "the worktree's own instance found the older batch"
    );
    remove(world.root.as_path());
}

/// A merge conclusion has the branch tip first and the merged commits after it:
/// the extra parents are allowed,
/// and the index takes the commit's paths from the repository,
/// not from a list in the request.
#[test]
fn a_commit_git_built_with_extra_parents_lands_and_updates_the_index_from_the_repository() {
    let world: World = world("service-land-built-merge");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["checkout", "--quiet", "-b", "side"]);
    std::fs::write(world.repo.join("side.txt"), "side\n").expect("side");
    git(world.repo.as_path(), &["add", "side.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side"],
    );
    let side: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["checkout", "--quiet", "main"]);
    let mut merged: CommitRequest =
        built_request(&world, "merge", "side.txt", &[base.as_str(), side.as_str()]);
    merged.changes = Vec::new();
    let commit: String = merged.commit.clone().unwrap_or_default();
    assert_eq!(
        land_batch(&world.context, 1, &[merged]).expect("landed"),
        vec![Outcome::Landed {
            commit: commit.clone()
        }]
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-list", "--parents", "--max-count=1", "HEAD"]
        ),
        format!("{commit} {base} {side}")
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["diff", "--cached", "--name-status"]),
        "",
        "the index shows the commit"
    );
    remove(world.root.as_path());
}

/// A commit whose first parent is not the branch tip is refused whatever else it has.
#[test]
fn a_commit_git_built_whose_first_parent_is_not_the_tip_is_refused_even_with_the_tip_as_a_later_parent()
 {
    let world: World = world("service-land-built-first-parent");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=other"],
    );
    let other: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut wrong_order: CommitRequest = built_request(
        &world,
        "order",
        "order.txt",
        &[base.as_str(), other.as_str()],
    );
    wrong_order.base = other.clone();
    assert_eq!(
        land_batch(&world.context, 1, &[wrong_order]),
        Err(FailureCode::Rejected)
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        other
    );
    remove(world.root.as_path());
}

/// A branch that does not exist yet is prepared against the all-zero name:
/// the commit has no parent and lands only while the branch is still absent.
#[test]
fn a_commit_on_a_branch_that_does_not_exist_lands_once_and_never_over_a_branch_that_appeared() {
    let world: World = world("service-land-unborn");
    let zero: String = "0".repeat(40);
    let mut first: CommitRequest = built_request(&world, "root", "root.txt", &[]);
    first.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/fresh");
    first.base = zero;
    let commit: String = first.commit.clone().unwrap_or_default();
    let mut raced: CommitRequest = first.clone();
    raced.id = String::from("raced");
    let mut with_parent: CommitRequest = first.clone();
    with_parent.id = String::from("parent");
    with_parent.commit = built_request(&world, "child", "child.txt", &[commit.as_str()]).commit;
    // The worktree is on the branch that does not exist yet, as it is after `git switch --orphan` or in a new repository.
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/fresh"],
    );
    assert_eq!(
        land_batch(&world.context, 1, &[with_parent]),
        Err(FailureCode::Rejected),
        "a root commit has no parent"
    );
    assert_eq!(
        land_batch(&world.context, 2, &[first]).expect("landed"),
        vec![Outcome::Landed {
            commit: commit.clone()
        }]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/heads/fresh"]),
        commit
    );
    assert_eq!(
        land_batch(&world.context, 3, &[raced]).expect("answered"),
        vec![Outcome::BranchMoved],
        "the branch exists now"
    );
    remove(world.root.as_path());
}

/// A detached head is moved as `HEAD` itself,
/// only while it is at the base,
/// and never moves a branch it became.
#[test]
fn a_detached_head_is_moved_by_a_compare_that_does_not_follow_a_branch() {
    let world: World = world("service-land-detached");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let mut built: CommitRequest = built_request(&world, "loose", "loose.txt", &[base.as_str()]);
    built.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let commit: String = built.commit.clone().unwrap_or_default();
    // The head became a branch after the commit was prepared: the compare fails and the branch stays where it was.
    git(world.repo.as_path(), &["checkout", "--quiet", "main"]);
    assert_eq!(
        land_batch(&world.context, 1, &[built.clone()]).expect("answered"),
        vec![Outcome::BranchMoved],
        "a head that became a branch is not landed on"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        base,
        "the branch did not move"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["symbolic-ref", "HEAD"]),
        "refs/heads/main",
        "the head still names the branch"
    );
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let outcomes = land_batch(&world.context, 2, &[built]).expect("landed");
    assert_eq!(
        outcomes,
        vec![Outcome::Landed {
            commit: commit.clone()
        }]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        commit
    );
    assert!(
        !git_output(world.repo.as_path(), &["symbolic-ref", "--quiet", "HEAD"])
            .status
            .success(),
        "the head is still detached"
    );
    assert_eq!(git_text(world.repo.as_path(), &["rev-parse", "main"]), base);
    remove(world.root.as_path());
}

/// What a landing leaves of the index lock,
/// and of the branch and the index,
/// after it refused:
/// nothing at all.
fn assert_nothing_changed(
    world: &World,
    branch: &str,
    expected_tip: &str,
    index_before: &[u8],
    what: &str,
) {
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", branch]),
        expected_tip,
        "{what}: the branch did not move"
    );
    assert_eq!(
        std::fs::read(world.repo.join(".git/index")).expect("index"),
        index_before,
        "{what}: the index is as it was"
    );
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "{what}: no index lock is left"
    );
}

/// A commit prepared on a branch is not landed once the worktree's head names another branch:
/// the branch,
/// the index and the other branch stay as they are,
/// and every request of the batch is told the branch moved.
#[test]
fn a_commit_is_not_landed_once_the_worktree_switched_to_another_branch() {
    let world: World = world("service-land-switched");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=side work"],
    );
    let side_tip: String = git_text(world.repo.as_path(), &["rev-parse", "side"]);
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    let batch: Vec<CommitRequest> = ["one", "two"]
        .iter()
        .map(|id| {
            return request(&world, id, format!("{id}.txt").as_str(), "x\n");
        })
        .collect();
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--force", "side"],
    );
    let index_before: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("index");
    let outcomes = land_batch(&world.context, 1, &batch).expect("answered");
    assert_eq!(
        outcomes,
        vec![Outcome::BranchMoved, Outcome::BranchMoved],
        "each request is answered"
    );
    assert_nothing_changed(
        &world,
        "main",
        base.as_str(),
        index_before.as_slice(),
        "main",
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "side"]),
        side_tip,
        "the branch switched to did not move"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["symbolic-ref", "HEAD"]),
        "refs/heads/side"
    );
    remove(world.root.as_path());
}

/// A worktree whose head went back to the branch lands the commit:
/// the check refuses a switch,
/// not a branch.
#[test]
fn a_commit_lands_when_the_worktree_is_on_its_branch() {
    let world: World = world("service-land-on-branch");
    git(world.repo.as_path(), &["branch", "side"]);
    git(world.repo.as_path(), &["switch", "--quiet", "side"]);
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    let sent: CommitRequest = request(&world, "back", "back.txt", "x\n");
    let outcomes = land_batch(&world.context, 1, &[sent]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{:?}",
        outcomes[0]
    );
    remove(world.root.as_path());
}

/// A linked worktree keeps its head in its own Git directory:
/// a switch there is found,
/// and a worktree still on its branch lands.
#[test]
fn a_linked_worktrees_head_is_read_from_its_own_git_directory() {
    let world: World = world("service-land-linked");
    let linked: PathBuf = world.root.join("linked");
    git(
        world.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "wt",
            linked.to_str().expect("UTF-8"),
        ],
    );
    git(world.repo.as_path(), &["branch", "other"]);
    let git_dir: PathBuf = world.repo.join(".git/worktrees/linked");
    let linked_request = |id: &str| -> CommitRequest {
        std::fs::write(linked.join(format!("{id}.txt")), "x\n").expect("write");
        let blob: String = git_text(
            linked.as_path(),
            &["hash-object", "-w", "--", format!("{id}.txt").as_str()],
        );
        return CommitRequest {
            repository: linked.clone(),
            reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/wt"),
            base: git_text(linked.as_path(), &["rev-parse", "HEAD"]),
            changes: vec![Change {
                path: PathBuf::from(format!("{id}.txt")),
                mode: ALLOWED_MODES[0],
                blob: Some(blob),
            }],
            git_dir: git_dir.clone(),
            index: git_dir.join("index"),
            programs: None,
            ..request(&world, id, "unused.txt", "x\n")
        };
    };
    let on_branch: CommitRequest = linked_request("kept");
    let outcomes = land_batch(&world.context, 1, &[on_branch]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{:?}",
        outcomes[0]
    );
    let switched: CommitRequest = linked_request("lost");
    let wt_tip: String = git_text(linked.as_path(), &["rev-parse", "refs/heads/wt"]);
    git(linked.as_path(), &["switch", "--quiet", "--force", "other"]);
    let refused = land_batch(&world.context, 2, &[switched]).expect("answered");
    assert_eq!(refused, vec![Outcome::BranchMoved]);
    assert_eq!(
        git_text(linked.as_path(), &["rev-parse", "refs/heads/wt"]),
        wt_tip,
        "the linked worktree's branch did not move"
    );
    remove(world.root.as_path());
}

/// A repository that keeps its references in reftable tables has only a placeholder in `HEAD`,
/// and the switch is found anyway.
#[test]
fn a_switch_is_found_in_a_reftable_repository() {
    let root: PathBuf = fixture("service-land-reftable");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("repository directory");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--ref-format=reftable",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir(&journal).expect("journal");
    let world: World = World {
        root: root.clone(),
        repo: repo.clone(),
        context: LandContext {
            git: git_context(),
            journal,
            on_objects_written: None,
            lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
        },
    };
    git(repo.as_path(), &["branch", "side"]);
    let on_branch: CommitRequest = request(&world, "kept", "kept.txt", "x\n");
    let outcomes = land_batch(&world.context, 1, &[on_branch]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{:?}",
        outcomes[0]
    );
    let switched: CommitRequest = request(&world, "lost", "lost.txt", "x\n");
    let tip: String = git_text(repo.as_path(), &["rev-parse", "main"]);
    git(repo.as_path(), &["switch", "--quiet", "--force", "side"]);
    let refused = land_batch(&world.context, 2, &[switched]).expect("answered");
    assert_eq!(refused, vec![Outcome::BranchMoved]);
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "main"]),
        tip,
        "the branch did not move"
    );
    remove(root.as_path());
}

/// Removes the unreferenced objects the way `git gc --prune=now` does,
/// between a request's preparation and its landing.
fn prune_now(world: &World) {
    git(world.repo.as_path(), &["prune", "--expire=now"]);
}

/// What a landing that found the prepared content gone leaves of the repository:
/// the branch where it was,
/// no index lock,
/// and no crash report of the program that imports the objects.
fn assert_refused_cleanly(
    world: &World,
    base: &str,
    what: &str,
) {
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        base,
        "{what}: the branch did not move"
    );
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "{what}: no index lock is left"
    );
    let reports: Vec<String> = std::fs::read_dir(world.repo.join(".git"))
        .expect("git directory")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .filter(|name| {
            return name.starts_with("fast_import_crash");
        })
        .collect();
    assert!(reports.is_empty(), "{what}: left {reports:?}");
}

/// A blob the request names that `git gc --prune=now` removed after the preparation is found before anything is imported,
/// and the landing answers that it could not be done,
/// so the client prepares the commit again.
#[test]
fn a_request_whose_blob_was_pruned_is_refused_before_anything_is_imported() {
    let world: World = world("service-land-pruned-blob");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let sent: CommitRequest = request(&world, "pruned", "pruned.txt", "x\n");
    prune_now(&world);
    assert_eq!(
        land_batch(&world.context, 1, &[sent]),
        Err(FailureCode::Unavailable)
    );
    assert_refused_cleanly(&world, base.as_str(), "blob");
    remove(world.root.as_path());
}

/// An amend whose tree was removed is refused the same way.
#[test]
fn an_amend_whose_tree_was_pruned_is_refused_before_anything_is_imported() {
    let world: World = world("service-land-pruned-tree");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut amend: CommitRequest = request(&world, "amend", "amend.txt", "x\n");
    git(world.repo.as_path(), &["add", "--", "amend.txt"]);
    amend.tree = Some(git_text(world.repo.as_path(), &["write-tree"]));
    git(world.repo.as_path(), &["reset", "--quiet"]);
    amend.amend = true;
    amend.changes = Vec::new();
    prune_now(&world);
    assert_eq!(
        land_batch(&world.context, 1, &[amend]),
        Err(FailureCode::Unavailable)
    );
    assert_refused_cleanly(&world, base.as_str(), "tree");
    remove(world.root.as_path());
}

/// A commit Git built that was removed whole is the removal of prepared content,
/// not a request the service refuses as unsafe.
#[test]
fn a_built_commit_that_was_pruned_is_unavailable_not_refused() {
    let world: World = world("service-land-pruned-commit");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "typed", "typed.txt", &[base.as_str()]);
    prune_now(&world);
    assert_eq!(
        land_batch(&world.context, 1, &[built]),
        Err(FailureCode::Unavailable)
    );
    assert_refused_cleanly(&world, base.as_str(), "commit");
    remove(world.root.as_path());
}

/// A commit Git built whose commit object survived but whose blob did not (a prune that was still deleting) is never put on the
///  branch:
/// Git moves a branch to a commit without looking at what the commit holds.
#[test]
fn a_built_commit_with_a_missing_blob_is_never_put_on_the_branch() {
    let world: World = world("service-land-partly-pruned");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "typed", "typed.txt", &[base.as_str()]);
    let blob: String = git_text(
        world.repo.as_path(),
        &[
            "rev-parse",
            "--verify",
            format!("{}:typed.txt", built.commit.clone().unwrap_or_default()).as_str(),
        ],
    );
    std::fs::remove_file(
        world
            .repo
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]),
    )
    .expect("the blob is loose");
    assert_eq!(
        land_batch(&world.context, 1, &[built]),
        Err(FailureCode::Unavailable)
    );
    assert_refused_cleanly(&world, base.as_str(), "partial");
    remove(world.root.as_path());
}

/// The marks `fast-import` exports name each commit of a batch by its number from one:
/// a number outside the batch is ignored
/// and never indexes past the batch,
/// and a batch with a commit that has no mark has no answer.
#[test]
fn marks_outside_the_batch_are_ignored_and_a_missing_mark_is_no_answer() {
    let first: String = "a".repeat(40);
    let second: String = "b".repeat(40);
    let stray: String = "c".repeat(40);
    let exact: String = format!(":1 {first}\n:2 {second}\n");
    assert_eq!(
        commits_from_marks(exact.as_str(), 2),
        Some(vec![first.clone(), second.clone()])
    );
    let with_strays: String = format!(":0 {stray}\n:1 {first}\n:3 {stray}\n:2 {second}\n");
    assert_eq!(
        commits_from_marks(with_strays.as_str(), 2),
        Some(vec![first.clone(), second])
    );
    let one_mark: String = format!(":1 {first}\n");
    assert_eq!(commits_from_marks(one_mark.as_str(), 2), None);
}

/// What:
///  The starts of a landing for each way a commit is made:
/// the objects Git imports for a request,
/// and the connectivity check of a commit Git built.
/// Why:
///   The owner's rule is that no Git start of the wrapper or the service gets `--quiet` or `-q`.
/// (The check is started only where the object store cannot show the history,
/// which the control arranges with a graft file.)
/// The import carried it
///  (`fast-import`,
/// whose `--quiet` Git 2.56.0 `builtin/fast-import.c` reads as the end of the `--stats` report) and so did
///  the check (`rev-list --objects`,
/// whose option `builtin/rev-list.c` reads as "list nothing" after the same missing-object check).
/// The control lands both and looks at both starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await landBatch(recordingGit, 1, [request]); await landBatch(recordingGit, 2, [built]);
/// expect(startsOf('fast-import')).toHaveLength(1); expect(startsOf('rev-list --objects')).toHaveLength(1); expect(quietStarts()).toEqual([]);
/// ```
#[test]
fn the_import_and_the_connectivity_check_of_a_landing_start_without_quiet() {
    let mut world: World = world("service-land-no-quiet");
    let (mut recording, log) =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(
            world.root.as_path(),
        );
    // The import hands its stream on standard input, which a request makes in the common directory.
    recording.common_dir = Some(world.repo.join(".git"));
    world.context.git = recording;
    let imported: CommitRequest = request(&world, "imported", "imported.txt", "imported\n");
    land_batch(&world.context, 1, &[imported]).expect("landed");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "built", "built.txt", &[base.as_str()]);
    // The object store answers the checks of an ordinary commit Git built without a start (`service_built_checks.rs`); a graft file
    //  makes the store decline, so the check this control looks at is started, as it is wherever the store cannot show the history.
    std::fs::create_dir_all(world.repo.join(".git/info")).expect("info");
    std::fs::write(world.repo.join(".git/info/grafts"), "").expect("an empty graft file");
    land_batch(&world.context, 2, &[built]).expect("landed");
    let starts: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        );
    let named = |word: &str| -> usize {
        return starts
            .iter()
            .filter(|start| {
                return start.split(' ').any(|argument| {
                    return argument == word;
                });
            })
            .count();
    };
    assert_eq!(
        named("fast-import"),
        1,
        "one import, for the request: {starts:?}"
    );
    assert_eq!(
        named("--objects"),
        1,
        "one connectivity check (rev-list --objects), for the commit Git built: {starts:?}"
    );
    assert_eq!(
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::quiet_starts(
            log.as_path()
        ),
        Vec::<String>::new(),
        "no start carries --quiet or -q"
    );
    remove(world.root.as_path());
}

/// What:
///  A request that changes a file whose name is not text,
/// prepared against the branch as it is now.
/// Why:
///  Its name has to reach the service as the bytes Git listed,
/// so the helper takes the name as a path and not as text.
fn request_of_a_name_that_is_not_text(
    world: &World,
    id: &str,
) -> (CommitRequest, PathBuf) {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let name: PathBuf = PathBuf::from(OsStr::from_bytes(b"caf\xff.txt"));
    let file: PathBuf = world.repo.join(name.as_path());
    std::fs::write(&file, "x\n").expect("write");
    let arguments: Vec<&OsStr> = vec![
        OsStr::new("hash-object"),
        OsStr::new("-w"),
        OsStr::new("--"),
        name.as_os_str(),
    ];
    let object: String = git_text(world.repo.as_path(), arguments.as_slice());
    let landed: CommitRequest = CommitRequest {
        id: String::from(id),
        repository: world.repo.clone(),
        common_dir: world.repo.join(".git"),
        git_dir: world.repo.join(".git"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        base: git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        changes: vec![Change {
            path: name.clone(),
            mode: ALLOWED_MODES[0],
            blob: Some(object),
        }],
        message: format!("message of {id}\n"),
        author: None,
        committer: String::from(COMMITTER),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: world.repo.join(".git/index"),
        scratch: world
            .repo
            .join(".git/monochromatic-git-policy-cli-scratch")
            .join(format!("monochromatic-git-policy-cli-service-{id}-0")),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
    return (landed, name);
}

/// The names one `-z` listing holds,
/// as the bytes Git wrote.
fn names_in(listing: &[u8]) -> Vec<&[u8]> {
    return listing
        .split(|byte| {
            return *byte == 0;
        })
        .filter(|name| {
            return !name.is_empty();
        })
        .collect();
}

/// What:
///  A commit whose file name is not text lands through the service with that name.
/// Why:
///   The owner's rule "Commits should never fail";
/// the changed paths travel the socket,
/// and a name that lost its bytes would commit another name,
/// or none.
#[test]
fn a_changed_path_that_is_not_text_lands_as_itself() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::landing_commits::service_land::tests::a_changed_path_that_is_not_text_lands_as_itself",
    ) {
        return;
    }
    let world: World = world("service-land-bytes");
    let (landed, name) = request_of_a_name_that_is_not_text(&world, "bytes");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let listed: Vec<u8> = git_output(
        world.repo.as_path(),
        &["ls-tree", "-r", "--name-only", "-z", "HEAD"],
    )
    .stdout;
    assert_eq!(
        names_in(listed.as_slice()),
        vec![crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(name.as_path())],
        "the commit holds the name Git wrote"
    );
    let index: Vec<u8> = git_output(world.repo.as_path(), &["ls-files", "-z"]).stdout;
    assert_eq!(
        names_in(index.as_slice()),
        vec![crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(name.as_path())],
        "the index holds the same name"
    );
    remove(world.root.as_path());
}

/// What:
///  A restart finishes the index of a batch whose file name is not text with that name.
/// Why:
///   The intent is the only record of the paths a batch updates,
/// so a list that lost their bytes would write another name into the index after a kill,
/// and the person's next commit would stage the wrong file.
#[test]
fn a_restart_finishes_the_index_of_a_path_that_is_not_text() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::landing_commits::service_land::tests::a_restart_finishes_the_index_of_a_path_that_is_not_text",
    ) {
        return;
    }
    let world: World = world("service-land-bytes-restart");
    let (landed, name) = request_of_a_name_that_is_not_text(&world, "bytes");
    land_with_failed_index(&world, 1, &[landed]);
    let reports: Vec<RecoveryReport> = recover(&world.context);
    assert!(
        reports.iter().any(|report| {
            return report.seq == 1 && report.decision == Recovery::Finish;
        }),
        "{reports:?}"
    );
    let index: Vec<u8> = git_output(world.repo.as_path(), &["ls-files", "-z"]).stdout;
    assert_eq!(
        names_in(index.as_slice()),
        vec![crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(name.as_path())],
        "the index holds the name the intent recorded"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index shows the landing again"
    );
    remove(world.root.as_path());
}

/// A restart finishes the index of a landed batch without starting a Git `reset`:
/// it takes the lock itself,
/// as the first landing did,
/// and the in-process update runs under it.
#[test]
fn a_restart_finishes_the_index_without_a_git_reset() {
    use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::SWITCH_VARIABLE;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
        recorded_starts,
        recording_context,
    };
    let mut world: World = world("service-land-recover-no-reset");
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_with_failed_index(&world, 1, &[landed]);
    let (mut recording, log) = recording_context(world.root.as_path());
    recording.overlay.retain(|(name, _)| {
        return name != SWITCH_VARIABLE;
    });
    world.context.git = recording;
    let reports = recover(&world.context);
    assert!(reports.iter().any(|report| {
        return report.seq == 1 && report.decision == Recovery::Finish;
    }));
    let words: Vec<String> = recorded_starts(log.as_path())
        .iter()
        .map(|start| {
            return start.split(' ').next().unwrap_or_default().to_string();
        })
        .collect();
    assert!(
        !words.iter().any(|word| {
            return word == "reset";
        }),
        "recovery started a Git reset: {words:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing again"
    );
    assert!(!world.repo.join(".git/index.lock").exists());
    remove(world.root.as_path());
}

/// A landing keeps a change another session staged before the landing took the lock,
/// for a path the commit does not name,
/// and starts no Git `reset`.
#[test]
fn a_landing_keeps_an_earlier_stage_of_another_path() {
    use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::SWITCH_VARIABLE;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
        recorded_starts,
        recording_context,
    };
    let mut world: World = world("service-land-keeps-stage");
    std::fs::write(world.repo.join("elsewhere.txt"), "staged earlier\n").expect("write");
    // An entry recorded in the second of the lock's copy is racily clean and sends the update to Git; this one is older.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(world.repo.join("elsewhere.txt").as_path());
    git(world.repo.as_path(), &["add", "elsewhere.txt"]);
    let (mut recording, log) = recording_context(world.root.as_path());
    recording.overlay.retain(|(name, _)| {
        return name != SWITCH_VARIABLE;
    });
    world.context.git = recording;
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    land_batch(&world.context, 1, &[mine]).expect("landed");
    let words: Vec<String> = recorded_starts(log.as_path())
        .iter()
        .map(|start| {
            return start.split(' ').next().unwrap_or_default().to_string();
        })
        .collect();
    assert!(
        !words.iter().any(|word| {
            return word == "reset";
        }),
        "the landing started a Git reset: {words:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["diff", "--cached", "--name-only"]),
        "elsewhere.txt",
        "the earlier stage is the only difference left"
    );
    remove(world.root.as_path());
}

/// A restart that finds a foreign program holding the live index lock leaves the batch open,
/// the index and the foreign lock as they are,
/// and finishes the batch on a later restart once the lock is free.
#[test]
fn a_restart_leaves_the_batch_open_while_a_foreign_lock_is_held() {
    let world: World = world("service-land-recover-foreign-lock");
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_with_failed_index(&world, 1, &[landed]);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let before: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("index");
    let first = recover(&world.context);
    assert!(first.iter().any(|report| {
        return report.seq == 1 && report.decision == Recovery::Finish;
    }));
    assert!(open.exists(), "the batch stays open while the lock is held");
    assert_eq!(
        std::fs::read(world.repo.join(".git/index")).expect("index"),
        before,
        "the index was not touched"
    );
    assert!(
        std::fs::read(&lock)
            .expect("the foreign lock stands")
            .starts_with(b"DIRC"),
        "the whole index lock still stands"
    );
    std::fs::remove_file(&lock).expect("the foreign program lets go");
    recover(&world.context);
    assert!(
        !open.exists(),
        "the batch is finished once the lock is free"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing again"
    );
    remove(world.root.as_path());
}

/// A batch whose index was installed and whose lock was given up,
/// and whose service died before the batch was marked done,
/// is not replayed:
/// a change another session staged to a path of the batch in between survives the restart.
/// The service records the completed index update in the journal (`<batch>.indexed`,
/// holding the commit) before it gives the lock up;
/// the control writes
/// that record as the dead service left it.
#[test]
fn a_restart_does_not_replay_an_index_update_that_was_installed_and_unlocked() {
    let world: World = world("service-land-recover-installed");
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    let new: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    // The death came after the lock was given up and before the batch was marked done.
    std::fs::rename(&done, &open).expect("reopen");
    std::fs::write(world.context.journal.join("1.indexed"), format!("{new}\n"))
        .expect("the record of the completed index update");
    // Another session stages a new version of the batch's path.
    std::fs::write(
        world.repo.join("landed.txt"),
        "edited and staged after the landing\n",
    )
    .expect("edit");
    git(world.repo.as_path(), &["add", "landed.txt"]);
    let reports = recover(&world.context);
    assert!(reports.iter().any(|report| {
        return report.seq == 1 && report.decision == Recovery::Finish;
    }));
    assert_eq!(
        git_text(world.repo.as_path(), &["diff", "--cached", "--name-only"]),
        "landed.txt",
        "the later stage survives the restart"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", ":landed.txt"]),
        "edited and staged after the landing"
    );
    assert!(done.exists() && !open.exists(), "the batch is finished");
    assert!(
        !world.context.journal.join("1.indexed").exists(),
        "and its record is gone"
    );
    remove(world.root.as_path());
}

/// A landing whose conclusion state could not be removed still records the installed index,
/// so the restart that retries the
/// removal does not replay the index update over what another session staged after the lock was given up.
#[test]
fn a_cleanup_that_fails_does_not_make_the_index_update_replayable() {
    use crate::the_background_commit_helper::landing_commits::service_journal_file_names::INDEXED_EXTENSION;
    use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::{
        Indexed,
        indexed_state,
    };
    let world: World = world("service-land-cleanup-fails");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    let new: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["reset", "-q", base.as_str(), "--", "landed.txt"],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    std::fs::rename(&done, &open).expect("reopen");
    let mut intent: Intent =
        parse_intent(std::fs::read_to_string(&open).expect("read").as_str()).expect("parse");
    // A conclusion whose scratch directory exists and whose state cannot be reproduced removes nothing and says so.
    let scratch: PathBuf = world.root.join("scratch");
    let copies: PathBuf =
        scratch.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::CONCLUSION_COPY_DIRECTORY);
    std::fs::create_dir_all(copies.as_path()).expect("a copy directory");
    // A record that is not JSON is damage in every backend, so this batch's cleanup cannot be done.
    std::fs::write(
        copies.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::STORE_RECORD_FILENAME),
        b"{",
    )
    .expect("a torn record");
    intent.cleanup = Some(
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup {
            git_dir: world.root.join("no-such-git-dir"),
            scratch,
            reftable: false,
        },
    );
    crate::the_background_commit_helper::landing_commits::service_journal::write_intent(
        world.context.journal.as_path(),
        &intent,
    )
    .expect("intent with a cleanup");
    let landing_git: GitContext = world.context.git.clone();
    let lock = try_acquire(world.repo.join(".git/index").as_path(), 1).expect("the lock is free");
    let finished: bool = follow_up(
        &landing_git,
        world.repo.as_path(),
        &intent,
        lock,
        world.context.journal.as_path(),
    );
    assert!(!finished, "the cleanup did not finish");
    assert_eq!(
        indexed_state(world.context.journal.as_path(), 1, new.as_str()),
        Indexed::Installed,
        "the installed index is recorded all the same"
    );
    assert!(!world.repo.join(".git/index.lock").exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    // Another session stages a new version; the restart that retries the cleanup leaves it alone.
    std::fs::write(world.repo.join("landed.txt"), "staged after the landing\n").expect("edit");
    git(world.repo.as_path(), &["add", "landed.txt"]);
    recover(&world.context);
    assert_eq!(
        git_text(world.repo.as_path(), &["show", ":landed.txt"]),
        "staged after the landing"
    );
    assert!(
        open.exists(),
        "the batch stays open while the cleanup fails"
    );
    assert!(
        world
            .context
            .journal
            .join(format!("1.{INDEXED_EXTENSION}"))
            .exists()
    );
    remove(world.root.as_path());
}

/// A worktree that switches branches while the landing waits for the index lock does not get the other branch's index replaced:
/// the checked-out branch is read again after the lock is taken and before the ref moves,
/// so the landing is answered as moved,
/// the branch stays where it was,
/// and no lock or intent is left.
#[test]
fn a_branch_switched_while_the_lock_is_awaited_stops_the_landing() {
    let world: World = world("service-land-switched");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["branch", "other"]);
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let foreign: ForeignIndexLock = ForeignIndexLock::take(lock.as_path());
    let intent: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    let (waiting, said) = std::sync::mpsc::channel();
    let (heard, outcomes) = std::thread::scope(|scope| {
        let landing = scope.spawn(|| {
            // The landing says so from its own thread, before it blocks, once it has found the lock held and has not read the
            //  branch; the channel goes with this thread, so a landing that ends without waiting is heard at once rather than
            //  at the end of a window.
            let announce = move |_: Announce| {
                let _told = waiting.send(());
            };
            return land_batch_announcing(
                &world.context,
                1,
                std::slice::from_ref(&mine),
                &announce,
            );
        });
        let heard: Result<(), &'static str> = match said.recv_timeout(WAIT_WORD_CEILING) {
            Ok(()) => Ok(()),
            Err(RecvTimeoutError::Disconnected) => {
                Err("the landing ended without waiting for the index lock")
            }
            Err(RecvTimeoutError::Timeout) => {
                Err("the landing did not reach the wait for the index lock")
            }
        };
        // The switch is made while the landing is inside its wait, and the lock goes in every path: a control that fails here
        //  must not leave the landing waiting out its ceiling for a lock the control still holds.
        if heard.is_ok() {
            git(
                world.repo.as_path(),
                &["symbolic-ref", "HEAD", "refs/heads/other"],
            );
        }
        drop(foreign);
        return (heard, landing.join().expect("landing"));
    });
    assert_eq!(heard, Ok(()), "the landing reached the wait");
    assert_eq!(outcomes, Ok(vec![Outcome::BranchMoved]));
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/heads/main"]),
        base,
        "the branch did not move"
    );
    assert!(!intent.exists(), "no intent is left");
    assert!(!lock.exists(), "no lock is left");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "refs/worktree/cli-git-service/"]
        ),
        "",
        "no scratch branch is left"
    );
    remove(world.root.as_path());
}

/// The longest a control waits for the landing's own word that it is waiting for the index lock.
/// The bound only ends a run that is already broken:
/// a landing that never says the word stopped before its wait,
/// and a control that waited without one would be held until the test watchdog ends the process
/// (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/disposable_test_folders.rs`,
/// `QUIET_WINDOW`,
/// two minutes with no sign of work).
/// It is the ceiling the shipped landing gives a foreign holder
/// (`wait_ceilings.rs`,
/// `LANDING_LOCK_CEILING`),
/// which is above the longest measured landing phase before the wait and below the watchdog.
const WAIT_WORD_CEILING: std::time::Duration = crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING;

/// What:
///  A program that is not the service,
/// holding a worktree's index lock.
/// Why:
///   The lock goes when the control lets go and also when the control ends however it ends,
/// so a control that fails cannot leave a landing waiting out its ceiling for a lock the control still holds.
struct ForeignIndexLock {
    /// The lock file this program holds.
    path: PathBuf,
}

impl ForeignIndexLock {
    /// Hold the lock at `path`,
    /// as a program that is not the service would:
    /// with the whole index in it,
    /// which is what keeps the landing from judging it a lock nothing holds and removing it.
    fn take(path: &Path) -> Self {
        let index: PathBuf = path.parent().unwrap_or(Path::new(".")).join("index");
        let whole: Vec<u8> = std::fs::read(index.as_path()).expect("the whole index");
        std::fs::write(path, whole).expect("foreign lock");
        return Self {
            path: path.to_path_buf(),
        };
    }
}

impl Drop for ForeignIndexLock {
    /// Let the lock go;
    /// a lock already gone is the control having let go before it ended.
    fn drop(&mut self) {
        let _let_go = std::fs::remove_file(self.path.as_path());
    }
}

/// A restart that finds the worktree on another branch than the batch's does not touch the index:
/// the branch has its commit,
/// the index now belongs to the branch checked out,
/// and the batch is finished.
#[test]
fn a_restart_leaves_the_index_of_another_checked_out_branch_alone() {
    let world: World = world("service-land-recover-switched");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    git(
        world.repo.as_path(),
        &["reset", "-q", base.as_str(), "--", "landed.txt"],
    );
    git(world.repo.as_path(), &["branch", "other", base.as_str()]);
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/other"],
    );
    let before: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("index");
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    std::fs::rename(&done, &open).expect("reopen");
    recover(&world.context);
    assert_eq!(
        std::fs::read(world.repo.join(".git/index")).expect("index"),
        before,
        "the index of the branch checked out was not touched"
    );
    assert!(done.exists() && !open.exists(), "the batch is finished");
    remove(world.root.as_path());
}

/// A worktree that switches branches after the landing's last check and before its ref move does not get the other branch's
/// index replaced:
/// Git refuses `symref-verify HEAD` in the same transaction as an update of the branch `HEAD` names ("multiple
/// updates for 'HEAD'"),
/// so the head is read again once the branch has moved,
/// under the lock,
/// and the index is left alone.
#[test]
fn a_switch_after_the_last_check_leaves_the_index_of_the_new_branch_alone() {
    let world: World = world("service-land-switch-late");
    git(world.repo.as_path(), &["branch", "other"]);
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let repo: PathBuf = world.repo.clone();
    let before: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("index");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-ref",
        std::rc::Rc::new(move || {
            git(
                repo.as_path(),
                &["symbolic-ref", "HEAD", "refs/heads/other"],
            );
        }),
    );
    let outcome = land_batch(&world.context, 1, std::slice::from_ref(&mine)).expect("lands");
    assert!(
        matches!(outcome.as_slice(), [Outcome::Landed { .. }]),
        "the commit is on the branch it was made for: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(world.repo.join(".git/index")).expect("index"),
        before,
        "the index of the branch checked out was not touched"
    );
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "no index lock is left"
    );
    assert_eq!(
        list_intents(world.context.journal.as_path(), OPEN_EXTENSION).len(),
        0,
        "no open intent is left"
    );
    remove(world.root.as_path());
}

/// The writes of a landing are made in the order a restart after a killed process relies on:
/// the index is installed before its completion is recorded,
/// and the done mark is renamed before the record is removed.
/// Their flushes are queued,
/// not waited for
/// (owner,
/// 2026-11-03:
/// "Force at leaving,
/// else background"),
/// so a power loss may lose the end of the sequence,
/// exactly as native Git loses its last writes;
/// a killed process loses nothing,
/// because the page cache holds every write.
#[test]
fn the_installed_index_and_the_finished_batch_are_recorded_in_the_order_a_restart_relies_on() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-durable");
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
        land_batch(&world.context, 1, &[landed]).expect("landed");
        let events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let at = |name: &str| -> usize {
            return events
                .iter()
                .position(|event| {
                    return event == name;
                })
                .unwrap_or(usize::MAX);
        };
        // What a killed process leaves is what the page cache holds, in the order the writes were made; the flushes are queued in that
        //  order and the background thread makes them together, so a power cut may lose any suffix of them, as it may for native Git.
        assert!(
            at("sync-queued:index-dir") < at("indexed-recorded"),
            "the index is installed before it is recorded: {events:?}"
        );
        assert!(
            at("indexed-recorded") < at("sync-queued:journal-dir"),
            "{events:?}"
        );
        assert!(
            at("sync-queued:journal-dir") < at("remove-indexed"),
            "the done mark is renamed before the record is removed: {events:?}"
        );
        remove(world.root.as_path());
    });
}

/// The syncs of the landing that are made while the person waits,
/// and the ones it only queues,
/// from its events in order.
fn syncs_of(events: &[String]) -> (Vec<String>, Vec<String>) {
    let waited: Vec<String> = events
        .iter()
        .filter_map(|event| {
            return event.strip_prefix("sync-waited:").map(str::to_string);
        })
        .collect();
    let queued: Vec<String> = events
        .iter()
        .filter_map(|event| {
            return event.strip_prefix("sync-queued:").map(str::to_string);
        })
        .collect();
    return (waited, queued);
}

/// The owner's rule for the commit protocol,
/// "Force at leaving,
/// else background":
/// a landing that publishes a commit waits for no sync of the wrapper's own records.
/// Native Git forces nothing by default (a traced native commit makes no sync call),
/// so each sync on the person's wait is a flush that a loaded disk can stall for seconds (production:
/// `journal_ms` up to 40 s,
/// `sync_ms`
/// (now `index_update_ms`) up to 119 s).
/// The syncs are queued,
/// and the background thread makes them;
/// the list is the records a power cut may lose.
#[test]
fn a_landing_that_publishes_waits_for_no_wrapper_sync() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-syncs");
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let before: u64 =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BACKGROUND_SYNCED
                .load(std::sync::atomic::Ordering::SeqCst);
        let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
        let outcome = land_batch(&world.context, 1, &[landed]).expect("landed");
        assert!(
            matches!(outcome.as_slice(), [Outcome::Landed { .. }]),
            "{outcome:?}"
        );
        let events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let (waited, queued) = syncs_of(events.as_slice());
        // Positive control: the records are synced, only elsewhere, so a landing that stopped reporting its syncs fails here.
        assert!(
            !queued.is_empty(),
            "the landing queues its syncs: {events:?}"
        );
        assert_eq!(
            waited,
            Vec::<String>::new(),
            "the person waited for a sync: {events:?}"
        );
        let expected: Vec<&str> = vec![
            "intent-file",
            "intent-dir",
            crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::LOCK_MARKER_SYNC,
            "index-dir",
            "indexed-file",
            "indexed-dir",
            "journal-dir",
        ];
        assert_eq!(
            queued, expected,
            "the records one landing queues: {events:?}"
        );
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::drain();
        let made: u64 =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BACKGROUND_SYNCED
                .load(std::sync::atomic::Ordering::SeqCst)
                - before;
        assert!(
            made >= queued.len() as u64,
            "the background thread made the {} queued syncs, made {made}",
            queued.len()
        );
        remove(world.root.as_path());
    });
}

/// Git's own index write follows `core.fsync`,
/// and the in-process writer follows it too:
/// a repository that names the index there (`added`) gets the flush of the new index before it is installed,
/// on the person's wait as native Git makes it,
/// and the wrapper's own records stay queued.
#[test]
fn a_repository_that_names_the_index_in_core_fsync_gets_it_flushed_as_git_does() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-core-fsync");
        git(world.repo.as_path(), &["config", "core.fsync", "added"]);
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
        land_batch(&world.context, 1, &[landed]).expect("landed");
        let events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let (waited, queued) = syncs_of(events.as_slice());
        assert_eq!(
            waited,
            vec![String::from("index-publish")],
            "only the index flush that core.fsync asks for is waited for: {events:?}"
        );
        assert!(queued.contains(&String::from("intent-file")), "{events:?}");
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::drain();
        remove(world.root.as_path());
    });
}

/// A landing that publishes nothing forces its records before it returns:
/// a foreign index lock that outlasts the ceiling withdraws the commit and keeps it on a side ref,
/// and the intent and the other records the landing wrote are synced,
/// on the wait,
/// because the command reports what it kept and that promise must survive a power cut.
/// The index lock's marker is not one of those records:
/// it names the holder and nothing else,
/// so `322079b2f0` handed its flush to the service's background task,
/// which `sync_file` in `service_index_placement.rs` does through `service_durable::defer_file`,
/// and no commit waits for it,
/// a withdrawal included;
/// a torn marker is judged stale and removed by the next command
/// (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`,
/// "What was changed").
#[test]
fn a_withdrawal_forces_the_records_it_wrote() {
    let world: World = world("service-land-withdrawal-syncs");
    let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    write_a_foreign_whole_index_lock(&world, world.repo.join(".git/index.lock").as_path());
    let context: LandContext = LandContext {
        git: git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: SHORT_CEILING,
    };
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
    let before: u64 = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BACKGROUND_SYNCED
        .load(std::sync::atomic::Ordering::SeqCst);
    let answered = crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        return land_batch(&context, 1, &[request]);
    });
    let events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
    assert!(
        matches!(&answered, Ok(outcomes) if matches!(outcomes.as_slice(), [Outcome::Held { .. }])),
        "the commit is held at its ceiling: {answered:?}"
    );
    let (waited, queued) = syncs_of(events.as_slice());
    assert!(
        waited.contains(&String::from("intent-file"))
            && waited.contains(&String::from("intent-dir")),
        "the intent was forced: {events:?}"
    );
    // Positive control: this withdrawal had the marker's flush to hand over, so a landing that stopped queueing it fails here.
    let (markers, records): (Vec<String>, Vec<String>) = queued.into_iter().partition(|what| {
        return what.as_str() == crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::LOCK_MARKER_SYNC;
    });
    assert_eq!(
        markers,
        vec![String::from(
            crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::LOCK_MARKER_SYNC
        )],
        "the marker's flush is handed to the background task: {events:?}"
    );
    let mut forced: Vec<String> = waited.clone();
    let mut asked: Vec<String> = records;
    forced.sort();
    asked.sort();
    assert_eq!(
        forced, asked,
        "every record the landing queued was made before it returned: {events:?}"
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::drain();
    let made: u64 = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BACKGROUND_SYNCED
        .load(std::sync::atomic::Ordering::SeqCst)
        - before;
    assert!(
        made >= markers.len() as u64,
        "the background task made the marker's queued flush, made {made}"
    );
    remove(world.root.as_path());
}

/// A completion record that cannot be read is not the same as none:
/// a restart that cannot tell whether the index was installed leaves the batch open and the index alone,
/// instead of replaying over whatever was staged since.
#[test]
fn a_restart_that_cannot_read_the_completion_record_leaves_the_index_alone() {
    let world: World = world("service-land-unreadable-record");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    git(
        world.repo.as_path(),
        &["reset", "-q", base.as_str(), "--", "landed.txt"],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    std::fs::rename(&done, &open).expect("reopen");
    // A record that is a directory is present and cannot be read.
    std::fs::create_dir(batch_path(
        world.context.journal.as_path(),
        1,
        crate::the_background_commit_helper::landing_commits::service_journal_file_names::INDEXED_EXTENSION,
    ))
    .expect("an unreadable record");
    let before: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("index");
    recover(&world.context);
    assert_eq!(
        std::fs::read(world.repo.join(".git/index")).expect("index"),
        before,
        "the index was not replayed over"
    );
    assert!(open.exists() && !done.exists(), "the batch stays open");
    assert!(
        !world.repo.join(".git/index.lock").exists(),
        "no lock is left"
    );
    remove(world.root.as_path());
}

/// An unwinding panic in what runs after the index is installed leaves the lock in place,
/// as an error does:
/// the installed index must never be left unlocked while the batch can still be replayed.
#[test]
fn a_panic_after_the_installation_leaves_the_lock() {
    let world: World = world("service-land-panic-record");
    let index: PathBuf = world.repo.join(".git/index");
    let lock = try_acquire(index.as_path(), 1).expect("the lock is free");
    let built: PathBuf = world.root.join("built-index");
    std::fs::copy(&index, &built).expect("a copy to install");
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = lock.release_with_record(built.as_path(), &|| {
            panic!("the record failed in an unusual way");
        });
    }));
    assert!(unwound.is_err(), "the panic went through");
    assert!(
        world.repo.join(".git/index.lock").exists(),
        "the lock stays for the restart to reclaim"
    );
    remove(world.root.as_path());
}

/// The index of a worktree that switched away is the branch checked out's own and is left alone,
/// but an index kept in another file (`GIT_INDEX_FILE`) belongs to no branch:
/// a restart still finishes its update.
#[test]
fn a_restart_after_a_switch_still_finishes_an_alternate_index() {
    let world: World = world("service-land-recover-alternate");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let alternate: PathBuf = world.repo.join(".git/alternate-index");
    std::fs::copy(world.repo.join(".git/index"), &alternate).expect("an alternate index");
    let mut landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    landed.index = alternate.clone();
    land_with_failed_index(&world, 1, &[landed]);
    let staged = |index: &Path| -> String {
        return git_with_index(
            world.repo.as_path(),
            index,
            &["ls-files", "--stage", "--", "landed.txt"],
        );
    };
    assert!(
        staged(alternate.as_path()).is_empty(),
        "the landing's update of the alternate index did not install"
    );
    git(world.repo.as_path(), &["branch", "other", base.as_str()]);
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/other"],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    recover(&world.context);
    assert!(
        !staged(alternate.as_path()).is_empty(),
        "the alternate index shows the landing again"
    );
    assert!(done.exists() && !open.exists(), "the batch is finished");
    remove(world.root.as_path());
}

/// The conclusion state a landing leaves is removed whether or not the worktree switched branches;
/// a batch whose cleanup is not done stays open.
#[test]
fn a_restart_after_a_switch_keeps_the_batch_open_while_its_cleanup_is_pending() {
    let world: World = world("service-land-recover-switched-cleanup");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    land_batch(&world.context, 1, &[landed]).expect("landed");
    git(world.repo.as_path(), &["branch", "other", base.as_str()]);
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/other"],
    );
    let done: PathBuf = batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION);
    let open: PathBuf = batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION);
    std::fs::rename(&done, &open).expect("reopen");
    let mut intent: Intent =
        parse_intent(std::fs::read_to_string(&open).expect("read").as_str()).expect("parse");
    let scratch: PathBuf = world.root.join("scratch");
    let copies: PathBuf =
        scratch.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::CONCLUSION_COPY_DIRECTORY);
    std::fs::create_dir_all(copies.as_path()).expect("a copy directory");
    // A record that is not JSON is damage in every backend, so this batch's cleanup cannot be done.
    std::fs::write(
        copies.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::STORE_RECORD_FILENAME),
        b"{",
    )
    .expect("a torn record");
    intent.cleanup = Some(
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup {
            git_dir: world.root.join("no-such-git-dir"),
            scratch,
            reftable: false,
        },
    );
    crate::the_background_commit_helper::landing_commits::service_journal::write_intent(
        world.context.journal.as_path(),
        &intent,
    )
    .expect("intent with a cleanup");
    recover(&world.context);
    assert!(
        open.exists() && !done.exists(),
        "the batch stays open while its cleanup cannot be done"
    );
    remove(world.root.as_path());
}

/// Git in `repository` with `GIT_INDEX_FILE` set to `index`;
/// its output,
/// trimmed.
pub(super) fn git_with_index(
    repository: &Path,
    index: &Path,
    arguments: &[&str],
) -> String {
    let mut command: std::process::Command =
        std::process::Command::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    command
        .current_dir(repository)
        .env("GIT_INDEX_FILE", index)
        .args(arguments);
    let output = output_of_within_bound(&mut command, FIXTURE_GIT_BOUND).expect("git");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_string();
}

/// The index Git's own `reset` wrote is flushed by the release;
/// the one the in-process update wrote is not flushed twice,
/// because
/// that update flushes its file before it renames it into place and nothing writes to it after.
#[test]
fn the_release_flushes_a_copy_git_wrote_and_not_one_the_update_already_flushed() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let mut world: World = world("service-land-flush-once");
        // The repository names the index in `core.fsync`, so the index is flushed on the wait as native Git flushes it.
        git(world.repo.as_path(), &["config", "core.fsync", "added"]);
        world
            .context
            .git
            .overlay
            .extend(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off());
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let by_git: CommitRequest = request(&world, "by-git", "by-git.txt", "x\n");
        land_batch(&world.context, 1, &[by_git]).expect("landed");
        let events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let (waited, _queued) = syncs_of(events.as_slice());
        assert_eq!(
            waited,
            vec![String::from("built-index")],
            "Git's file is flushed once, by the release: {events:?}"
        );
        world.context.git.overlay.retain(|(name, _)| {
            return name
                != crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::SWITCH_VARIABLE;
        });
        let in_process: CommitRequest = request(&world, "in-process", "in-process.txt", "x\n");
        land_batch(&world.context, 2, &[in_process]).expect("landed");
        let in_process_events: Vec<String> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
        let (in_process_waited, in_process_queued) = syncs_of(in_process_events.as_slice());
        assert!(
            in_process_queued.contains(&String::from("index-dir")),
            "the landing installed an index: {in_process_events:?}"
        );
        assert_eq!(
            in_process_waited,
            vec![String::from("index-publish")],
            "the update's own flush is not repeated: {in_process_events:?}"
        );
        remove(world.root.as_path());
    });
}

/// Owner's rule "never discard user data":
/// a landing that fails after its objects exist and before its intent is in the journal leaves a batch no restart can land
/// or find again,
/// so the commit it built is kept at `refs/cli-git/kept/<seq>` and the scratch branch is removed,
/// instead of the commit being lost and the scratch branch holding its objects for ever.
#[test]
fn a_landing_that_fails_before_its_intent_keeps_the_commit_and_removes_its_scratch_branch() {
    let world: World = world("service-land-objects-without-intent");
    let mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    // The journal cannot be written: the import cannot leave its marks file there, so the landing makes the batch's objects
    //  (the scratch branch names its commit) and fails before the intent is written.
    std::fs::set_permissions(
        world.context.journal.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o500),
    )
    .expect("the journal directory cannot be written");
    let answered = land_batch(&world.context, 1, std::slice::from_ref(&mine));
    std::fs::set_permissions(
        world.context.journal.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the journal directory is writable again");
    assert_eq!(answered, Err(FailureCode::PermissionDenied));
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert!(
        !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "nothing names the batch"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "refs/worktree/cli-git-service/"]
        ),
        "",
        "no scratch branch is left"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "message of mine",
        "the commit the batch built is kept"
    );
    remove(world.root.as_path());
}

/// What:
///  A Git that writes `competing` to the reference `scratch` just before it writes a kept reference,
///  as another command writing that name between this command's read and its removal would.
/// Why:
///   The landing reads the reference it removes and then removes it by name;
///  a write that lands in between is the race,
///  and a stand-in Git is how a control makes it happen at that instant every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raceGit({ before: 'refs/cli-git/kept/', write: [scratch, competing] })
/// ```
fn git_that_races_for_the_scratch_reference(
    world: &World,
    scratch: &str,
    competing: &str,
) -> PathBuf {
    let program: PathBuf = world.root.join("racing-git");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" refs/cli-git/kept/\"*) '{real}' -c core.logAllRefUpdates=false update-ref --no-deref '{scratch}' '{competing}';;\nesac\nexec '{real}' \"$@\"\n",
        real = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    std::fs::write(&program, script).expect("script");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    return program;
}

/// The commit a batch's import built,
/// as an object nothing but the batch's own reference names.
fn a_commit_off_the_branch(
    world: &World,
    subject: &str,
) -> String {
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    return git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            head.as_str(),
            "-m",
            subject,
        ],
    );
}

/// The lines a landing announced,
/// joined as the person reads them.
fn announced(said: &std::sync::Mutex<Vec<Announce>>) -> String {
    return said
        .lock()
        .expect("lock")
        .iter()
        .filter_map(|note| {
            return if let Announce::Waiting(text) = note {
                Some(text.clone())
            } else {
                None
            };
        })
        .collect::<Vec<String>>()
        .join("");
}

/// What:
///  An ended landing whose side reference was refused still names the commit Git built,
///  even when the kept reference is refused too.
/// Why:
///  No reference names the commit then,
///  and the person must read its name and that nothing names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseSideRef(); lockKeptRef(); keepWhatAnEndedStepBuilt(...); assert.match(announced, /no reference/); assert.match(announced, new RegExp(commit));
/// ```
#[test]
fn a_ceiling_landing_whose_side_reference_was_refused_names_the_commit_it_built() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-ceiling-no-side-ref");
        let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
        let built: CommitRequest = built_request(&world, "typed", "typed.txt", &[base.as_str()]);
        let commit: String = built.commit.clone().expect("the commit Git built");
        let kept_dir: PathBuf = world.repo.join(".git/refs/cli-git/kept");
        std::fs::create_dir_all(kept_dir.as_path()).expect("kept reference directory");
        std::fs::File::create(kept_dir.join("1.lock")).expect("the kept reference lock");
        crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::on_the_landing_state(
            String::from("update-ref was ended at its step's ceiling"),
            crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::keep_the_ceiling_step,
        );
        let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
        crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::keep_what_an_ended_step_built(
            &world.context,
            &|note: Announce| {
                said.lock().expect("lock").push(note);
            },
            std::slice::from_ref(&built),
            1,
        );
        let line: String = announced(&said);
        remove(world.root.as_path());
        assert!(
            line.contains(commit.as_str()) && line.contains("no reference"),
            "the person reads the commit's name and that no reference names it: {line}"
        );
    });
}

/// What:
///  A landing that ends at a step's ceiling and cannot write the kept reference leaves the commit it built on the reference the batch
///  held it on,
///  and tells the person the commit's name and where it is.
/// Why:
///   Between the import and the branch write the batch's own reference is the only name the built commit has,
///  and a commit no reference names is one `git gc --prune=now` takes;
///  a kept name another batch's commit holds,
/// or a lock on it,
///  must therefore leave that reference where it is
///  (the owner's rule "never discard user data").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// take('refs/cli-git/kept/1', other); keepWhatAnEndedStepBuilt(...); assert.equal(revParse('refs/worktree/cli-git-service/1'), built); prune(); assert.equal(catFile(built), 'commit')
/// ```
#[test]
fn a_ceiling_landing_whose_keep_is_refused_leaves_the_commit_on_the_reference_that_holds_it() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-ceiling-keep-refused");
        let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
        let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
        let scratch: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_ref_names_and_values::scratch_ref(1);
        let built: String = a_commit_off_the_branch(&world, "the commit the batch built");
        git(
            world.repo.as_path(),
            &[
                "-c",
                "core.logAllRefUpdates=false",
                "update-ref",
                "--no-deref",
                scratch.as_str(),
                built.as_str(),
            ],
        );
        // Another batch's commit already holds the name this batch would be kept under.
        git(
            world.repo.as_path(),
            &["update-ref", "refs/cli-git/kept/1", head.as_str()],
        );
        crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::on_the_landing_state(
            String::from("rev-parse was ended at its step's ceiling"),
            crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::keep_the_ceiling_step,
        );
        let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
        crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::keep_what_an_ended_step_built(
            &world.context,
            &|note: Announce| {
                said.lock().expect("lock").push(note);
            },
            std::slice::from_ref(&request),
            1,
        );
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["rev-parse", "--verify", "--quiet", scratch.as_str()]
            ),
            built,
            "the reference that held the commit stays, because no other reference names it"
        );
        assert_eq!(
            git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
            head,
            "another batch's kept commit is not replaced"
        );
        let line: String = announced(&said);
        assert!(
            line.contains(built.as_str()) && line.contains(scratch.as_str()),
            "the person is told the commit's name and where it is kept: {line}"
        );
        git(world.repo.as_path(), &["prune", "--expire=now"]);
        assert_eq!(
            git_text(world.repo.as_path(), &["cat-file", "-t", built.as_str()]),
            "commit",
            "the commit is still in the object store after a prune"
        );
        remove(world.root.as_path());
    });
}

/// What:
///  A landing that ends at a step's ceiling removes the reference that held its commit only while that reference still names it,
///  so a commit another command wrote there is not left named by nothing.
/// Why:
///   A command that reads a reference and then removes it by name alone removes whatever another command wrote in between,
///  and that commit may have no other name
///  (the owner's rule "never discard user data").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raceGit({ before: 'refs/cli-git/kept/', write: [scratch, competing] }); keepWhatAnEndedStepBuilt(...); assert.equal(revParse(scratch), competing); prune(); assert.equal(catFile(competing), 'commit')
/// ```
#[test]
fn a_ceiling_landing_does_not_remove_a_scratch_reference_another_command_wrote() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let world: World = world("service-land-ceiling-scratch-written");
        let request: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
        let scratch: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_ref_names_and_values::scratch_ref(1);
        let built: String = a_commit_off_the_branch(&world, "the commit the batch built");
        let competing: String = a_commit_off_the_branch(&world, "another command's commit");
        git(
            world.repo.as_path(),
            &[
                "-c",
                "core.logAllRefUpdates=false",
                "update-ref",
                "--no-deref",
                scratch.as_str(),
                built.as_str(),
            ],
        );
        let mut context: LandContext = LandContext {
            git: git_context(),
            journal: world.context.journal.clone(),
            on_objects_written: None,
            lock_ceiling: world.context.lock_ceiling,
        };
        context.git.real_git =
            git_that_races_for_the_scratch_reference(&world, scratch.as_str(), competing.as_str());
        crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::on_the_landing_state(
            String::from("rev-parse was ended at its step's ceiling"),
            crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::keep_the_ceiling_step,
        );
        let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
        crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::keep_what_an_ended_step_built(
            &context,
            &|note: Announce| {
                said.lock().expect("lock").push(note);
            },
            std::slice::from_ref(&request),
            1,
        );
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["rev-parse", "--verify", "--quiet", scratch.as_str()]
            ),
            competing,
            "the reference another command wrote is not removed"
        );
        assert_eq!(
            git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
            built,
            "the batch's own commit is kept at the name the batch keeps it under"
        );
        git(world.repo.as_path(), &["prune", "--expire=now"]);
        assert_eq!(
            git_text(
                world.repo.as_path(),
                &["cat-file", "-t", competing.as_str()]
            ),
            "commit",
            "the other command's commit is still in the object store after a prune"
        );
        remove(world.root.as_path());
    });
}

/// What:
///  A batch whose index lock is refused for a storage reason keeps the commit it built,
///  and lets go of the reference that held it only once the kept reference names it.
/// Why:
///   The refusal is not always another program's lock:
///  a repository that turned read-only,
///  a permission this process does not have,
///  a full disk or a stale lock that cannot be removed refuse it too,
///  and the batch is answered as not made in every one of them,
///  so its commit is on no branch and no restart lands it
///  (the owner's rule "never discard user data").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// land({ indexLock: 'PermissionDenied' }); assert.equal(revParse('refs/cli-git/kept/1'), built); prune(); assert.equal(catFile('refs/cli-git/kept/1'), 'commit')
/// ```
#[test]
fn an_index_lock_refused_for_a_storage_reason_keeps_the_built_commit() {
    let world: World = world("service-land-index-lock-storage-refused");
    let mut mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    // The index lives outside the Git directory, in a folder this account may not write, so the lock cannot be placed for a
    //  reason that is not another program's lock, while the Git directory itself stays writable.
    let private: PathBuf = world.root.join("private");
    std::fs::create_dir(&private).expect("the index's directory");
    std::fs::set_permissions(
        private.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o500),
    )
    .expect("the index's directory cannot be written");
    mine.index = private.join("index");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
    let answered = land_batch_announcing(
        &world.context,
        1,
        std::slice::from_ref(&mine),
        &|note: Announce| {
            said.lock().expect("lock").push(note);
        },
    );
    std::fs::set_permissions(
        private.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the index's directory is writable again");
    assert_eq!(
        answered,
        Err(FailureCode::PermissionDenied),
        "the refusal is not another program's lock"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the branch did not move"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept/"]
        ),
        "refs/cli-git/kept/1",
        "the built commit is kept where the person can find it"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", "refs/cli-git/kept/1"]
        ),
        "message of mine",
        "the kept reference holds the commit the batch built"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "refs/worktree/cli-git-service/"]
        ),
        "",
        "the reference the batch held the commit on goes once the kept reference names it"
    );
    git(world.repo.as_path(), &["prune", "--expire=now"]);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["cat-file", "-t", "refs/cli-git/kept/1"]
        ),
        "commit",
        "the kept commit survives a prune"
    );
    let line: String = announced(&said);
    assert!(
        line.contains("refs/cli-git/kept/1"),
        "the person is told where the commit is kept: {line}"
    );
    remove(world.root.as_path());
}

/// What:
///  A batch whose index lock is refused for a storage reason and whose keep cannot be written leaves the commit on the reference that
///  holds it,
///  and tells the person the commit's name and that reference.
/// Why:
///   The storage reason that refused the lock usually refuses the kept write too,
///  and a reference removed while it is the only name of the built commit loses that commit to `git gc --prune=now`
///  (the owner's rule "never discard user data").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// take('refs/cli-git/kept/1', other); land({ indexLock: 'PermissionDenied' }); assert.equal(revParse('refs/worktree/cli-git-service/1'), built); prune(); assert.equal(catFile(built), 'commit')
/// ```
#[test]
fn an_index_lock_refused_for_a_storage_reason_whose_keep_is_refused_leaves_the_commit_named() {
    let world: World = world("service-land-index-lock-storage-and-keep-refused");
    let mut mine: CommitRequest = request(&world, "mine", "mine.txt", "mine\n");
    let private: PathBuf = world.root.join("private");
    std::fs::create_dir(&private).expect("the index's directory");
    std::fs::set_permissions(
        private.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o500),
    )
    .expect("the index's directory cannot be written");
    mine.index = private.join("index");
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/cli-git/kept/1", head.as_str()],
    );
    let said: std::sync::Mutex<Vec<Announce>> = std::sync::Mutex::new(Vec::new());
    let answered = land_batch_announcing(
        &world.context,
        1,
        std::slice::from_ref(&mine),
        &|note: Announce| {
            said.lock().expect("lock").push(note);
        },
    );
    std::fs::set_permissions(
        private.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the index's directory is writable again");
    assert_eq!(
        answered,
        Err(FailureCode::PermissionDenied),
        "the refusal is not another program's lock"
    );
    let scratch: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_ref_names_and_values::scratch_ref(1);
    let held: String = git_text(
        world.repo.as_path(),
        &["rev-parse", "--verify", "--quiet", scratch.as_str()],
    );
    assert!(
        !held.is_empty(),
        "the reference that held the commit stays, because no other reference names it"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/cli-git/kept/1"]),
        head,
        "another batch's kept commit is not replaced"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "-1", "--format=%s", scratch.as_str()]
        ),
        "message of mine",
        "the reference that stays holds the commit the batch built"
    );
    let line: String = announced(&said);
    assert!(
        line.contains(held.as_str()) && line.contains(scratch.as_str()),
        "the person is told the commit's name and where it is kept: {line}"
    );
    git(world.repo.as_path(), &["prune", "--expire=now"]);
    assert_eq!(
        git_text(world.repo.as_path(), &["cat-file", "-t", held.as_str()]),
        "commit",
        "the commit is still in the object store after a prune"
    );
    remove(world.root.as_path());
}

/// What:
///  A new commit asked for while an earlier commit of its branch is held never passes it,
///  even when the lock goes while the new commit is being tried.
/// Why:
///  The second commit changes the line next to the first:
///  a pathspec commit that stands alone from the first is carried onto it cleanly,
///  and both changes must land together with a clean index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdFirstBehindLock(); hooks.set('before-a-batch-reads-the-branch', unlock); const second = land(secondRequest()); expect(subjects()).toEqual(['message of first', 'message of second']);
/// ```
#[test]
fn a_new_commit_never_passes_a_held_one_of_its_branch() {
    let world: World = world("service-land-new-behind-held");
    let file: &str = "same.txt";
    std::fs::write(world.repo.join(file), b"base\n").expect("the base file");
    git(world.repo.as_path(), &["add", "--", file]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("the lock's folder")).expect("the lock's folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    let mut first: CommitRequest = request(&world, "first", file, "first\n");
    first.captured = 10;
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "the first commit is held behind the lock: {held:?}"
    );
    let mut second: CommitRequest = request(&world, "second", file, "base\nsecond\n");
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes =
        crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&second), held_ahead).expect("answered");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit waits behind the first: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes after the second is held");
    let _settled = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["message of first", "message of second"],
        "both commits are in the history in the order they were made"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", format!("HEAD~1:{file}").as_str()]
        ),
        "first",
        "the first commit keeps its own content"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", format!("HEAD:{file}").as_str()]
        ),
        "base\nsecond",
        "the second commit's own version of the file landed"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up with the second held commit"
    );
    remove(world.root.as_path());
}

/// What:
///  The locks of the earlier held commit of one branch that still waits,
///  after settling every held record of the worktree.
/// Why:
///  A second held commit in these controls is handed the earlier waiting commit's locks,
///  as the service hands it.
fn locks_held_ahead(
    world: &World,
    reference: &[u8],
) -> Option<Vec<PathBuf>> {
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    return settled.into_iter().find_map(|(earlier, outcome)| {
        if earlier.reference.bytes() != reference {
            return None;
        }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
        return None;
    });
}

/// What:
///  A second held commit whose worktree file holds the first commit's change on one line and edits the line beside it lands
///  after the first with both changes,
///  and leaves a clean index.
/// Why:
///  A pathspec commit records the file as it stands,
///  so the second commit already holds the first one's change;
///  it must be carried from the first held commit,
///  not from the tip before both,
///  or the shared line conflicts for ever.
#[test]
fn a_held_second_commit_holding_the_first_change_lands_on_its_neighbouring_line() {
    let (world, lock) = base_world("service-land-second-holds-first-neighbour");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\none\ntwo\n");
    first.captured = 10;
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "{held:?}"
    );
    let mut second: CommitRequest = request(&world, "second", "f.txt", "first\nsecond\ntwo\n");
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("answered");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit waits behind the first: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:f.txt"]),
        "first\none\ntwo"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first\nsecond\ntwo"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// What:
///  A second held commit whose file took the first commit's change back on purpose lands its own version of the file.
/// Why:
///  The second commit was typed on the first one's change and then edited it back;
///  carried from the first held commit,
///  its version of the file is what lands,
///  as when both had been typed one after the other without a lock.
#[test]
fn a_held_second_commit_that_takes_the_first_change_back_lands_its_own_version() {
    let (world, lock) = base_world("service-land-second-takes-back");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\none\ntwo\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest = request(&world, "second", "f.txt", "base one\none\nsecond\n");
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let _outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "base one\none\nsecond",
        "the second commit's own version of the file landed"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// What:
///  A second held commit whose named file is exactly the old branch's bytes takes the earlier held change fully back,
///  while its other named file changes.
/// Why:
///  The second commit's file has no difference from the old branch,
///  so its name is absent from the diff that lists its changes;
///  the names the command asked to record must still make the take-back land over the earlier held commit.
#[test]
fn a_held_second_commit_that_takes_a_file_back_to_the_old_bytes_lands_its_own_version() {
    let (world, lock) = base_world("service-land-second-takes-back-exact");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(
        &world,
        "first",
        "f.txt",
        "base one\nsame middle\nfirst two\n",
    );
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nbase two\n",
    )
    .expect("f back to the old bytes");
    let mut second: CommitRequest = request(&world, "second", "g.txt", "second g\n");
    second.named_paths = vec![PathBuf::from("f.txt"), PathBuf::from("g.txt")];
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit waits behind the first: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:f.txt"]),
        "base one\nsame middle\nfirst two"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "base one\nsame middle\nbase two",
        "the second commit's version of the file took the first commit's change back"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "second g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// What:
///  A second held commit lands on top of the first and of another commit that changed another line of the same file between
///  them,
///  keeping all three changes.
/// Why:
///  The earlier held commit's change is the base of the second commit's named paths,
///  while the branch applies the other commit's change on those paths from the old tip.
#[test]
fn a_held_second_commit_combines_with_another_commit_that_landed_between() {
    let world: World = world("service-land-second-other-commit-between");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\none\ntwo\nthree\nfour\n",
    )
    .expect("base file");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest =
        request(&world, "first", "f.txt", "first\none\ntwo\nthree\nfour\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest = request(
        &world,
        "second",
        "f.txt",
        "first\nsecond\ntwo\nthree\nfour\n",
    );
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let _outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\none\ntwo\nthree\nother\n",
    )
    .expect("other session edit");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=other session"],
    );
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nother session\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first\nsecond\ntwo\nthree\nother",
        "all three changes are in the file"
    );
    remove(world.root.as_path());
}

/// What:
///  A second held commit lands after the first on a detached HEAD.
/// Why:
///  The earlier held commit moved HEAD to its own commit,
///  so the second must expect that landed commit rather than the old tip it was prepared on.
#[test]
fn a_held_second_commit_lands_on_a_detached_head() {
    let world: World = world("service-land-second-detached");
    std::fs::write(world.repo.join("f.txt"), b"base\n").expect("base file");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g file");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let lock: PathBuf = world.repo.join(".git/HEAD.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\n");
    first.captured = 10;
    first.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "the first detached commit is held: {held:?}"
    );
    let mut second: CommitRequest = request(&world, "second", "g.txt", "second g\n");
    second.captured = 20;
    second.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("answered");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second detached commit waits behind the first: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let (settled, damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    assert!(damaged.is_empty(), "{damaged:?}");
    assert!(
        settled.iter().all(|(_, outcome)| matches!(outcome, crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { .. } | crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { .. })),
        "both detached commits landed: {settled:?}"
    );
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["message of first", "message of second"]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "second g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// What:
///  A second held commit still lands after the first when the first's lock went between the second's preparation and the
///  writing of its held record.
/// Why:
///  Every earlier held commit of the branch and worktree that still has a record belongs in the second's base,
///  whether its lock still stands or not.
#[test]
fn a_second_held_commit_uses_an_earlier_held_commit_whose_lock_went_before_it_was_held() {
    let (world, lock) = base_world("service-land-second-first-lock-went");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\none\ntwo\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest = request(&world, "second", "f.txt", "first\nsecond\ntwo\n");
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    std::fs::remove_file(lock.as_path()).expect("the first's lock goes before the second is held");
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("answered");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit is held: {outcomes:?}"
    );
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first\nsecond\ntwo"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// What:
///  Three held commits of a detached HEAD all land in order.
/// Why:
///  The second lands as a new commit carried onto the first,
///  so the third must expect the commit that earlier batch really landed,
///  read from its finished record,
///  rather than the commit that batch made.
#[test]
fn a_third_held_commit_lands_on_a_detached_head() {
    let world: World = world("service-land-third-detached");
    std::fs::write(world.repo.join("f.txt"), b"base\n").expect("base file");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g file");
    std::fs::write(world.repo.join("h.txt"), b"base h\n").expect("h file");
    git(
        world.repo.as_path(),
        &["add", "--", "f.txt", "g.txt", "h.txt"],
    );
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let lock: PathBuf = world.repo.join(".git/HEAD.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\n");
    first.captured = 10;
    first.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "the first detached commit is held: {held:?}"
    );
    let mut second: CommitRequest = request(&world, "second", "g.txt", "second g\n");
    second.captured = 20;
    second.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("answered");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second detached commit waits behind the first: {outcomes:?}"
    );
    let mut third: CommitRequest = request(&world, "third", "h.txt", "third h\n");
    third.captured = 30;
    third.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let ahead_of_third: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let third_outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        3,
        std::slice::from_ref(&third),
        ahead_of_third,
    )
    .expect("answered");
    assert!(
        matches!(third_outcomes.as_slice(), [Outcome::Held { .. }]),
        "the third detached commit waits behind the first: {third_outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let (settled, damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    assert!(damaged.is_empty(), "{damaged:?}");
    assert!(
        settled.iter().all(|(_, outcome)| matches!(outcome, crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { .. } | crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { .. })),
        "all three detached commits landed: {settled:?}"
    );
    assert_eq!(
        subjects(&world, base.as_str()),
        vec!["message of first", "message of second", "message of third"]
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "second g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:h.txt"]),
        "third h"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    remove(world.root.as_path());
}

/// Two requests for one file where the second captured earlier than the first,
/// so a landing keeps the first in its batch and leaves the second to be prepared again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [first, second] = overlappingPair(world); // second.captured < first.captured
/// ```
fn overlapping_pair(world: &World) -> (CommitRequest, CommitRequest, String) {
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut first: CommitRequest = request(world, "first", "shared.txt", "one\n");
    first.captured = 10;
    let second: CommitRequest = CommitRequest {
        captured: 0,
        ..request(world, "second", "shared.txt", "two\n")
    };
    return (first, second, base);
}

/// What:
///  A request left out of a batch held behind an earlier held commit keeps the answer a batch that lands gives it,
///  so its command prepares it again instead of being told another request's commit is made and held.
/// Why:
///  The held answer names the batch's commit,
///  so answering it for a request whose change is in no commit loses that change in silence.
#[test]
fn a_request_left_out_of_a_held_batch_is_prepared_again_when_held_ahead() {
    let world: World = world("service-land-left-out-held-ahead");
    let (first, second, base): (CommitRequest, CommitRequest, String) = overlapping_pair(&world);
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        1,
        &[first, second],
        Some(vec![lock]),
    )
    .expect("answered");
    assert!(
        matches!(outcomes[0], Outcome::Held { .. }),
        "the first request is held: {outcomes:?}"
    );
    assert_eq!(
        outcomes[1],
        Outcome::RetryPrepare {
            base
        },
        "the request left out of the held batch is prepared again: {outcomes:?}"
    );
    remove(world.root.as_path());
}

/// What:
///  The same left-out request keeps `RetryPrepare` when the branch write meets a reference lock.
/// Why:
///  The landing holds its batch at the reference lock through the same answer as the other hold routes,
///  so the left-out request must not be handed the held batch's commit there either.
#[test]
fn a_request_left_out_of_a_held_batch_is_prepared_again_at_a_reference_lock() {
    let world: World = world("service-land-left-out-reference-lock");
    let (first, second, base): (CommitRequest, CommitRequest, String) = overlapping_pair(&world);
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        1,
        &[first, second],
        None,
    )
    .expect("held");
    assert!(
        matches!(outcomes[0], Outcome::Held { .. }),
        "the first request is held behind the reference lock: {outcomes:?}"
    );
    assert_eq!(
        outcomes[1],
        Outcome::RetryPrepare {
            base
        },
        "the request left out of the held batch is prepared again: {outcomes:?}"
    );
    remove(world.root.as_path());
}

/// What:
///  The same left-out request keeps `RetryPrepare` when the landing holds its batch behind the index lock.
/// Why:
///  The index lock is the third hold route,
///  and a request left out of that batch must be prepared again as on the other two.
#[test]
fn a_request_left_out_of_a_held_batch_is_prepared_again_at_the_index_lock() {
    let world: World = world("service-land-left-out-index-lock");
    let (first, second, base): (CommitRequest, CommitRequest, String) = overlapping_pair(&world);
    let lock: PathBuf = world.repo.join(".git/index.lock");
    write_a_foreign_whole_index_lock(&world, lock.as_path());
    let context: LandContext = LandContext {
        git: git_context(),
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: SHORT_CEILING,
    };
    let outcomes = land_batch(&context, 1, &[first, second]).expect("held");
    assert!(
        matches!(outcomes[0], Outcome::Held { .. }),
        "the first request is held behind the index lock: {outcomes:?}"
    );
    assert_eq!(
        outcomes[1],
        Outcome::RetryPrepare {
            base
        },
        "the request left out of the held batch is prepared again: {outcomes:?}"
    );
    remove(world.root.as_path());
}

/// Writes a kept held record for a merge commit that cannot be carried and touches no file.
fn write_kept_merge_record(
    world: &World,
    seq: u64,
    old: &str,
    reference: &str,
) {
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", format!("{old}^{{tree}}").as_str()],
    )
    .trim()
    .to_string();
    let mut others: Vec<String> = Vec::new();
    for name in ["other parent one", "other parent two"] {
        others.push(
            git_text(
                world.repo.as_path(),
                &["commit-tree", tree.as_str(), "-p", old, "-m", name],
            )
            .trim()
            .to_string(),
        );
    }
    // Three parents keep the record from ever being carried, so it stays a kept record while this control runs.
    let arguments: Vec<&str> = vec![
        "commit-tree",
        tree.as_str(),
        "-p",
        old,
        "-p",
        others[0].as_str(),
        "-p",
        others[1].as_str(),
        "-m",
        "kept merge",
    ];
    let merge: String = git_text(world.repo.as_path(), arguments.as_slice())
        .trim()
        .to_string();
    let git_dir: PathBuf = world.repo.join(".git");
    let record = crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held {
        seq,
        journal: world.context.journal.clone(),
        repository: world.repo.clone(),
        common_dir: git_dir.clone(),
        git_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(reference),
        old: old.to_string(),
        new: merge.clone(),
        commits: vec![merge],
        index: git_dir.join("index"),
        reflog: b"commit: kept merge\n".to_vec(),
        locks: Vec::new(),
        behind: Vec::new(),
        behind_seqs: Vec::new(),
        behind_captures: Vec::new(),
        captures: vec![10],
        created: String::from("2026-01-01T00:00:00+00:00"),
        named_paths: Vec::new(),
    };
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::write(
        git_dir.as_path(),
        &record,
    )
    .expect("the kept record");
}

/// What:
///  A commit read before an earlier held one is not carried from the earlier one's tree,
///  so it does not take that change
///  back in silence.
/// Why:
///  Two sessions share one worktree;
///  the second read its file before the first's change and was sent back to prepare again.
///  Its retry keeps its first read time,
///  which is older than the first commit's.
#[test]
fn a_held_commit_read_before_an_earlier_one_keeps_both_changes() {
    let world: World = world("service-land-read-before-earlier");
    std::fs::write(world.repo.join("f.txt"), b"one\ntwo\nthree\n").expect("base file");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\ntwo\nthree\n");
    first.captured = 20;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest = request(&world, "second", "f.txt", "one\ntwo\nsecond\n");
    second.captured = 10;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let _outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first\ntwo\nsecond",
        "both changes are kept"
    );
    remove(world.root.as_path());
}

/// What:
///  A kept record made on an older tip is not the base of a later held commit made on a newer tip.
/// Why:
///  The kept record never touched the file this commit changes,
///  but its old tree would conflict with the branch's own move.
#[test]
fn a_kept_record_on_an_older_tip_is_not_the_base_of_a_later_held_commit() {
    let world: World = world("service-land-kept-older-tip");
    std::fs::write(world.repo.join("f.txt"), b"base one\nline seven\nend\n").expect("f");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let old_tip: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    write_kept_merge_record(&world, 1, old_tip.as_str(), "refs/heads/main");
    std::fs::write(world.repo.join("f.txt"), b"base one\nbranch seven\nend\n")
        .expect("branch edit");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=branch move"],
    );
    let newer_tip: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    assert_ne!(old_tip, newer_tip);
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "g.txt", "first g\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 2, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest =
        request(&world, "second", "f.txt", "base one\nsecond seven\nend\n");
    second.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let _outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        3,
        std::slice::from_ref(&second),
        held_ahead,
    )
    .expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "base one\nsecond seven\nend"
    );
    remove(world.root.as_path());
}

/// What:
///  On a detached HEAD a kept record at an older position does not block a later held commit.
/// Why:
///  HEAD never moved for the kept record;
///  the later commit must expect the old tip it was made on.
#[test]
fn a_kept_record_at_an_older_detached_position_does_not_block_a_later_held_commit() {
    let world: World = world("service-land-kept-detached-older-position");
    std::fs::write(world.repo.join("f.txt"), b"base\n").expect("f");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let first_position: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    write_kept_merge_record(&world, 1, first_position.as_str(), "HEAD");
    std::fs::write(world.repo.join("f.txt"), b"moved\n").expect("moved");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=move"],
    );
    let second_position: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let lock: PathBuf = world.repo.join(".git/HEAD.lock");
    plant_lock(lock.as_path());
    let mut held: CommitRequest = request(&world, "held", "g.txt", "second g\n");
    held.captured = 10;
    held.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let outcomes = land_batch(&world.context, 2, std::slice::from_ref(&held)).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    assert!(
        settled.iter().any(|(record, outcome)| {
            return record.seq == 2 && matches!(outcome, crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { .. } | crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { .. });
        }),
        "the later detached commit lands: {settled:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD^"]),
        second_position
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "second g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "moved"
    );
    remove(world.root.as_path());
}

/// What:
///  A kept record at the same detached position does not keep a later held commit from landing while HEAD never moved.
/// Why:
///  HEAD is still at the old tip the later commit was made on,
///  which is always a valid detached position.
#[test]
fn a_kept_record_at_the_same_detached_position_does_not_block_a_later_held_commit() {
    let world: World = world("service-land-kept-detached-same-position");
    std::fs::write(world.repo.join("f.txt"), b"base\n").expect("f");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let position: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    write_kept_merge_record(&world, 1, position.as_str(), "HEAD");
    git(world.repo.as_path(), &["checkout", "--quiet", "--detach"]);
    let lock: PathBuf = world.repo.join(".git/HEAD.lock");
    plant_lock(lock.as_path());
    let mut held: CommitRequest = request(&world, "held", "g.txt", "second g\n");
    held.captured = 10;
    held.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("HEAD");
    let _outcomes = land_batch(&world.context, 2, std::slice::from_ref(&held)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    assert!(
        settled.iter().any(|(record, outcome)| {
            return record.seq == 2 && matches!(outcome, crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { .. } | crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { .. });
        }),
        "the later detached commit lands: {settled:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "second g"
    );
    remove(world.root.as_path());
}

/// What:
///  A second commit of a held batch also uses the earlier held commit's tree on paths its own earlier member did not touch.
/// Why:
///  The first batch member changes another file,
///  so the second member's file must use the earlier held base too.
#[test]
fn a_second_commit_of_a_held_batch_uses_the_earlier_held_base() {
    let world: World = world("service-land-second-batch-member-base");
    std::fs::write(world.repo.join("f.txt"), b"one\ntwo\n").expect("f");
    std::fs::write(world.repo.join("g.txt"), b"g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\ntwo\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut member_one: CommitRequest = request(&world, "member-one", "g.txt", "first g\n");
    member_one.captured = 20;
    let mut member_two: CommitRequest = request(&world, "member-two", "f.txt", "first\nsecond\n");
    member_two.captured = 30;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, first.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        &[member_one, member_two],
        held_ahead,
    )
    .expect("held");
    assert!(
        outcomes
            .iter()
            .all(|outcome| return matches!(outcome, Outcome::Held { .. })),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    );
    let second_outcome: String = settled
        .iter()
        .filter(|(record, _)| return record.seq == 2)
        .map(|(_, outcome)| return format!("{outcome:?}"))
        .collect::<Vec<String>>()
        .join("; ");
    assert!(
        settled.iter().all(|(_, outcome)| matches!(outcome, crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { .. } | crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { .. })),
        "both batch members landed: {second_outcome}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "first g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first\nsecond"
    );
    remove(world.root.as_path());
}

/// What:
///  A file the earlier held commit deleted is removed from the base of a later held commit that writes it again.
/// Why:
///  The removal through `update-index` must take plain paths from the index record,
///  not pathspec words.
#[test]
fn a_held_commit_writing_a_file_the_earlier_held_commit_deleted_lands() {
    let world: World = world("service-land-base-deleted-file");
    std::fs::write(world.repo.join("k.txt"), b"base k\n").expect("k");
    git(world.repo.as_path(), &["add", "--", "k.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut deleting: CommitRequest = request(&world, "deleting", "k.txt", "");
    deleting.changes = vec![Change {
        path: PathBuf::from("k.txt"),
        mode: ALLOWED_MODES[0],
        blob: None,
    }];
    deleting.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&deleting)).expect("held");
    let mut writing: CommitRequest = request(&world, "writing", "k.txt", "second k\n");
    writing.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, deleting.reference.bytes());
    let _outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(
        &world.context,
        2,
        std::slice::from_ref(&writing),
        held_ahead,
    )
    .expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:k.txt"]),
        "second k"
    );
    remove(world.root.as_path());
}

/// What:
///  A merge conclusion held behind an earlier commit of the same file,
///  written after it,
///  keeps both changes.
/// Why:
///  The conclusion read the file holding the earlier change,
///  so its named path uses the earlier held commit as base.
#[test]
fn a_merge_conclusion_held_behind_earlier_same_file_written_after_keeps_both() {
    let world: World = world("service-land-conclusion-after-earlier");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nbase two\n",
    )
    .expect("f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nside two\n",
    )
    .expect("side f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side work"],
    );
    let side: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("f.txt"), b"held f\nsame middle\nside two\n").expect("merged f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    let merge_commit: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.trim(),
            "-p",
            base.as_str(),
            "-p",
            side.as_str(),
            "-m",
            "conclusion after",
        ],
    )
    .trim()
    .to_string();
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest =
        request(&world, "first", "f.txt", "held f\nsame middle\nbase two\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut conclusion: CommitRequest = request(
        &world,
        "conclude",
        "f.txt",
        "held f\nsame middle\nside two\n",
    );
    conclusion.base = base.clone();
    conclusion.changes = Vec::new();
    conclusion.commit = Some(merge_commit);
    conclusion.captured = 20;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, conclusion.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&conclusion), held_ahead).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "--first-parent", "--format=%s", "-3"]
        ),
        "conclusion after\nmessage of first\nbase"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "held f\nsame middle\nside two"
    );
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "--max-count=1", "HEAD"],
    )
    .split_whitespace()
    .map(str::to_string)
    .collect();
    assert_eq!(parents.len(), 3, "{parents:?}");
    assert_eq!(parents[2], side);
    remove(world.root.as_path());
}

/// What:
///  A merge conclusion held behind an earlier commit of the same file,
///  written before it,
///  keeps the earlier change.
/// Why:
///  The conclusion read the file before the earlier change,
///  so the old tip stays its base and the earlier change is not taken back.
#[test]
fn a_merge_conclusion_held_behind_earlier_same_file_written_before_keeps_earlier() {
    let world: World = world("service-land-conclusion-before-earlier");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nbase two\n",
    )
    .expect("f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nside two\n",
    )
    .expect("side f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side work"],
    );
    let side: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", format!("{side}^{{tree}}").as_str()],
    );
    let merge_commit: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.trim(),
            "-p",
            base.as_str(),
            "-p",
            side.as_str(),
            "-m",
            "conclusion before",
        ],
    )
    .trim()
    .to_string();
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let mut first: CommitRequest =
        request(&world, "first", "f.txt", "held f\nsame middle\nbase two\n");
    first.captured = 20;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut conclusion: CommitRequest = request(
        &world,
        "conclude",
        "f.txt",
        "base one\nsame middle\nside two\n",
    );
    conclusion.base = base.clone();
    conclusion.changes = Vec::new();
    conclusion.commit = Some(merge_commit);
    conclusion.captured = 10;
    let held_ahead: Option<Vec<PathBuf>> = locks_held_ahead(&world, conclusion.reference.bytes());
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&conclusion), held_ahead).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "held f\nsame middle\nside two"
    );
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "--max-count=1", "HEAD"],
    )
    .split_whitespace()
    .map(str::to_string)
    .collect();
    assert_eq!(parents.len(), 3, "{parents:?}");
    assert_eq!(parents[2], side);
    remove(world.root.as_path());
}

/// What:
///  A batch whose first member is a merge conclusion and whose second is an ordinary commit carries both in order.
/// Why:
///  The join sends a merge conclusion through the same base rule as every member and keeps its second parent.
#[test]
fn a_batch_of_a_merge_conclusion_and_an_ordinary_commit_carries_both() {
    let world: World = world("service-land-batch-conclusion-ordinary");
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nbase two\n",
    )
    .expect("f");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(world.repo.join("side.txt"), b"side\n").expect("side");
    git(world.repo.as_path(), &["add", "--", "side.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side work"],
    );
    let side: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("f.txt"), b"held f\nsame middle\nbase two\n").expect("held f");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=held change"],
    );
    let earlier: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    std::fs::write(world.repo.join("side.txt"), b"side\n").expect("side in tree");
    git(world.repo.as_path(), &["add", "--", "side.txt"]);
    let conclusion_tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    let conclusion: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            conclusion_tree.trim(),
            "-p",
            base.as_str(),
            "-p",
            side.as_str(),
            "-m",
            "conclusion of merge",
        ],
    )
    .trim()
    .to_string();
    std::fs::write(world.repo.join("g.txt"), b"first g\n").expect("g changed");
    git(world.repo.as_path(), &["add", "--", "g.txt"]);
    let ordinary_tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    let ordinary: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            ordinary_tree.trim(),
            "-p",
            conclusion.as_str(),
            "-m",
            "ordinary member",
        ],
    )
    .trim()
    .to_string();
    let git_dir: PathBuf = world.repo.join(".git");
    let held = crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held {
        seq: 2,
        journal: world.context.journal.clone(),
        repository: world.repo.clone(),
        common_dir: git_dir.clone(),
        git_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base.clone(),
        new: ordinary.clone(),
        commits: vec![conclusion.clone(), ordinary.clone()],
        index: git_dir.join("index"),
        reflog: b"commit: batch\n".to_vec(),
        locks: Vec::new(),
        behind: vec![earlier.clone()],
        behind_seqs: vec![1],
        behind_captures: vec![10],
        captures: vec![20, 30],
        created: String::from("2026-01-01T00:00:00+00:00"),
        named_paths: Vec::new(),
    };
    let replayed = crate::the_background_commit_helper::landing_commits::held_commit_replay::onto(
        &world.context.git,
        &held,
        earlier.as_str(),
        git_dir.as_path(),
    );
    let crate::the_background_commit_helper::landing_commits::held_commit_replay::Replay::Replayed { commits } = replayed else { panic!("both members carry: {replayed:?}") };
    assert_eq!(commits.len(), 2);
    let first_parents: Vec<String> = git_text(
        world.repo.as_path(),
        &[
            "rev-list",
            "--parents",
            "--max-count=1",
            commits[0].as_str(),
        ],
    )
    .split_whitespace()
    .map(str::to_string)
    .collect();
    assert_eq!(first_parents.len(), 3, "{first_parents:?}");
    assert_eq!(first_parents[1], earlier);
    assert_eq!(first_parents[2], side);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", format!("{}:f.txt", commits[0]).as_str()]
        ),
        "held f\nsame middle\nbase two"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", format!("{}:g.txt", commits[1]).as_str()]
        ),
        "first g"
    );
    let second_parents: Vec<String> = git_text(
        world.repo.as_path(),
        &[
            "rev-list",
            "--parents",
            "--max-count=1",
            commits[1].as_str(),
        ],
    )
    .split_whitespace()
    .map(str::to_string)
    .collect();
    assert_eq!(second_parents.len(), 2, "{second_parents:?}");
    assert_eq!(second_parents[1], commits[0]);
    remove(world.root.as_path());
}

/// Plant a reference lock two minutes old,
/// which nothing proves gone.
pub(super) fn plant_lock(path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().expect("lock folder")).expect("lock folder");
    let file: std::fs::File = std::fs::File::create(path).expect("the lock");
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
}

/// A repository whose base commit holds `f.txt` and `g.txt`,
/// and the branch lock.
fn base_world(name: &str) -> (World, PathBuf) {
    let world: World = world(name);
    std::fs::write(
        world.repo.join("f.txt"),
        b"base one\nsame middle\nbase two\n",
    )
    .expect("f");
    std::fs::write(world.repo.join("g.txt"), b"base g\n").expect("g");
    git(world.repo.as_path(), &["add", "--", "f.txt", "g.txt"]);
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=base",
            "--",
            "f.txt",
            "g.txt",
        ],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/main.lock");
    return (world, lock);
}

/// An amend request whose tree holds these files,
/// with its own message.
fn amend_with_files(
    world: &World,
    id: &str,
    message: &str,
    files: &[(&str, &str)],
) -> CommitRequest {
    for (path, content) in files {
        std::fs::write(world.repo.join(path), content.as_bytes()).expect("staged file");
    }
    let paths: Vec<&str> = files.iter().map(|(path, _)| return *path).collect();
    let mut add: Vec<&str> = vec!["add", "--"];
    add.extend(paths);
    git(world.repo.as_path(), add.as_slice());
    let tree: String = git_text(world.repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    git(world.repo.as_path(), &["reset", "--quiet"]);
    let (path, content) = files.first().expect("one file");
    let mut amend: CommitRequest = request(world, id, path, content);
    amend.amend = true;
    amend.tree = Some(tree);
    amend.message = format!("{message}\n");
    return amend;
}

/// Settle every held commit of the worktree.
fn settle_all(
    world: &World
) -> Vec<(
    crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held,
    crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled,
)> {
    return crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
    ).0;
}

/// What:
///  An amend of the same file typed while a commit of that file is held waits behind it and lands after it,
///  leaving the held commit in the history with its message and the amend's change once.
/// Why:
///  For Git the amend names the last landed commit,
///  not the held one;
///  dropping the held commit loses its message and its other files.
#[test]
fn an_amend_of_the_same_file_waits_behind_the_held_commit() {
    let (world, lock) = base_world("service-land-amend-same-file");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(
        &world,
        "first",
        "f.txt",
        "base one\nsame middle\nheld two\n",
    );
    first.captured = 10;
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "{held:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut amend: CommitRequest = amend_with_files(
        &world,
        "amend",
        "message of amended",
        &[("f.txt", "amend one\nsame middle\nheld two\n")],
    );
    amend.captured = 20;
    plant_lock(lock.as_path());
    let (settled_ahead, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    let held_ahead: Option<Vec<PathBuf>> = settled_ahead.into_iter().find_map(|(earlier, outcome)| {
        if earlier.reference.bytes() != amend.reference.bytes() { return None; }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
        return None;
    });
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&amend), held_ahead).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the amend is held behind the first: {outcomes:?}"
    );
    assert!(
        match &outcomes[0] {
            Outcome::Held {
                words,
                ..
            } => words.contains("after the earlier held commit"),
            _ => false,
        },
        "the answer says the amend lands after the earlier held commit: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let settled = settle_all(&world);
    let amend_held = settled
        .iter()
        .find(|(record, _)| return record.seq == 2)
        .expect("amend held")
        .0
        .clone();
    let amend_commit = settled.iter().find_map(|(record, outcome)| {
        if record.seq != 2 {
            return None;
        }
        return match outcome {
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed { commit } => Some(commit.clone()),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits { commit } => Some(commit.clone()),
            _ => None,
        };
    }).expect("amend landed");
    let notice_lines = crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_held_commits::held_landed_notice_lines(&world.context.git, &amend_held, amend_commit.as_str(), false);
    assert!(
        notice_lines.iter().any(
            |line| return line.contains("while this amend was being prepared")
                && line.contains("commits that were already there were left as they are")
        ),
        "the amend note is printed: {notice_lines:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of amended\nmessage of first\nbase\ninitial",
        "the held commit and the amend are both in the history"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:f.txt"]),
        "base one\nsame middle\nheld two",
        "the held commit keeps its own content"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "amend one\nsame middle\nheld two",
        "the amend's change is there once"
    );
    remove(world.root.as_path());
}

/// What:
///  An amend with `--no-edit` typed while a commit is held keeps the held commit and its own message in the history.
/// Why:
///  The amend's message names the landed commit;
///  the held commit's message must not vanish.
#[test]
fn an_amend_with_no_edit_keeps_the_held_commit_message() {
    let (world, lock) = base_world("service-land-amend-no-edit");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut amend: CommitRequest =
        amend_with_files(&world, "amend", "base", &[("f.txt", "first\n")]);
    amend.captured = 20;
    plant_lock(lock.as_path());
    let _outcomes = land_batch(&world.context, 2, std::slice::from_ref(&amend)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    let subjects: String = git_text(world.repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.matches("message of first").count(),
        1,
        "the held commit's message stays once: {subjects}"
    );
    assert_eq!(
        subjects.lines().count(),
        4,
        "the base, held and amended commits are all there: {subjects}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:f.txt"]),
        "first"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "first"
    );
    remove(world.root.as_path());
}

/// What:
///  An amend with a pathspec while the held commit changes another file
///  keeps the held file and adds the amend's change once.
#[test]
fn an_amend_with_a_pathspec_keeps_the_held_other_file() {
    let (world, lock) = base_world("service-land-amend-pathspec");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "g.txt", "held g\n");
    first.captured = 10;
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut amend: CommitRequest = amend_with_files(
        &world,
        "amend",
        "amended f only",
        &[("f.txt", "amended f\n")],
    );
    amend.captured = 20;
    plant_lock(lock.as_path());
    let _outcomes = land_batch(&world.context, 2, std::slice::from_ref(&amend)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "amended f only\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:g.txt"]),
        "held g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:g.txt"]),
        "held g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "amended f"
    );
    remove(world.root.as_path());
}

/// What:
///  An amend typed while two commits of the branch wait waits behind both and lands after them,
///  keeping both held commits with their messages and files.
#[test]
fn an_amend_waits_behind_two_held_commits() {
    let (world, lock) = base_world("service-land-amend-two-held");
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "first f\n");
    first.captured = 10;
    let _a = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    let mut second: CommitRequest = request(&world, "second", "g.txt", "second g\n");
    second.captured = 20;
    let _b = land_batch(&world.context, 2, std::slice::from_ref(&second)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut amend: CommitRequest = amend_with_files(
        &world,
        "amend",
        "amended after two",
        &[
            ("f.txt", "first f\n"),
            ("g.txt", "second g\n"),
            ("h.txt", "amend h\n"),
        ],
    );
    amend.captured = 30;
    plant_lock(lock.as_path());
    let outcomes = land_batch(&world.context, 3, std::slice::from_ref(&amend)).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "amended after two\nmessage of second\nmessage of first\nbase\ninitial"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^^:f.txt"]),
        "first f"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:g.txt"]),
        "second g"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:h.txt"]),
        "amend h"
    );
    remove(world.root.as_path());
}

/// What:
///  An amend of a merge tip typed while an earlier commit is held lands after that commit
///  as one new commit on the branch as it is now.
/// Why:
///  The amend's commit keeps both parents of the merge it replaces;
///  the settlement must carry its change instead of keeping it as a merge commit it cannot move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldBehindLock(); amendOnMergeTip(); removeLock(); settle(); expect(HEAD.parents.length).toBe(1); expect(HEAD:f).toBe('amended f')
/// ```
#[test]
fn an_amend_of_a_merge_tip_lands_after_a_held_commit() {
    let (world, lock) = base_world("service-land-amend-merge-tip");
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(world.repo.join("side.txt"), b"side\n").expect("side file");
    git(world.repo.as_path(), &["add", "--", "side.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side work"],
    );
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("main.txt"), b"main\n").expect("main file");
    git(world.repo.as_path(), &["add", "--", "main.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=main work"],
    );
    git(
        world.repo.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=merge side",
            "side",
        ],
    );
    plant_lock(lock.as_path());
    let mut first: CommitRequest = request(&world, "first", "f.txt", "held f\n");
    first.captured = 10;
    let held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(held.as_slice(), [Outcome::Held { .. }]),
        "{held:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut amend: CommitRequest = amend_with_files(
        &world,
        "amend",
        "message of amended",
        &[("f.txt", "amended f\n")],
    );
    amend.captured = 20;
    plant_lock(lock.as_path());
    let (settled_ahead, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    let held_ahead: Option<Vec<PathBuf>> = settled_ahead.into_iter().find_map(|(earlier, outcome)| {
        if earlier.reference.bytes() != amend.reference.bytes() { return None; }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
        return None;
    });
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&amend), held_ahead).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "the amend is held behind the first: {outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s", "-3"]),
        "message of amended\nmessage of first\nmerge side",
        "the amend lands after the held commit"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["rev-list", "--parents", "-n", "1", "HEAD"]
        )
        .split_whitespace()
        .count(),
        2,
        "the carried amend has one parent"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:f.txt"]),
        "amended f",
        "the amended change is on the branch"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD^:f.txt"]),
        "held f",
        "the held commit keeps its content"
    );
    remove(world.root.as_path());
}

/// What:
///  A second commit prepared on a branch with no commit yet lands after the first held commit.
/// Why:
///  Both were prepared against the all-zero branch value;
///  the second is a root commit whose tree holds both files,
///  and once the first lands the second is carried from it instead of refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdRoot(); holdSecondRoot(); removeLock(); settle(); expect(subjects(fresh)).toEqual(['typed root', 'typed second'])
/// ```
#[test]
fn the_second_commit_of_an_unborn_branch_lands() {
    let world: World = world("service-land-unborn-second");
    let zero: String = "0".repeat(40);
    let fresh = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/fresh");
    let mut first: CommitRequest = built_request(&world, "root", "root.txt", &[]);
    first.reference = fresh.clone();
    first.base = zero.clone();
    let root_commit: String = first.commit.clone().expect("built root");
    let mut second: CommitRequest = built_request(&world, "second", "second.txt", &[]);
    std::fs::write(world.repo.join("root.txt"), b"root\n").expect("root file");
    std::fs::write(world.repo.join("second.txt"), b"second\n").expect("second file");
    git(
        world.repo.as_path(),
        &["add", "--", "root.txt", "second.txt"],
    );
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    second.commit = Some(git_text(
        world.repo.as_path(),
        &["commit-tree", tree.as_str(), "-m", "typed second"],
    ));
    second.reference = fresh;
    second.base = zero;
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/fresh"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/fresh.lock");
    plant_lock(lock.as_path());
    let first_outcomes = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(first_outcomes.as_slice(), [Outcome::Held { .. }]),
        "the first commit on the unborn branch is held: {first_outcomes:?}"
    );
    let second_outcomes =
        land_batch(&world.context, 2, std::slice::from_ref(&second)).expect("held");
    assert!(
        matches!(second_outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit on the unborn branch is held: {second_outcomes:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", root_commit.as_str()]),
        root_commit,
        "the first commit exists"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = settle_all(&world);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "--reverse", "--format=%s", "refs/heads/fresh"]
        ),
        "typed root\ntyped second",
        "both commits land in order"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "refs/heads/fresh:root.txt"]),
        "root"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", "refs/heads/fresh:second.txt"]
        ),
        "second"
    );
    remove(world.root.as_path());
}

/// What:
///  A second commit of a branch without a commit that names only its own file leaves the first commit's file on the branch.
/// Why:
///  `git commit -- second.txt` on such a branch records a tree with that one file,
///  and carrying it with the branch as it is now as the base reads the missing first file as a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdRoot('root.txt'); holdSecondRoot('second.txt'); removeLock(); settle(); expect(filesOf(fresh)).toEqual(['root.txt', 'second.txt'])
/// ```
#[test]
fn a_second_commit_of_an_unborn_branch_that_names_one_file_keeps_the_first_file() {
    let world: World = world("service-land-unborn-second-one-file");
    let zero: String = "0".repeat(40);
    let fresh = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/fresh");
    let mut first: CommitRequest = built_request(&world, "root", "root.txt", &[]);
    first.reference = fresh.clone();
    first.base = zero.clone();
    let root_commit: String = first.commit.clone().expect("built root");
    let mut second: CommitRequest = built_request(&world, "second", "second.txt", &[]);
    std::fs::write(world.repo.join("root.txt"), b"root\n").expect("root file");
    std::fs::write(world.repo.join("second.txt"), b"second\n").expect("second file");
    git(world.repo.as_path(), &["add", "--", "second.txt"]);
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["reset", "--quiet"]);
    second.commit = Some(git_text(
        world.repo.as_path(),
        &["commit-tree", tree.as_str(), "-m", "typed second"],
    ));
    second.reference = fresh;
    second.base = zero;
    git(
        world.repo.as_path(),
        &["symbolic-ref", "HEAD", "refs/heads/fresh"],
    );
    let lock: PathBuf = world.repo.join(".git/refs/heads/fresh.lock");
    plant_lock(lock.as_path());
    let first_outcomes = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    assert!(
        matches!(first_outcomes.as_slice(), [Outcome::Held { .. }]),
        "the first commit on the unborn branch is held: {first_outcomes:?}"
    );
    let second_outcomes =
        land_batch(&world.context, 2, std::slice::from_ref(&second)).expect("held");
    assert!(
        matches!(second_outcomes.as_slice(), [Outcome::Held { .. }]),
        "the second commit on the unborn branch is held: {second_outcomes:?}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", root_commit.as_str()]),
        root_commit,
        "the first commit exists"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = settle_all(&world);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "--reverse", "--format=%s", "refs/heads/fresh"]
        ),
        "typed root\ntyped second",
        "both commits land in order"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "refs/heads/fresh:root.txt"]),
        "root",
        "the file only the first commit names stays on the branch"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["show", "refs/heads/fresh:second.txt"]
        ),
        "second"
    );
    remove(world.root.as_path());
}

/// What:
///  A merge conclusion of two parents held behind an earlier commit lands on the moved branch
///  with the moved tip and the other branch as its parents.
/// Why:
///  The reclaimed merge keeps the second parent in the history and brings the merge's tree onto the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldMergeConclusion(); removeLock(); settle(); expect(HEAD.parents).toEqual([first, B]); expect(isAncestor(B, HEAD)).toBe(true)
/// ```
#[test]
fn a_merge_conclusion_held_behind_a_commit_lands_on_the_moved_branch() {
    let (world, lock) = base_world("service-land-merge-conclusion-carried");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(world.repo.join("side.txt"), b"side\n").expect("side file");
    git(world.repo.as_path(), &["add", "--", "side.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=side work"],
    );
    let side: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(world.repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        world.repo.as_path(),
        &["merge", "--quiet", "--no-commit", "--no-ff", "side"],
    );
    let tree: String = git_text(world.repo.as_path(), &["write-tree"]);
    git(world.repo.as_path(), &["merge", "--abort"]);
    let merge_commit: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            base.as_str(),
            "-p",
            side.as_str(),
            "-m",
            "conclusion of merge",
        ],
    );
    plant_lock(lock.as_path());
    let first: CommitRequest = request(&world, "first", "f.txt", "held f\n");
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut conclusion: CommitRequest = request(&world, "conclude", "f.txt", "held f\n");
    conclusion.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main");
    conclusion.base = base.clone();
    conclusion.changes = Vec::new();
    conclusion.commit = Some(merge_commit);
    plant_lock(lock.as_path());
    let (settled_ahead, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    let held_ahead: Option<Vec<PathBuf>> = settled_ahead.into_iter().find_map(|(earlier, outcome)| {
        if earlier.reference.bytes() != conclusion.reference.bytes() { return None; }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
        return None;
    });
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&conclusion), held_ahead).expect("held");
    assert!(
        matches!(outcomes.as_slice(), [Outcome::Held { .. }]),
        "{outcomes:?}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = settle_all(&world);
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "--max-count=1", "HEAD"],
    )
    .split_whitespace()
    .map(str::to_string)
    .collect();
    assert_eq!(
        parents.len(),
        3,
        "the carried merge conclusion has two parents: {parents:?}"
    );
    assert_eq!(parents[2], side, "the other branch stays the second parent");
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "-1", "--format=%s"]),
        "conclusion of merge",
        "the merge conclusion's message is kept"
    );
    git(
        world.repo.as_path(),
        &["merge-base", "--is-ancestor", side.as_str(), "HEAD"],
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["show", "HEAD:side.txt"]),
        "side",
        "the merged branch's file is on the branch"
    );
    remove(world.root.as_path());
}

/// What:
///  A merge conclusion that cannot be carried is told it stays kept and names `git merge` of its kept ref.
/// Why:
///  A merge conclusion with more than two parents cannot be carried;
///  `git merge` of the kept commit brings its content and keeps every parent in the history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldMergeConclusion(); expect(words).not.toContain('lands after the earlier'); expect(words).toContain('git merge `refs/cli-git/kept/2`')
/// ```
#[test]
fn a_merge_conclusion_held_behind_a_commit_is_told_it_stays_kept() {
    let (world, lock) = base_world("service-land-merge-conclusion-words");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    let initial: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD^"])
        .trim()
        .to_string();
    std::fs::write(world.repo.join("third.txt"), b"third\n").expect("third file");
    git(world.repo.as_path(), &["add", "--", "third.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=third"],
    );
    let third: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(
        world.repo.as_path(),
        &["reset", "--hard", "--quiet", base.as_str()],
    );
    plant_lock(lock.as_path());
    let first: CommitRequest = request(&world, "first", "f.txt", "held f\n");
    let _held = land_batch(&world.context, 1, std::slice::from_ref(&first)).expect("held");
    std::fs::remove_file(lock.as_path()).expect("lock goes while preparing");
    let mut conclusion: CommitRequest = built_request(
        &world,
        "conclude",
        "m.txt",
        &[base.as_str(), initial.as_str(), third.as_str()],
    );
    conclusion.reference = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main");
    conclusion.base = base.clone();
    plant_lock(lock.as_path());
    let (settled_ahead, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    let held_ahead: Option<Vec<PathBuf>> = settled_ahead.into_iter().find_map(|(earlier, outcome)| {
        if earlier.reference.bytes() != conclusion.reference.bytes() { return None; }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
        return None;
    });
    let outcomes = crate::the_background_commit_helper::landing_commits::service_land::land_batch_with_held_ahead(&world.context, 2, std::slice::from_ref(&conclusion), held_ahead).expect("held");
    let words: String = match &outcomes[0] {
        Outcome::Held {
            words,
            ..
        } => words.clone(),
        other => panic!("the merge conclusion is held: {other:?}"),
    };
    assert!(
        !words.contains("lands after the earlier held commit"),
        "the held answer does not promise the merge conclusion lands after the earlier commit: {words}"
    );
    assert!(
        words.contains("git merge -- refs/worktree/cli-git-service/2"),
        "the held answer names the command that lands it: {words}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = settle_all(&world);
    assert_eq!(
        git_text(world.repo.as_path(), &["log", "--format=%s"]),
        "message of first\nbase\ninitial",
        "the merge conclusion is kept and not carried"
    );
    remove(world.root.as_path());
}

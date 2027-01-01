//! Controls for the wrapper's side of after-commit work.

use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::OnTheRemote;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::PUSH_QUEUED_AFTER;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::queued_push_notices;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::Platform;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::Activation;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    Holding,
    Verdict,
    holding_in,
    pid_of,
};
use std::time::Duration;

/// How long the child this control started is waited for once it has been killed.
/// Why:
///  `FIXTURE_GIT_BOUND`,
///  the bound the crate gives one child a control waits on,
///  and the measurement that sizes it is the same one:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so sixty seconds is more than ten times it.
///  A `sleep` a `SIGKILL` ended is reaped at once,
///  so only a hang reaches this bound.
const A_CHILD_ENDS_WITHIN: Duration = FIXTURE_GIT_BOUND;

const OID: &str = "0123456789abcdef0123456789abcdef01234567";
const PARENT: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn handoff(
    root: &std::path::Path,
    activation: Activation,
) -> ServiceHandoff {
    return ServiceHandoff {
        config: ClientConfig {
            address: Bind::Path(root.join("no-service.sock")),
            activation,
            start_wait: Duration::from_millis(100),
            heartbeat_silence: Duration::from_secs(1),
            start_watch: None,
            keep_fresh: None,
            answer_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING,
            withdraw_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
            extra_wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
            start_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING,
            waiting_notice_after: Duration::from_secs(60),
        },
        repository: root.join("worktree"),
        git_dir: root.join("common"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        parent: PARENT.to_string(),
    };
}

/// A handoff writes one pending record per handed-over kind,
/// named for the kind and the commit,
/// before it wakes anyone;
///  with no way to start a service it says so plainly and leaves the records for the next wake.
#[test]
fn the_records_are_written_before_the_wake_and_survive_a_failed_one() {
    let root: std::path::PathBuf = fixture("handoff-records");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let mut sink: Vec<u8> = Vec::new();
    let failure = hand_over(&handoff, OID, &mut sink).expect_err("no service can be started");
    // The commit landed, so the failure says the work was not handed over, never that the commit was not made.
    assert_eq!(
        failure,
        ClientFailure::WorkNotHandedOver(String::from(
            "this account cannot start the commit service on demand"
        ))
    );
    let pending: std::path::PathBuf =
        state_directory(work_directory(handoff.git_dir.as_path()).as_path(), PENDING);
    let mut found: Vec<String> = std::fs::read_dir(pending)
        .expect("pending")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    found.sort();
    // Each record is named by its own id, which for the push carries the branch as well as the commit.
    let mut expected: Vec<String> = HANDED_OVER
        .iter()
        .map(|kind| {
            return WorkItem {
                kind: *kind,
                repository: PathBuf::new(),
                git_dir: PathBuf::new(),
                branch_ref: handoff
                    .reference
                    .text()
                    .expect("a branch name that is text")
                    .to_string(),
                oid: String::from(OID),
                parent: String::from(PARENT),
                created: String::new(),
                tries: 0,
                transport: false,
            }
            .id();
        })
        .collect();
    expected.sort();
    assert_eq!(found, expected);
    remove(root.as_path());
}

/// A second handoff of the same commit adds nothing (the record names are derived),
/// so a retry cannot duplicate work.
#[test]
fn a_repeated_handoff_adds_no_second_record() {
    let root: std::path::PathBuf = fixture("handoff-repeat");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let mut sink: Vec<u8> = Vec::new();
    let _first = hand_over(&handoff, OID, &mut sink);
    let _second = hand_over(&handoff, OID, &mut sink);
    let pending: std::path::PathBuf =
        state_directory(work_directory(handoff.git_dir.as_path()).as_path(), PENDING);
    assert_eq!(
        std::fs::read_dir(pending).expect("pending").count(),
        HANDED_OVER.len()
    );
    remove(root.as_path());
}

/// A review record is left only where the worktree keeps a shadow log;
/// elsewhere the handed-over kinds are all there is.
#[test]
fn a_review_record_is_left_only_where_the_repository_keeps_a_shadow_log() {
    let root: std::path::PathBuf = fixture("handoff-review");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let pending: std::path::PathBuf =
        state_directory(work_directory(handoff.git_dir.as_path()).as_path(), PENDING);
    let mut sink: Vec<u8> = Vec::new();
    let _without = hand_over(&handoff, OID, &mut sink);
    assert!(
        !pending
            .join(format!("{}-{OID}", WorkKind::Review.name()))
            .exists()
    );
    let log: std::path::PathBuf = handoff
        .repository
        .join(crate::reviewing_landed_commits_against_standards::which_commits_get_a_review::TRACKED_LOG_RELATIVE);
    std::fs::create_dir_all(log.parent().expect("parent")).expect("directory");
    std::fs::write(log.as_path(), "").expect("log");
    let _with = hand_over(&handoff, PARENT, &mut sink);
    assert!(
        pending
            .join(format!("{}-{PARENT}", WorkKind::Review.name()))
            .exists()
    );
    assert_eq!(
        std::fs::read_dir(pending).expect("pending").count(),
        2 * HANDED_OVER.len() + 1
    );
    remove(root.as_path());
}

/// Every file under a directory,
/// recursively.
fn files_under(directory: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(listing) = std::fs::read_dir(directory) {
        for entry in listing.flatten() {
            let path: std::path::PathBuf = entry.path();
            if path.is_dir() {
                found.extend(files_under(path.as_path()));
            } else {
                found.push(path);
            }
        }
    }
    return found;
}

/// Whether `needle` occurs in `bytes`.
fn contains_bytes(
    bytes: &[u8],
    needle: &[u8],
) -> bool {
    return bytes.windows(needle.len()).any(|window| {
        return window == needle;
    });
}

/// The credential never reaches a file:
/// every byte under the worktree and the Git directory is scanned,
/// after records were written,
/// and a positive control shows the scan reads the records.
#[test]
fn the_on_disk_work_items_never_hold_the_key() {
    const SECRET: &str = "test-key-not-a-secret-on-disk";
    let root: std::path::PathBuf = fixture("handoff-key-disk");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let log: std::path::PathBuf = handoff
        .repository
        .join(crate::reviewing_landed_commits_against_standards::which_commits_get_a_review::TRACKED_LOG_RELATIVE);
    std::fs::create_dir_all(log.parent().expect("parent")).expect("directory");
    std::fs::write(log.as_path(), "").expect("log");
    let key: ReviewKey = ReviewKey::new(SECRET).expect("a key");
    let mut sink: Vec<u8> = Vec::new();
    let _result = hand_over_with_key(&handoff, OID, Some(&key), &mut sink);
    let files: Vec<std::path::PathBuf> = files_under(root.as_path());
    let records: usize = files
        .iter()
        .filter(|path| {
            return path.to_string_lossy().contains(OID);
        })
        .count();
    assert_eq!(
        records,
        HANDED_OVER.len() + 1,
        "the scan sees the records, review included"
    );
    for path in &files {
        let bytes: Vec<u8> = std::fs::read(path).expect("a readable file");
        assert!(
            !contains_bytes(bytes.as_slice(), SECRET.as_bytes()),
            "{} holds the key",
            path.display()
        );
    }
    assert!(
        !String::from_utf8_lossy(sink.as_slice()).contains(SECRET),
        "the notices never print the key"
    );
    remove(root.as_path());
}

/// The wake message that reaches the service carries the key,
/// and carries none when there is none.
#[test]
fn the_wake_message_carries_the_key_to_the_service() {
    const SECRET: &str = "test-key-not-a-secret-on-the-wire";
    let root: std::path::PathBuf = fixture("handoff-key-wire");
    let name: String = format!("cli-git-test-wake-key-{}", std::process::id());
    let mut config: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    config.config.address = Bind::Abstract(name.clone());
    let listener: std::os::unix::net::UnixListener =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind(&Bind::Abstract(name))
            .expect("fake service socket");
    let received: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::clone(&received);
    let server: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        use std::io::{
            BufRead,
            Write,
        };
        for _ in 0..2 {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let welcome: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                    version: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                    release: Some(String::from(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE)),
                },
            );
            let _written = writeln!(stream, "{welcome}");
            let mut line: String = String::new();
            let _read = std::io::BufReader::new(&stream).read_line(&mut line);
            sink.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(line);
        }
    });
    let mut notices: Vec<u8> = Vec::new();
    let key: ReviewKey = ReviewKey::new(SECRET).expect("a key");
    hand_over_with_key(&config, OID, Some(&key), &mut notices).expect("woken with a key");
    hand_over_with_key(&config, PARENT, None, &mut notices).expect("woken without a key");
    let _joined = server.join();
    let lines: Vec<String> = received
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    assert_eq!(lines.len(), 2);
    match crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client(
        lines[0].trim_end(),
    ) {
        Ok(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage::Work {
            review_key,
            git_dir,
            push_programs,
        }) => {
            assert_eq!(review_key, Some(key));
            assert_eq!(git_dir, config.git_dir);
            // The records this wake is about are the commit's upkeep and review; a push of a landed commit comes from the
            //  landing, which holds the request's programs itself.
            assert!(
                push_programs.is_empty(),
                "no push record was announced by this wake"
            );
        }
        other => panic!("not a work message: {other:?}"),
    }
    assert!(matches!(
        crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client(
            lines[1].trim_end()
        ),
        Ok(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage::Work {
                review_key: None,
                ..
            }
        )
    ));
    remove(root.as_path());
}

/// What:
///  A stopping service's `Unavailable` refusal of a work wake leaves the push hand-over silent and its records queued.
/// Why:
///  A service that is just stopping never took the work,
///  and the records wait for the next service,
///  so the command ends as it did before and prints no error for it.
#[test]
fn a_stopping_services_unavailable_answer_leaves_the_push_hand_over_silent_and_queued() {
    let root: std::path::PathBuf = fixture("handoff-stopping-unavailable");
    let name: String = format!("cli-git-test-handoff-stopping-{}", std::process::id());
    let mut config: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    config.config.address = Bind::Abstract(name.clone());
    let listener: std::os::unix::net::UnixListener =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind(&Bind::Abstract(name))
            .expect("fake service socket");
    let server: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        use std::io::{
            BufRead,
            Write,
        };
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let welcome: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
            &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                version: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                release: Some(String::from(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE)),
            },
        );
        let _written = writeln!(stream, "{welcome}");
        let mut line: String = String::new();
        let _read = std::io::BufReader::new(&stream).read_line(&mut line);
        let refused: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
            &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Failed {
                id: String::new(),
                code: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode::Unavailable,
                cause: None,
            },
        );
        let _answered = writeln!(stream, "{refused}");
    });
    let mut notices: Vec<u8> = Vec::new();
    hand_over(&config, OID, &mut notices)
        .expect("a stopping service leaves the hand-over silent and successful");
    let _joined = server.join();
    assert!(
        notices.is_empty(),
        "the person reads no error for a service that is stopping: {}",
        String::from_utf8_lossy(&notices)
    );
    let pending: std::path::PathBuf =
        state_directory(work_directory(config.git_dir.as_path()).as_path(), PENDING);
    assert_eq!(
        std::fs::read_dir(pending)
            .expect("pending")
            .flatten()
            .filter(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("maintenance-");
            })
            .count(),
        1,
        "the record stays pending for the next service"
    );
    remove(root.as_path());
}

/// What:
///  A gate that blocks the backup forgets the record an earlier release named as well as this release's.
/// Why:
///   `promote_the_push` moves a held record of an earlier release,
/// named by the kind and the commit alone,
///  into `pending` under that name;
/// a blocked gate that removed only this release's name would leave it there,
/// and the next wake would push a commit the gate kept local.
#[test]
fn a_blocked_gate_forgets_a_record_an_earlier_release_named() {
    let root: std::path::PathBuf = fixture("handoff-blocked-gate-earlier-name");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let pending: std::path::PathBuf = state_directory(work.as_path(), PENDING);
    std::fs::create_dir_all(pending.as_path()).expect("a state directory");
    std::fs::write(pending.join(item.id_before_the_branch()), item.encode())
        .expect("a record an earlier release left");
    let woken: Woken = Woken::default();
    let _unkept: Option<String> = forget_the_push(
        &handoff,
        OID,
        "final-newline: the file does not end with a newline",
        &woken,
    );
    assert!(
        !pending.join(item.id()).exists(),
        "no record waits under this release's name"
    );
    assert!(
        !pending.join(item.id_before_the_branch()).exists(),
        "the record an earlier release named is forgotten too"
    );
    assert_eq!(
        woken.1.borrow().len(),
        1,
        "the service is told the records can no longer run"
    );
    let told: Vec<String> = woken.1.borrow()[0].1.clone();
    assert!(
        told.contains(&item.id()) && told.contains(&item.id_before_the_branch()),
        "under both names the records were removed by: {told:?}"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, ""),
        Ok(()),
        "a later hold asks nothing of a blocked id"
    );
    assert!(
        !state_directory(
            work.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD
        )
        .join(item.id())
        .exists(),
        "the blocked verdict stands, so the push is not held again"
    );
    // The verdict keeps the branch and the gate's words, because the next push of that branch reads them to know where it must stop
    //  and every command reads them to say why.
    let verdicts: Vec<
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict,
    > = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path());
    assert_eq!(
        verdicts,
        vec![
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict {
                branch_ref: String::from("refs/heads/main"),
                commit: String::from(OID),
                reason: String::from("final-newline: the file does not end with a newline"),
            }
        ],
        "one verdict, with its branch, its commit and its words"
    );
    remove(root.as_path());
}

/// What:
///  The verdict a commit writes into its held push record flushes neither the record nor its directory,
/// and the record still holds the verdict whole.
/// Why:
///   Native Git's commit makes no sync,
/// so a commit's answer may wait on none of the wrapper's own
///  (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`);
/// a commit that flushed here waited on a filesystem commit before it could exit.
/// The record is staged beside its name and published by one rename,
/// so a kill leaves the verdict and a machine crash leaves the record the gate found,
///  which `held_push_holder_and_verdict.rs` settles as a record with no verdict.
#[test]
fn the_verdict_a_commit_records_flushes_nothing() {
    let root: std::path::PathBuf = fixture("handoff-verdict-no-flush");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    // The positive control: the recorders do report the flushes of the writer that keeps them.
    let probe: std::path::PathBuf = root.join("probe.json");
    std::fs::write(probe.as_path(), b"before\n").expect("a record to replace");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file(
        probe.as_path(),
        b"after\n",
    )
    .expect("the synced writer");
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs(),
        vec![probe.clone()],
        "the synced writer flushes the record"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs().len(),
        1,
        "and its directory once"
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs();
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs(
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, "1/2/3")
        .expect("the push is held");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs();
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs(
    );
    promote_the_push(&handoff, OID).expect("the gate approved the backup");
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs(),
        Vec::<std::path::PathBuf>::new(),
        "a pass is written without a flush"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs(),
        Vec::<std::path::PathBuf>::new(),
        "and its directory is not flushed either"
    );
    let pending: std::path::PathBuf = state_directory(work.as_path(), PENDING).join(item.id());
    let record: String = std::fs::read_to_string(pending.as_path())
        .expect("the record the pass moved into the queue");
    assert!(
        record.contains("\"verdict\":\"passed\""),
        "the record holds the whole verdict: {record}"
    );
    remove(root.as_path());
}

/// What:
///  Age one pending record to `when`,
///  so a control decides what the bound has already passed instead of waiting for it.
/// Why:
///   The queued-push line is decided by the record's own modification time against the instant the command reads,
///  and the control this serves once simulated the wait with an instant one second past the bound:
///  a record written more than that second after the instant was captured was then younger than the bound and counted as
///  a push in flight,
///  which failed the control whenever this host took longer than a second to write it
///  (measured on 2026-11-11:
///  two seconds of added delay between the capture and the second record reproduced the failure of
///  `a_push_record_no_service_has_taken_is_named_as_queued_once_it_has_waited` exactly).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// utimes(pendingRecordOf(item), when)
/// ```
fn age_the_pending_record(
    work: &std::path::Path,
    item: &WorkItem,
    when: std::time::SystemTime,
) {
    let pending: std::path::PathBuf = state_directory(work, PENDING).join(item.id());
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the pending record")
        .set_modified(when)
        .expect("the record is aged");
}

/// A push record the wrapper promoted and no service has taken says the push is queued,
/// and one that has just been queued is a push in flight.
#[test]
fn a_push_record_no_service_has_taken_is_named_as_queued_once_it_has_waited() {
    let root: std::path::PathBuf = fixture("handoff-queued-push");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(work.as_path(), &item)
        .expect("the push record is queued");
    let now: std::time::SystemTime = std::time::SystemTime::now();
    assert!(
        queued_push_notices(
            handoff.git_dir.as_path(),
            now,
            &TheRemoteHolds(false),
            &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),)
        .is_empty(),
        "a record younger than the bound is a push in flight, and nothing is said about it"
    );
    // The wait the bound names is put on the record itself, so no load between the capture and the write can make a record this
    //  control queued look fresher than the instant it asks about.
    let waited: std::time::SystemTime = now + PUSH_QUEUED_AFTER + Duration::from_secs(1);
    age_the_pending_record(work.as_path(), &item, now - Duration::from_secs(1));
    let said: Vec<String> = queued_push_notices(
        handoff.git_dir.as_path(),
        waited,
        &TheRemoteHolds(false),
        &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
    assert_eq!(said.len(), 1, "one line: {said:?}");
    assert!(
        said[0].contains(OID),
        "the line names the commit: {}",
        said[0]
    );
    assert!(
        said[0].contains("is queued for its push from refs/heads/main"),
        "{}",
        said[0]
    );
    assert!(
        said[0].contains("has not been made yet"),
        "the line claims only what is known: {}",
        said[0]
    );
    assert!(said[0].contains("needs no further commit"), "{}", said[0]);
    // A second waiting push is counted rather than named: the list of a container's unserved commits has no end.
    let second: WorkItem = push_item(
        &handoff,
        PARENT,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(work.as_path(), &second)
        .expect("a second push record is queued");
    age_the_pending_record(work.as_path(), &second, now);
    let more: Vec<String> = queued_push_notices(
        handoff.git_dir.as_path(),
        waited,
        &TheRemoteHolds(false),
        &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
    assert_eq!(
        more.len(),
        2,
        "the oldest is named and the rest counted: {more:?}"
    );
    assert_eq!(more[0], said[0], "the oldest keeps its line");
    assert!(
        more[1].contains("1 more commit is queued for its push the same way"),
        "{}",
        more[1]
    );
    // The line is the record's: a service that takes it leaves nothing to name.
    let claimed: Option<crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
            &[WorkKind::Push],
        )
        .expect("a claim");
    assert!(claimed.is_some(), "the service took the oldest record");
    let taken: Vec<String> = queued_push_notices(
        handoff.git_dir.as_path(),
        waited,
        &TheRemoteHolds(false),
        &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
    assert_eq!(
        taken.len(),
        1,
        "a claimed record is no longer waiting: {taken:?}"
    );
    assert!(
        taken[0].contains(format!("the commit {PARENT} is queued").as_str())
            && taken[0].contains(format!("waits behind the push of {OID}").as_str()),
        "the claimed record is named only as the push the waiting one is behind: {}",
        taken[0]
    );
    remove(root.as_path());
}

/// What:
///  A push record waiting in `pending` whose commit Git holds in the branch's remote is settled as done and not said,
/// and a record that still waits wakes the service.
/// Why:
///   A person's own `git push` after a record was left makes the commit as published as the service's push would have,
/// and the line that reads the record must not outlive it:
/// on 2026-11-13 a hand push of
///  `integrate/git-policy-cli-pass-25-for-alpha-23` left every command of that worktree saying the push had not been made
///  although `HEAD` equalled its upstream.
/// The wake is what leaves nothing waiting for a commit no one will make.
#[test]
fn a_queued_push_the_remote_already_holds_is_settled_and_not_said() {
    let root: std::path::PathBuf = fixture("handoff-queued-settled");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(work.as_path(), &item)
        .expect("the push record is queued");
    let now: std::time::SystemTime = std::time::SystemTime::now();
    age_the_pending_record(work.as_path(), &item, now - Duration::from_secs(1));
    let waited: std::time::SystemTime = now + PUSH_QUEUED_AFTER + Duration::from_secs(1);
    let woken: Woken = Woken::default();
    // A record the branch's remote does not hold is named, and the command wakes the service that can take it.
    assert_eq!(
        queued_push_notices(
            handoff.git_dir.as_path(),
            waited,
            &TheRemoteHolds(false),
            &woken, &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),)
        .len(),
        1,
        "a record that waits is named"
    );
    assert_eq!(
        woken.0.borrow().len(),
        1,
        "the service is told to look at a repository whose record waits"
    );
    // The person's push made the commit: the record goes where a push that was made is kept, and nothing is said about it.
    let pending: std::path::PathBuf = state_directory(work.as_path(), PENDING).join(item.id());
    let done: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    )
    .join(item.id());
    let settling: Woken = Woken::default();
    assert_eq!(
        queued_push_notices(
            handoff.git_dir.as_path(),
            waited,
            &TheRemoteHolds(true),
            &settling, &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),),
        Vec::<String>::new(),
        "a commit the branch's remote holds is not queued"
    );
    assert_eq!(
        settling.1.borrow().len(),
        1,
        "the service is told the settled record can no longer run"
    );
    assert_eq!(
        settling.1.borrow()[0].1,
        vec![item.id()],
        "by the id the service holds its values against"
    );
    assert!(!pending.exists(), "the record left `pending`");
    assert!(
        done.exists(),
        "and is known to the queue as a push that was made"
    );
    let settled_text: String =
        std::fs::read_to_string(done.as_path()).expect("the settled push record");
    assert!(
        WorkItem::settled_at_of(settled_text.as_str()).is_some(),
        "a push settled from pending carries the reading it was settled by"
    );
    assert_eq!(
        queued_push_notices(
            handoff.git_dir.as_path(),
            waited,
            &TheRemoteHolds(true),
            &Woken::default(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),),
        Vec::<String>::new(),
        "settled once"
    );
    remove(root.as_path());
}

/// The wake a control gives:
/// a control of the line reaches no service,
/// and a record it settles stays runnable either way.
fn the_service_is_not_woken() -> crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::NothingWoken{
    return crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::NothingWoken;
}

/// What a command is told about a held record the repository proves the remote already holds.
struct TheRemoteHolds(bool);

impl crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::RemoteRecord for TheRemoteHolds {
    fn on_the_remote(
        &self,
        _reference: &str,
        _commit: &str,
    ) -> OnTheRemote {
        return if self.0 {
            OnTheRemote::There
        } else {
            OnTheRemote::NotThere
        };
    }
}

/// A held push whose commit a later push carried is settled as done and no longer said,
/// and one the remote does not hold keeps its line.
#[test]
fn a_held_push_the_remote_already_holds_is_settled_and_not_said() {
    let root: std::path::PathBuf = fixture("handoff-held-settled");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, "").expect("the push is held");
    let held: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    )
    .join(item.id());
    let done: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    )
    .join(item.id());
    // The state the record describes: Git's record of the branch's remote does not hold the commit, so the line stands.
    assert_eq!(
        held_push_notices(
            handoff.git_dir.as_path(),
            &TheRemoteHolds(false),
            &the_service_is_not_woken()
        )
        .len(),
        1
    );
    assert!(held.exists(), "a proof that says no settles nothing");
    // A later push of the branch carried the commit: the record is settled where a finished push goes, and nothing is said.
    let settling: Woken = Woken::default();
    assert_eq!(
        held_push_notices(handoff.git_dir.as_path(), &TheRemoteHolds(true), &settling),
        Vec::<String>::new(),
        "a commit the remote holds is not held"
    );
    assert!(!held.exists(), "the record left the held state");
    assert!(
        done.exists(),
        "and is known to the queue as a push that was made"
    );
    let settled_text: String =
        std::fs::read_to_string(done.as_path()).expect("the settled push record");
    assert!(
        WorkItem::settled_at_of(settled_text.as_str()).is_some(),
        "a push settled from held carries the reading it was settled by"
    );
    assert_eq!(
        settling.1.borrow().len(),
        1,
        "the service is told the settled record can no longer run"
    );
    assert_eq!(
        settling.1.borrow()[0].1,
        vec![item.id()],
        "by the id the service holds its values against"
    );
    // Settled once, so a second command says nothing either.
    assert_eq!(
        held_push_notices(
            handoff.git_dir.as_path(),
            &TheRemoteHolds(true),
            &the_service_is_not_woken()
        ),
        Vec::<String>::new()
    );
    remove(root.as_path());
}

/// What:
///  A holder text naming a process that has ended,
/// spelled as `this_command` spells one.
/// Why:
///  The settlement turns on that proof,
/// and a process a control starts and waits for is the one holder it can make without a race.
fn a_command_that_has_ended() -> String {
    // Only a child that outlives the read of its identity has one: a child that has already ended, or a zombie the
    // parent has not reaped yet, answers "gone" (`process_identity.rs`), and a `true` raced this read in about one
    // run in ten.
    let mut child: std::process::Child =
        spawn_owned(std::process::Command::new("sleep").arg("30")).expect("a child starts");
    let pid: u32 = child.id();
    let birth: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
        .expect("the table is readable")
        .expect("the child runs");
    let _ended = child.kill();
    let _waited = wait_within(child, A_CHILD_ENDS_WITHIN);
    return format!(
        "{}/{pid}/{birth}",
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id()
    );
}

/// What:
///  A held push record whose command left a verdict,
/// as the command wrote it before it settled the record itself.
/// Why:
///  A command killed between its gate and its promote or forget leaves exactly this,
/// and the next command is what settles it.
fn held_with_verdict(
    handoff: &ServiceHandoff,
    commit: &str,
    holding: &Holding,
) -> (WorkItem, std::path::PathBuf) {
    let item: WorkItem = push_item(
        handoff,
        commit,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let path: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    )
    .join(item.id());
    std::fs::create_dir_all(path.parent().expect("the held directory")).expect("a state directory");
    let record: String =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::with_holding(
            item.encode().as_str(),
            holding,
        )
        .expect("one record");
    std::fs::write(path.as_path(), record.as_bytes()).expect("a record a killed command left");
    return (item, path);
}

/// What:
///  The wake a control records,
/// so the command that released a push can be shown to have told the service.
/// Why:
///   A released record that nobody is woken for waits for the next commit,
/// which is the wait this settlement exists to end.
/// The woken directories and the forgotten records,
/// as the seam recorded them.
#[derive(Default)]
struct Woken(
    std::cell::RefCell<Vec<std::path::PathBuf>>,
    std::cell::RefCell<Vec<(std::path::PathBuf, Vec<String>)>>,
);

impl crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::WakeTheService for Woken {
    fn wake(
        &self,
        git_dir: &std::path::Path,
    ) -> crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::WakeAnswer {
        self.0.borrow_mut().push(git_dir.to_path_buf());
        return crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::WakeAnswer::Read;
    }

    fn forget_programs(
        &self,
        git_dir: &std::path::Path,
        records: &[String],
    ) {
        self.1
            .borrow_mut()
            .push((git_dir.to_path_buf(), records.to_vec()));
    }
}

/// What:
///  A held push whose command recorded a pass and then died is released by the next command,
/// and the service is woken for it.
/// Why:
///   The commit's checks cleared it,
/// so the hold may end,
/// and the command that would have promoted the record is gone:
///  the words the record holds are the only statement that its gate approved the backup.
#[test]
fn a_held_push_whose_command_left_a_pass_is_released_by_the_next_command() {
    let root: std::path::PathBuf = fixture("handoff-held-pass");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let dead: String = a_command_that_has_ended();
    let holding: Holding = Holding {
        holder: dead,
        verdict: Verdict::Passed,
        reason: String::new(),
    };
    let (item, held) = held_with_verdict(&handoff, OID, &holding);
    let woken: Woken = Woken::default();
    let said: Vec<String> =
        held_push_notices(handoff.git_dir.as_path(), &TheRemoteHolds(false), &woken);
    assert_eq!(said.len(), 1, "the released push is named once: {said:?}");
    assert!(said[0].contains(OID), "{}", said[0]);
    assert!(
        said[0].contains("is queued for its push from refs/heads/main"),
        "the release is said as a queued push: {}",
        said[0]
    );
    assert!(!held.exists(), "the record is no longer held");
    assert!(
        state_directory(work.as_path(), PENDING)
            .join(item.id())
            .exists(),
        "and waits for the service in `pending`"
    );
    assert_eq!(woken.0.borrow().len(), 1, "the service was told to look");
    remove(root.as_path());
}

/// What:
///  A held push whose command recorded a refusal and then died is settled into that verdict.
/// Why:
///   A commit a policy blocked stays local,
/// so the record must not become runnable,
/// and the verdict the next push of the branch stops before must be written from the words the record kept.
#[test]
fn a_held_push_whose_command_left_a_refusal_is_settled_into_that_verdict() {
    let root: std::path::PathBuf = fixture("handoff-held-refusal");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let holding: Holding = Holding {
        holder: a_command_that_has_ended(),
        verdict: Verdict::Blocked,
        reason: String::from("final-newline: the file does not end with a newline"),
    };
    let (item, held) = held_with_verdict(&handoff, OID, &holding);
    let woken: Woken = Woken::default();
    let said: Vec<String> =
        held_push_notices(handoff.git_dir.as_path(), &TheRemoteHolds(false), &woken);
    assert!(
        said.is_empty(),
        "a refused push is not said as held: {said:?}"
    );
    assert!(!held.exists(), "the record left the held state");
    assert!(
        !state_directory(work.as_path(), PENDING)
            .join(item.id())
            .exists(),
        "and never becomes runnable"
    );
    assert!(
        woken.0.borrow().is_empty(),
        "nothing is pushed, so nothing is woken"
    );
    assert_eq!(
        woken.1.borrow().len(),
        1,
        "the service is told the record whose commit stays local can no longer run"
    );
    assert_eq!(
        woken.1.borrow()[0].1,
        vec![item.id()],
        "by the id the service holds its values against"
    );
    let verdicts: Vec<
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict,
    > = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path());
    assert_eq!(
        verdicts,
        vec![
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict {
                branch_ref: String::from("refs/heads/main"),
                commit: String::from(OID),
                reason: String::from("final-newline: the file does not end with a newline"),
            }
        ],
        "the verdict the next push of the branch stops before, with the gate's own words"
    );
    remove(root.as_path());
}

/// What:
///  A held push whose command died before any verdict names that command and what carries the commit instead.
/// Why:
///   The record states no verdict,
/// so nothing stops a push of the branch and the next push carries the commit;
/// the line says that rather than claiming the commit stays local,
/// and it names the command whose answer will never come and what the person can do instead.
#[test]
fn a_held_push_whose_command_is_gone_says_so_and_names_what_sends_it() {
    let root: std::path::PathBuf = fixture("handoff-held-gone");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let dead: String = a_command_that_has_ended();
    let pid: i64 = pid_of(dead.as_str()).expect("the holder names a process");
    let holding: Holding = Holding {
        holder: dead,
        verdict: Verdict::Undecided,
        reason: String::new(),
    };
    let (_item, held) = held_with_verdict(&handoff, OID, &holding);
    let woken: Woken = Woken::default();
    let said: Vec<String> =
        held_push_notices(handoff.git_dir.as_path(), &TheRemoteHolds(false), &woken);
    assert_eq!(said.len(), 1, "one line: {said:?}");
    assert!(
        said[0].contains(format!("process {pid}").as_str()),
        "the command is named by its number: {}",
        said[0]
    );
    assert!(
        said[0].contains("ended before its checks ran"),
        "{}",
        said[0]
    );
    assert!(
        said[0].contains("this record pushes nothing"),
        "the line claims what the record does and no more: {}",
        said[0]
    );
    assert!(
        said[0].contains("the next automatic push of refs/heads/main carries the commit if it is not published yet"),
        "the line names what carries the commit, because nothing stops that push: {}",
        said[0]
    );
    assert!(
        said[0].contains("a push you make of refs/heads/main sends it"),
        "the remedy is named: {}",
        said[0]
    );
    assert!(
        !said[0].contains("nothing here publishes it"),
        "the line claims no publication state a lagging ref could make false: {}",
        said[0]
    );
    assert!(
        held.exists(),
        "no verdict was written, so the record stays where the commit's checks left it"
    );
    assert!(woken.0.borrow().is_empty(), "and nothing is woken for it");
    remove(root.as_path());
}

/// What:
///  A held push whose command still runs is left to that command.
/// Why:
///   The wait is that command's own,
/// and a later command that settled the record would decide a gate another process is running.
#[test]
fn a_held_push_whose_command_still_runs_is_left_to_it() {
    let root: std::path::PathBuf = fixture("handoff-held-live");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let holding: Holding = Holding {
        holder: crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::this_command(),
        verdict: Verdict::Passed,
        reason: String::new(),
    };
    let (_item, held) = held_with_verdict(&handoff, OID, &holding);
    let woken: Woken = Woken::default();
    let said: Vec<String> =
        held_push_notices(handoff.git_dir.as_path(), &TheRemoteHolds(false), &woken);
    assert_eq!(said.len(), 1, "one line: {said:?}");
    assert!(
        said[0].contains(format!("process {}", std::process::id()).as_str()),
        "{}",
        said[0]
    );
    assert!(
        said[0].contains("has not finished its checks"),
        "{}",
        said[0]
    );
    assert!(
        held.exists(),
        "the record stays where the command that decided it left it"
    );
    assert!(
        woken.0.borrow().is_empty(),
        "and nothing is woken by another command"
    );
    remove(root.as_path());
}

/// What:
///  A retry that finishes a commit takes the first try's hold over,
/// names itself as the command that decided,
/// and makes the record runnable.
/// Why:
///   The service held the push for the command that landed the commit,
/// and that command never reached its gate;
/// the record is keyed by the kind and the commit,
/// so the command that finishes the commit finds it and is the one a later look can prove gone.
#[test]
fn a_retry_that_finishes_the_commit_takes_the_first_try_s_hold_over() {
    let root: std::path::PathBuf = fixture("handoff-retry-takes-over");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    let held: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    )
    .join(item.id());
    let dead: String = a_command_that_has_ended();
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, dead.as_str())
        .expect("the first try's push is held");
    let before: String = std::fs::read_to_string(held.as_path()).expect("the held record");
    assert!(
        before.contains(dead.as_str()),
        "the record names the command that landed the commit: {before}"
    );
    let _promoted: () = promote_the_push(&handoff, OID).expect("the record is made runnable");
    assert!(!held.exists(), "the first try's hold is gone");
    let pending: std::path::PathBuf = state_directory(work.as_path(), PENDING).join(item.id());
    let after: String = std::fs::read_to_string(pending.as_path()).expect("the runnable record");
    let holding: Holding = holding_in(after.as_str());
    assert_eq!(
        holding.verdict,
        Verdict::Passed,
        "the retry wrote the verdict it recorded: {after}"
    );
    assert_eq!(
        holding.holder,
        crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::this_command(),
        "and named itself as the command that decided: {after}"
    );
    let written: WorkItem = WorkItem::decode(after.as_str()).expect("the item the record states");
    assert_eq!(
        written.id(),
        item.id(),
        "the record is the first try's own, not a second one"
    );
    remove(root.as_path());
}

/// What:
///  A refusal whose verdict cannot be written keeps the record that holds it,
///  the next push of the branch still stops before the commit,
///  and every command says what it kept.
/// Why:
///  The held record is the only copy of the gate's refusal once the durable verdict is what the next push reads;
///  a failed write that forgot the record discarded the refusal,
///  nothing was pending,
///  and no line told the person why the commit stayed local:
///  the next push of the branch then published it.
#[test]
fn a_refusal_whose_verdict_cannot_be_kept_holds_its_record_and_says_so() {
    let root: std::path::PathBuf = fixture("handoff-refusal-verdict-unkept");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let holding: Holding = Holding {
        holder: a_command_that_has_ended(),
        verdict: Verdict::Blocked,
        reason: String::from("final-newline: the file does not end with a newline"),
    };
    let (item, held) = held_with_verdict(&handoff, OID, &holding);
    // The one place a durable verdict lives cannot be used: its name is a regular file.
    let blocked: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BLOCKED,
    );
    std::fs::write(blocked.as_path(), "not a directory")
        .expect("a file in the verdict directory's place");

    let said: Vec<String> = held_push_notices(
        handoff.git_dir.as_path(),
        &TheRemoteHolds(false),
        &the_service_is_not_woken(),
    );

    assert!(
        held.exists(),
        "the record that holds the refusal is still there"
    );
    // The verdict every push reads could not be written, so the refusal the record still states is what stops the next push.
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path()),
        vec![
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict {
                branch_ref: String::from("refs/heads/main"),
                commit: String::from(OID),
                reason: String::from("final-newline: the file does not end with a newline"),
            }
        ],
        "the refusal the record still states is what the next push of the branch stops before"
    );
    assert!(
        !state_directory(work.as_path(), PENDING)
            .join(item.id())
            .exists(),
        "nothing became runnable"
    );
    assert_eq!(said.len(), 1, "the command says what it kept: {said:?}");
    assert!(
        said[0].contains(OID),
        "the line names the commit: {}",
        said[0]
    );
    assert!(
        said[0].contains("refused it"),
        "the line says the checks refused it: {}",
        said[0]
    );
    assert!(
        said[0].contains("final-newline"),
        "the line keeps the gate's words: {}",
        said[0]
    );
    assert!(
        said[0].contains("a push you make of it still sends it"),
        "the line names the one push that sends a refused commit: {}",
        said[0]
    );

    // Once the place works, the very next command settles the refusal and gives the record up.
    std::fs::remove_file(blocked.as_path()).expect("the obstruction goes");
    let settled: Vec<String> = held_push_notices(
        handoff.git_dir.as_path(),
        &TheRemoteHolds(false),
        &the_service_is_not_woken(),
    );
    assert!(
        settled.is_empty(),
        "a kept verdict is not said as held: {settled:?}"
    );
    assert!(!held.exists(), "the record left the held state");
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path()).len(),
        1,
        "the verdict the next push reads is kept"
    );
    remove(root.as_path());
}

/// What:
///  A refusal is flushed,
///  with its directory,
///  before the record that holds it is given up.
/// Why:
///  A machine crash loses an unflushed rename,
///  and the record left behind would say the checks never decided,
///  which no push reads as a stop:
///  the refused commit would be published by the next push of its branch.
///  The pass keeps its no-flush rule,
///  which the control above it states.
#[test]
fn a_refusal_is_flushed_before_its_record_is_given_up() {
    let root: std::path::PathBuf = fixture("handoff-refusal-durable");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, "1/2/3")
        .expect("the push is held while the gate decides");
    let held_dir: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    );
    let blocked_dir: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BLOCKED,
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs();
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs(
    );

    let _reported = forget_the_push(
        &handoff,
        OID,
        "final-newline: the file does not end with a newline",
        &Woken::default(),
    );

    let files: Vec<std::path::PathBuf> =
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs();
    let directories: Vec<std::path::PathBuf> =
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs();
    assert!(
        files.contains(&held_dir.join(item.id())),
        "the refusal in the record is flushed: {files:?}"
    );
    assert!(
        files.contains(&blocked_dir.join(item.id())),
        "the verdict the next push reads is flushed: {files:?}"
    );
    assert!(
        directories.contains(&held_dir),
        "the record's directory is flushed: {directories:?}"
    );
    assert!(
        directories.contains(&blocked_dir),
        "the verdict's directory is flushed: {directories:?}"
    );
    assert!(
        !held_dir.join(item.id()).exists(),
        "the record went once the verdict was durable"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path()).len(),
        1,
        "and the verdict stands"
    );
    remove(root.as_path());
}

/// What:
///  A gate whose verdict record cannot be written keeps the held record,
///  and the refusal is still read from it.
/// Why:
///   The verdict is written into the held record before the verdict record is made,
/// so a verdict record that cannot be written leaves a record that still says the gate refused the commit;
/// forgetting that record would leave neither,
///  and the next push of the branch would publish the commit the gate refused
///  (a review of `ee545033ad`,
/// finding 2).
#[test]
#[cfg(unix)]
fn a_gate_whose_verdict_cannot_be_written_keeps_the_held_record_and_the_refusal() {
    use std::os::unix::fs::PermissionsExt;
    let root: std::path::PathBuf = fixture("handoff-blocked-verdict-not-written");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let held: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    )
    .join(item.id());
    std::fs::create_dir_all(held.parent().expect("the held directory"))
        .expect("the held directory");
    std::fs::write(held.as_path(), item.encode()).expect("the held record the gate's command left");
    // The verdict record cannot be written: its directory refuses every new name.
    let blocked: std::path::PathBuf = state_directory(work.as_path(), "blocked");
    std::fs::create_dir_all(blocked.as_path()).expect("the blocked directory");
    std::fs::set_permissions(blocked.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("a directory no name can be made in");
    let woken: Woken = Woken::default();
    let _unkept: Option<String> = forget_the_push(
        &handoff,
        OID,
        "final-newline: the file does not end with a newline",
        &woken,
    );
    assert!(
        held.exists(),
        "the held record stays: it is the only statement of the refusal"
    );
    assert!(
        woken.1.borrow().is_empty(),
        "a record that stays can still run, so its values are not given up"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::blocked_verdicts(work.as_path()),
        vec![
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict {
                branch_ref: String::from("refs/heads/main"),
                commit: String::from(OID),
                reason: String::from("final-newline: the file does not end with a newline"),
            }
        ],
        "the refusal the record still states is what the next push of the branch stops before"
    );
    std::fs::set_permissions(blocked.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("writable again");
    remove(root.as_path());
}

/// A held record that is a named pipe is answered at once,
/// and so is a pending one:
/// opening a named pipe for reading waits for a writer that may never come,
/// and both readings run on every command of the worktree (issue 6415).
/// A record that cannot be read still says what its own file name holds,
/// so each reading answers one line and neither pipe is moved or removed.
#[test]
fn a_record_that_is_a_named_pipe_is_answered_at_once() {
    let root: std::path::PathBuf = fixture("handoff-named-pipe");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let held: std::path::PathBuf = state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(held.as_path()).expect("held");
    let name: String = format!("{}-{OID}", WorkKind::Push.name());
    let held_pipe: std::path::PathBuf = held.join(name.as_str());
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        held_pipe.as_path(),
        0o600,
    )
    .expect("a pipe where a held record goes");
    let pending: std::path::PathBuf = state_directory(work.as_path(), PENDING);
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(pending.as_path())
        .expect("pending");
    let pending_pipe: std::path::PathBuf =
        pending.join(format!("{}-{PARENT}", WorkKind::Push.name()));
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pending_pipe.as_path(),
        0o600,
    )
    .expect("a pipe where a pending record goes");
    crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_without_blocking(pending_pipe.as_path())
        .expect("the pipe opens without a writer")
        .set_modified(
            std::time::SystemTime::now()
                - crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::PUSH_QUEUED_AFTER * 4,
        )
        .expect("an old record");
    let inside: std::path::PathBuf = handoff.git_dir.clone();
    let answered =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            let held_lines: Vec<String> = held_push_notices(
                inside.as_path(),
                &TheRemoteHolds(false),
                &the_service_is_not_woken(),
            );
            let queued_lines: Vec<String> = queued_push_notices(
                inside.as_path(),
                std::time::SystemTime::now(),
                &TheRemoteHolds(false),
                &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
            return (held_lines, queued_lines);
        });
    let Some((held_lines, queued_lines)) = answered else {
        panic!("a record that is a named pipe held the notices")
    };
    assert_eq!(
        held_lines.len(),
        1,
        "the one record still says what its own file name holds: {held_lines:?}"
    );
    assert_eq!(
        queued_lines.len(),
        1,
        "and the one pending record names its commit from its name: {queued_lines:?}"
    );
    assert!(
        held_pipe.exists() && pending_pipe.exists(),
        "neither pipe is moved or removed, because neither was read as a record"
    );
    remove(root.as_path());
}

/// What:
///  A push record a merge left while its own command still lives is told as waiting for that command's programs,
///  and never as a push no service has looked at;
///  once that command is proven gone the same record is the queued line again.
/// Why:
///   A round leaves such a record on purpose (`push_record_waiting_for_its_programs.rs`),
///  so a command that said no service had looked would be saying something the queue does not show,
///  and a wake would ask for a look that cannot change the answer while that command lives.
///  The record outlives the command:
///  once it is gone the push is queued like any other and the service is woken for it.
#[test]
fn a_push_record_waiting_for_its_commands_programs_is_named_as_waiting_and_not_as_queued() {
    let root: std::path::PathBuf = fixture("handoff-waiting-for-programs");
    let handoff: ServiceHandoff = handoff(
        root.as_path(),
        Activation::Unsupported(Platform::LinuxWithoutUserServices),
    );
    let work: std::path::PathBuf = work_directory(handoff.git_dir.as_path());
    let item: WorkItem = push_item(
        &handoff,
        OID,
        handoff
            .reference
            .text()
            .expect("a branch name that is text"),
    );
    // The command that wrote it is this test process, which lives for the whole control.
    let here: String = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::this_process();
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue_waiting_for_its_programs(
        work.as_path(),
        &item,
        here.as_str(),
    )
    .expect("the record is queued as a merge queues it");
    let waited: std::time::SystemTime =
        std::time::SystemTime::now() + PUSH_QUEUED_AFTER + Duration::from_secs(1);
    age_the_pending_record(work.as_path(), &item, std::time::SystemTime::now());
    let said: Vec<String> = queued_push_notices(
        handoff.git_dir.as_path(),
        waited,
        &TheRemoteHolds(false),
        &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
    assert_eq!(said.len(), 1, "one line: {said:?}");
    assert!(
        said[0].contains("waits for the programs of the command that asked for it"),
        "the line says the record waits: {}",
        said[0]
    );
    assert!(
        said[0].contains(std::process::id().to_string().as_str()),
        "and names the command whose programs are coming: {}",
        said[0]
    );
    assert!(
        !said[0].contains("no service has looked"),
        "it never claims a service did not look, because a look is what left the record: {}",
        said[0]
    );
    // The same record, its command proven gone: the queued line, and the wake the command is not there to send.
    let birth: String =
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity().expect("an identity");
    let gone: String = format!("an-earlier-boot/{}/{birth}", std::process::id());
    let named_after_a_dead_command: String =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::with_programs_from(
            item.encode().as_str(),
            gone.as_str(),
        );
    std::fs::write(
        state_directory(work.as_path(), PENDING)
            .join(item.id())
            .as_path(),
        named_after_a_dead_command.as_bytes(),
    )
    .expect("the record is written again with a command that is gone");
    let after: Vec<String> = queued_push_notices(
        handoff.git_dir.as_path(),
        waited,
        &TheRemoteHolds(false),
        &the_service_is_not_woken(), &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::SaidBefore::nothing(),);
    assert_eq!(
        after.len(),
        1,
        "the oldest waiting push is named once: {after:?}"
    );
    assert!(
        after[0].contains("is queued for its push from refs/heads/main"),
        "a record whose command is gone is queued like any other: {}",
        after[0]
    );
    remove(root.as_path());
}

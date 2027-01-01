//! What:
//!  The controls of the fresh scan's own lines and of its answer as a seam.
//! Why:
//!  A refusal and a report print the same holders,
//!  so one function spells them for both,
//!  and the scan's own namespace is reported apart from the other namespaces' holders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theHolderLines(scan)).toHaveLength(2);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_lines_a_scan_prints::{
    add_own_namespace_path_holders,
    the_holder_lines,
    the_holder_lines_in,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_podman_idle_pause::PODMAN_IDLE_PROCESS_WORD;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    UnmountAnswer,
    verify_the_clone_unmount,
};
use std::os::unix::fs::MetadataExt;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::STARTED_FIELD;
use std::path::{
    Path,
    PathBuf,
};

/// One scan with one mount in the reader's own namespace and one holder elsewhere.
fn a_scan() -> HolderScan {
    return HolderScan {
        dataset: DatasetGuid::parse("7828944690444299989").expect("a GUID"),
        source: String::from("tank/wt/fix-flaky-test"),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce"),
        own_namespace: Some(String::from("mnt:[4026532000]")),
        namespaces_scanned: 3,
        own_mounts: vec![HeldMount {
            mount_id: 40,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from(control_home(
                "user",
                "Mono/.claude/worktrees/fix-flaky-test",
            )),
        }],
        holders: vec![NamespaceHolder {
            namespace: String::from("mnt:[4026532001]"),
            task: PathBuf::from("/proc/1234"),
            mounts: vec![HeldMount {
                mount_id: 41,
                root: PathBuf::from("/"),
                mount_point: PathBuf::from("/srv/holder"),
            }],
        }],
        incomplete: vec![IncompleteRead::NamespaceLinkUnreadable {
            thread: PathBuf::from("/proc/999/task/999"),
            reason: String::from("permission denied"),
        }],
        time: String::from("2026-11-25T09:12:44-05:00"),
    };
}

/// What:
///  A holder line carries the process number,
///  program and start time of the task the scan names.
/// Why:
///  A namespace number and a task path alone leave a person without the program to close
///  or the time it started,
///  so the line names all three for a live process.
#[test]
fn a_holder_line_names_the_process_program_and_start_time() {
    let ours: u32 = std::process::id();
    let mut scan: HolderScan = a_scan();
    scan.holders = vec![NamespaceHolder {
        namespace: String::from("mnt:[4026532001]"),
        task: PathBuf::from(format!("/proc/{ours}/task/{ours}")),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/srv/holder"),
        }],
    }];
    let lines: Vec<String> = the_holder_lines(&scan);
    let line: &str = lines.last().expect("one holder line");
    assert!(line.contains(format!("process {ours}").as_str()), "{line}");
    assert!(line.contains("has run since"), "{line}");
    let comm: String = std::fs::read_to_string(format!("/proc/{ours}/comm"))
        .expect("the test process's comm is readable")
        .trim()
        .to_owned();
    assert!(line.contains(comm.as_str()), "{line}");
}

#[test]
fn the_scan_names_its_own_mount_and_every_holders_mount() {
    let lines: Vec<String> = the_holder_lines(&a_scan());
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("this process's own namespace"));
    assert!(lines[1].contains("namespace mnt:[4026532001]"));
    assert!(lines[1].contains("/srv/holder"));
    let scan = a_scan();
    let holder = &scan.holders[0];
    assert!(
        lines[1].contains(holder.task.to_string_lossy().as_ref()),
        "{lines:?}"
    );
    assert!(
        lines[1].contains(&format!("mount {}", holder.mounts[0].mount_id)),
        "{lines:?}"
    );
}

/// One fixture process in a namespace with Podman's idle pause marker when `pause` is true.
fn a_process_in_namespace(
    proc: &std::path::Path,
    pid: &str,
    namespace: &str,
    pause: bool,
) {
    let process = proc.join(pid);
    let thread = process.join("task").join(pid);
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the fixture thread is made");
    std::os::unix::fs::symlink(namespace, thread.join("ns/mnt"))
        .expect("the namespace link is made");
    let environment: Vec<u8> = if pause {
        b"_PODMAN_PAUSE=1\0".to_vec()
    } else {
        format!("HOME={}\0", control_home("user", "")).into_bytes()
    };
    std::fs::write(process.join("environ"), environment.as_slice())
        .expect("the process environment is written");
    std::fs::write(thread.join("environ"), environment.as_slice())
        .expect("the thread environment is written");
}

/// What:
///  A scan whose one holder is Podman's idle pause process alone names it and the command that frees the copy.
/// Why:
///  A destroy before which this scan stands still cancels the destination,
///  and its line names the process and what a person types rather than leaving them to look it up.
#[test]
fn a_podman_pause_holder_line_names_the_process_and_the_command() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("fresh-scan-podman-pause");
    let proc = root.join("proc");
    a_process_in_namespace(proc.as_path(), "4242", "mnt:[4026532001]", true);
    let mut scan = a_scan();
    scan.own_mounts.clear();
    scan.holders = vec![NamespaceHolder {
        namespace: String::from("mnt:[4026532001]"),
        task: proc.join("4242/task/4242"),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/srv/holder"),
        }],
    }];
    let lines: Vec<String> = the_holder_lines_in(&scan, proc.as_path());
    assert_eq!(lines.len(), 1, "one holder line: {lines:?}");
    for part in [
        PODMAN_IDLE_PROCESS_WORD,
        "process 4242",
        "podman system migrate",
        "/srv/holder",
        "mount 41",
    ] {
        assert!(lines[0].contains(part), "the line says {part:?}: {lines:?}");
    }

    a_process_in_namespace(proc.as_path(), "4343", "mnt:[4026532001]", false);
    let generic: Vec<String> = the_holder_lines_in(&scan, proc.as_path());
    assert_eq!(generic.len(), 1, "one holder line: {generic:?}");
    for part in [
        "namespace mnt:[4026532001] holds it at",
        "read through task",
    ] {
        assert!(
            generic[0].contains(part),
            "the generic line says {part:?}: {generic:?}"
        );
    }
    assert!(
        !generic[0].contains(PODMAN_IDLE_PROCESS_WORD),
        "a second process keeps the generic line: {generic:?}"
    );
}

#[test]
fn a_clear_scan_prints_nothing() {
    let mut scan: HolderScan = a_scan();
    scan.own_mounts.clear();
    scan.holders.clear();
    assert!(the_holder_lines(&scan).is_empty());
}

/// Prove the whole refusal from the matching receipt through the scan to the displayed lines.
#[test]
fn only_the_matching_unmount_can_name_the_other_namespaces_tasks() {
    let mut scan = a_scan();
    // The two reports each read the program's name of this task, and a kernel worker changes its name while it runs: only a
    // process of this control answers both reads alike.
    scan.holders[0].task = PathBuf::from(format!("/proc/{}", std::process::id()));
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("unmount-scan-for-the-receipt");
    let owner = std::fs::metadata(&root)
        .expect("the temporary result folder")
        .uid();
    let files = ScanFile::at(root, owner);
    let expected = ExpectedUnmount {
        clone_guid: scan.dataset,
        nonce: scan.nonce.clone(),
    };
    let mut answer = UnmountAnswer {
        dataset: scan.dataset,
        nonce: scan.nonce.clone(),
        operation: MountOperation::Unmount,
        outcome: ReceiptOutcome::Cancelled,
        mount_id: None,
        failed_step: Some(String::from(RefusalWord::HolderHeld.word())),
        errno: None,
        said: None,
    };
    let refusal = |reply: &UnmountAnswer, source: &str| {
        return verify_the_clone_unmount(reply, &expected, source, &files)
            .expect_err("a refusal remains a refusal even without a matching scan")
            .message();
    };
    let source = scan.source.clone();
    // What: the sentence for a root scan file that is not there.
    // Why:  an absent file must be said as absent and never as an answer that no holder exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refusal(&answer, &source)).toContain('is absent');
    // ```
    let absent = "is absent";
    let missing = refusal(&answer, &source);
    assert!(missing.contains(absent), "{missing}");
    assert!(!missing.contains("no holder"), "{missing}");
    let check = |name: &str| {
        return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::check_the_root_scan_before_a_delete(
            &files, expected.clone_guid, &expected.nonce, name,
        );
    };
    let missing_check = check(&source).expect_err("missing report");
    assert!(missing_check.contains(absent), "{missing_check}");
    assert!(!missing_check.contains("no holder"), "{missing_check}");
    let holder = scan.holders[0].clone();
    let task = holder.task.display().to_string();
    let mut extra = holder.mounts[0].clone();
    extra.mount_id += 1;
    extra.mount_point = PathBuf::from("/srv/other\nline");
    scan.holders[0].mounts.push(extra);
    files
        .publish_the_scan_file(&scan)
        .expect("the test account owns the result folder");
    let shown = refusal(&answer, &source);
    let report = check(&source).expect_err("another mount prevents a delete");
    let without_start_times = |text: &str| {
        let mut kept = String::new();
        for line in text.lines() {
            match line.find(", which has run since ") {
                Some(at) => {
                    kept.push_str(&line[..at]);
                    kept.push_str(", which has run since <start>");
                }
                None => kept.push_str(line),
            }
            kept.push('\n');
        }
        return kept;
    };
    assert!(
        without_start_times(shown.as_str()).contains(without_start_times(report.as_str()).as_str())
            && report.contains(&task),
        "{report}"
    );
    for word in [&task, &holder.namespace, &scan.time, &source] {
        assert!(shown.contains(word), "{shown}");
    }
    assert!(shown.contains("/srv/other\\012line"), "{shown}");
    assert!(!shown.contains("/srv/other\nline"), "{shown}");
    assert!(shown.contains("/srv/holder"), "{shown}");
    assert!(!shown.contains("this process's own namespace"), "{shown}");
    assert!(
        shown.contains(&format!(
            "{} namespace read(s) were incomplete",
            scan.incomplete_reads()
        )),
        "{shown}"
    );
    for mismatched in ["another/clone", ""] {
        let text = refusal(&answer, mismatched);
        let mismatched_check = check(mismatched).expect_err("another dataset name");
        // What: both reports say the file names another clone than the one at hand.
        // Why:  a file written for another clone cannot be read as this clone's holder list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(text).toContain('is unreadable for');
        // expect(mismatched_check).toContain('is unreadable for');
        // ```
        assert!(text.contains("is unreadable for"), "{text}");
        assert!(
            mismatched_check.contains("is unreadable for"),
            "{mismatched_check}"
        );
        assert!(
            !text.contains(&task) && !mismatched_check.contains(&task),
            "{text} / {mismatched_check}"
        );
    }
    let mut foreign = answer.clone();
    foreign.nonce = RemovalIntent::fresh().expect("a different request").nonce;
    let wrong_receipt = refusal(&foreign, &source);
    assert!(!wrong_receipt.contains(&task), "{wrong_receipt}");
    scan.nonce = foreign.nonce;
    files
        .publish_the_scan_file(&scan)
        .expect("a later result occupies the same name");
    let stale = refusal(&answer, &source);
    let no_report = check(&source).expect_err("another request");
    // What: the sentence for a file that answers another request of this clone.
    // Why:  an older file must be said as older and never as a clear scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stale).toContain('is older than the request at hand');
    // ```
    let older = "is older than the request at hand";
    assert!(
        stale.contains(no_report.as_str()) && no_report.contains(older),
        "{no_report}"
    );
    assert!(stale.contains(older) && !stale.contains(&task), "{stale}");
    scan.nonce = answer.nonce.clone();
    scan.holders.clear();
    files
        .publish_the_scan_file(&scan)
        .expect("a result with only the ordinary root mount");
    assert!(refusal(&answer, &source).contains("named no other mount namespace"));
    assert!(!scan.own_mounts.is_empty() && scan.incomplete_reads() > 0);
    check(&source).expect("the ordinary slot and an incomplete read are not private mounts");
    answer.outcome = ReceiptOutcome::Done;
    answer.failed_step = None;
    assert!(verify_the_clone_unmount(&answer, &expected, &source, &files).is_ok());
}

/// What:
///  The receipt's refusal names a process of the removal's own mount namespace that holds a file open under the clone,
///  not only a process that holds a copy of the mount.
/// Why:
///  A process holding a file open in the clone keeps its unmount refused without holding a mount copy of its own,
///  and a report that printed only the other namespaces left a person with the wrong process to stop.
#[test]
fn a_receipt_report_names_a_process_of_the_own_namespace_with_a_file_open() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("fresh-scan-own-path-holder");
    let slot = root.join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the clone's slot");
    let held_path = slot.join("held.txt");
    std::fs::write(held_path.as_path(), "held\n").expect("the held file");
    let _open = std::fs::File::open(held_path.as_path()).expect("the open file");
    let own_namespace: String = std::fs::read_link("/proc/self/ns/mnt")
        .expect("this process's mount namespace")
        .to_string_lossy()
        .into_owned();
    let owner = std::fs::metadata(root.as_path())
        .expect("the temporary result folder")
        .uid();
    let files = ScanFile::at(root.clone(), owner);
    let mut scan = a_scan();
    scan.own_namespace = Some(own_namespace);
    scan.own_mounts = vec![HeldMount {
        mount_id: 40,
        root: PathBuf::from("/"),
        mount_point: slot.clone(),
    }];
    files
        .publish_the_scan_file(&scan)
        .expect("the test account owns the result folder");
    let expected = ExpectedUnmount {
        clone_guid: scan.dataset,
        nonce: scan.nonce.clone(),
    };
    let answer = UnmountAnswer {
        dataset: scan.dataset,
        nonce: scan.nonce.clone(),
        operation: MountOperation::Unmount,
        outcome: ReceiptOutcome::Cancelled,
        mount_id: None,
        failed_step: Some(String::from(RefusalWord::HolderHeld.word())),
        errno: None,
        said: None,
    };
    let report = verify_the_clone_unmount(&answer, &expected, scan.source.as_str(), &files)
        .expect_err("the holder keeps the unmount refused")
        .message();
    assert!(
        report.contains(format!("process {}", std::process::id()).as_str()),
        "the report names the process holding the file: {report}"
    );
    assert!(report.contains("an open file"), "{report}");
    assert!(report.contains(slot.to_string_lossy().as_ref()), "{report}");
    assert!(report.contains("namespace mnt:[4026532001]"), "{report}");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A task reading of a holder namespace that a control states.
/// Why:
///  The scan tells a holder that uses the clone from one that only has the mount by the per-task reads the act uses,
///  and a control states them without a mount namespace of its own.
struct AStatedTaskTable {
    holds: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds,
}

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks for AStatedTaskTable {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(vec![PathBuf::from("/proc/1234")]);
    }

    fn why_this_task_holds(
        &self,
        _task: &std::path::Path,
        _mount_points: &[PathBuf],
    ) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::TaskHolds {
        return self.holds.clone();
    }

    fn the_namespace_of(
        &self,
        _task: &std::path::Path,
    ) -> Result<String, crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::WhyTheTaskWasNotRead> {
        return Ok(String::from("mnt:[4026532001]"));
    }

    fn the_control_group_line_of(
        &self,
        _task: &std::path::Path,
    ) -> Result<String, crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::WhyTheTaskWasNotRead> {
        return Ok(String::new());
    }

    fn is_locked(
        &self,
        _task: &std::path::Path,
    ) -> bool {
        return false;
    }
}

#[test]
fn a_holder_that_only_has_the_mount_is_told_from_one_whose_task_uses_it() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holders_that_use_the_clone::holders_using_the_clone;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
        HowItHolds,
        TaskHolds,
    };
    let scan: HolderScan = a_scan();
    let mount_only: AStatedTaskTable = AStatedTaskTable {
        holds: TaskHolds::DoesNotHold,
    };
    assert!(
        holders_using_the_clone(&scan, &mount_only).is_empty(),
        "a task that shows nothing under the clone leaves the holder mount-only"
    );
    let incomplete: AStatedTaskTable = AStatedTaskTable {
        holds: TaskHolds::Unreadable(String::from("refused")),
    };
    assert!(
        holders_using_the_clone(&scan, &incomplete).is_empty(),
        "an incomplete read alone stops no removal and shows no use"
    );
    let using_task: AStatedTaskTable = AStatedTaskTable {
        holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
    };
    let lines = holders_using_the_clone(&scan, &using_task);
    assert_eq!(
        lines.len(),
        1,
        "the holder whose task uses it is named: {lines:?}"
    );
    assert!(lines[0].contains("mnt:[4026532001]"), "{lines:?}");
}

/// What:
///  A rollback receipt reads the scan file as its holder report,
///  and the report names a process of the handler's own namespace with its program and start time.
/// Why:
///  A confined program standing in the clone with its working directory there keeps the unmount busy;
///  the busy unmount files a scan naming that task,
///  and the rollback report must reach the person with its program and start time.
#[test]
fn a_rollback_receipt_names_the_task_of_the_handlers_own_namespace() {
    let mut scan = a_scan();
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("unmount-scan-own-namespace-holder");
    let owner = std::fs::metadata(&root)
        .expect("the temporary result folder")
        .uid();
    let files = ScanFile::at(root, owner);
    let ours: u32 = std::process::id();
    scan.holders = vec![NamespaceHolder {
        namespace: String::from("mnt:[4026531832]"),
        task: PathBuf::from(format!("/proc/{ours}/task/{ours}")),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from(control_home(
                "user",
                "Mono/.claude/worktrees/fix-flaky-test",
            )),
        }],
    }];
    files
        .publish_the_scan_file(&scan)
        .expect("the scan file is published");
    let expected = ExpectedUnmount {
        clone_guid: scan.dataset,
        nonce: scan.nonce.clone(),
    };
    let answer = UnmountAnswer {
        dataset: scan.dataset,
        operation: MountOperation::Unmount,
        nonce: scan.nonce.clone(),
        outcome: ReceiptOutcome::Cancelled,
        mount_id: None,
        failed_step: Some(String::from("bind-gone")),
        errno: None,
        said: None,
    };
    let said = verify_the_clone_unmount(&answer, &expected, scan.source.as_str(), &files)
        .expect_err("a rollback names the holders rather than proving the unmount")
        .message();
    assert!(
        said.contains("At "),
        "the report carries the scan's time: {said}"
    );
    assert!(said.contains("mnt:[4026531832]"), "{said}");
    assert!(said.contains(format!("process {ours}").as_str()), "{said}");
    assert!(said.contains("has run since"), "{said}");
    assert!(said.contains("mount 41"), "{said}");
}

/// What:
///  A link the fixture makes at an exact target.
/// Why:
///  The holder pass reads namespace,
///  descriptor and program links as text.
fn a_fixture_link(
    target: &str,
    at: &Path,
) {
    std::os::unix::fs::symlink(target, at).expect("a fixture link is made");
}

/// What:
///  The kernel's process record for one fixture process number.
/// Why:
///  The holder line names a start time read from the record.
fn a_fixture_stat(
    pid: i32,
    command: &str,
) -> String {
    let mut fields: Vec<String> = vec![
        String::from("S"),
        String::from("1"),
        String::from("1"),
        String::from("1"),
    ];
    while fields.len() < STARTED_FIELD {
        fields.push(String::from("0"));
    }
    fields.push(String::from("987"));
    return format!("{pid} ({command}) {}\n", fields.join(" "));
}

/// What:
///  A scan that lacked its own namespace and mounts still names this process's open-folder holder.
/// Why:
///  A root handler from alpha.146 can file a scan with no own namespace,
///  and a process of this account with only an open descriptor below the slot
///  then stayed "a holder in another session";
///  the wrapper reads its own namespace and mount table and names it with program and number.
#[test]
fn a_holder_by_an_open_folder_is_named_when_a_scan_lacked_its_own_namespace() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("fresh-scan-alpha-146-own");
    let proc: PathBuf = root.join("proc");
    let account: u32 = std::fs::metadata(root.as_path())
        .expect("the fixture root is readable")
        .uid();
    std::fs::create_dir_all(proc.join("self/ns").as_path()).expect("the fixture self folder");
    std::fs::create_dir_all(proc.join("net").as_path()).expect("the fixture net folder");
    std::fs::write(
        proc.join("net/unix"),
        "Num RefCount Protocol Flags Type St Inode Path\n",
    )
    .expect("the fixture socket table");
    a_fixture_link("mnt:[4026532000]", proc.join("self/ns/mnt").as_path());
    std::fs::write(
        proc.join("self/mountinfo"),
        "40 1 0:40 / /srv/slot rw - zfs tank/wt/fix-flaky-test rw\n",
    )
    .expect("the fixture mount table");
    let process: PathBuf = proc.join("501");
    let thread: PathBuf = process.join("task/501");
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the fixture thread folder");
    std::fs::create_dir_all(process.join("fd").as_path()).expect("the fixture descriptors");
    a_fixture_link("mnt:[4026532000]", thread.join("ns/mnt").as_path());
    a_fixture_link("/", process.join("cwd").as_path());
    a_fixture_link("/", process.join("root").as_path());
    a_fixture_link("/usr/bin/du", process.join("exe").as_path());
    a_fixture_link("/srv/slot/held-file", process.join("fd/3").as_path());
    std::fs::write(process.join("maps"), "").expect("the fixture mappings");
    std::fs::write(process.join("comm"), "du\n").expect("the fixture comm");
    std::fs::write(process.join("stat"), a_fixture_stat(501, "du")).expect("the fixture stat");
    std::fs::write(
        process.join("status"),
        format!("Name:\tdu\nUid:\t{account}\t{account}\t{account}\t{account}\n"),
    )
    .expect("the fixture status");
    let mut scan: HolderScan = a_scan();
    scan.own_namespace = None;
    scan.own_mounts.clear();
    scan.holders.clear();
    let mut lines: Vec<String> = Vec::new();
    add_own_namespace_path_holders(&mut lines, &scan, proc.as_path());
    assert_eq!(lines.len(), 1, "one own-namespace holder line: {lines:?}");
    for part in [
        "process 501 (du)",
        "an open file",
        "/srv/slot",
        "this command's own mount namespace",
    ] {
        assert!(lines[0].contains(part), "the line says {part:?}: {lines:?}");
    }
}

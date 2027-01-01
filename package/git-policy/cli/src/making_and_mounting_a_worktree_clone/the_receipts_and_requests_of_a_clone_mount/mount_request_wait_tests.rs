//! What:
//!  Controls of the wait and the stale result:
//!  a matching receipt ends the wait,
//!  another request's receipt is the last observation and not an answer,
//!  and the deadline reports the request and how to inspect the handler.
//! Why:
//!  The plan's acceptance test asks that stale results cause no unauthorized filesystem action,
//!  and the design says a matching receipt is confirmed by the caller's own mount view
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Waiting and refusal").
//!  The frozen clock reaches the deadline without waiting it out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runtime.blockOn(waitForAnswer(folder, request, 0n)).kind).toBe('timed-out');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::{
    MOUNT_REQUEST_POLL_INTERVAL,
    MountRequest,
    PROVISIONAL_MOUNT_REQUEST_DEADLINE,
    ReceiptStanding,
    reads_taken,
    standing_of,
    wait_for_answer,
    wait_for_recorded_answer_while_alive,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_request_a_clone_receipt_answers::StaleReason;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_words_of_a_receipt_wait::{
    LastObservation,
    WaitRefusal,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{
    THE_WAIT_CEILING,
    TheRequestsLiveness,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::Duration;

/// The dataset every control files under.
const GUID: u64 = 7;

/// The boot this test runs in.
const BOOT: &str = "0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5b";

/// The request's nonce.
const NONCE: &str = "0123456789abcdef0123456789abcdef";

/// Another request's nonce.
const OTHER_NONCE: &str = "fedcba9876543210fedcba9876543210";

/// This account's number.
fn this_uid() -> u32 {
    // SAFETY: `getuid` takes no argument and changes nothing.
    return unsafe { libc::getuid() };
}

/// The request the controls wait on.
fn request() -> MountRequest {
    return MountRequest {
        dataset: DatasetGuid::parse(GUID.to_string().as_str())
            .expect("the control GUID is canonical"),
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse(NONCE).expect("the control nonce is valid"),
        boot: String::from(BOOT),
    };
}

/// A receipt for the request,
/// with the nonce and operation the caller chooses.
fn receipt(
    nonce: &str,
    operation: MountOperation,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: DatasetGuid::parse(GUID.to_string().as_str())
            .expect("the control GUID is canonical"),
        operation,
        nonce: RequestNonce::parse(nonce).expect("the control nonce is valid"),
        outcome: ReceiptOutcome::Done,
        mount: Some(ReceiptMountIdentity {
            mount_id: 9,
            device: 2049,
            inode: 12,
            source: String::from("zpcachyos/nosnap/clones/one"),
            canonical_path: String::from(control_home("user", "repo/.claude/worktrees/one")),
        }),
        failed_step: None,
        errno: None,
        boot: String::from(BOOT),
        time: String::from("2026-11-21T15:00:00Z"),
        said: None,
    };
}

/// A fixture folder with the designed mode,
/// owned by this account.
fn folder(name: &str) -> ReceiptsFolder {
    let root: PathBuf = fixture(name);
    std::fs::set_permissions(root.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the fixture takes the directory mode");
    return ReceiptsFolder::at(root, this_uid());
}

/// The runtime the async wait runs on,
/// with time enabled so the deadline check has a monotonic clock.
fn runtime() -> tokio::runtime::Runtime {
    return tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("the control runtime starts");
}

/// A matching receipt ends the wait and is the caller's answer.
#[test]
fn a_matching_receipt_ends_the_wait() {
    let folder: ReceiptsFolder = folder("wait-answer");
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    folder.publish(&answer).expect("the receipt is filed");
    let found: CloneMountReceipt = runtime()
        .block_on(wait_for_answer(&folder, &request(), Duration::from_secs(1)))
        .expect("the matching receipt is the answer");
    assert_eq!(found, answer);
}

/// A receipt under another nonce is stale:
/// the wait does not accept it and the deadline names it as the last observation,
/// so nothing acted on it.
#[test]
fn a_stale_receipt_is_not_an_answer_and_is_reported() {
    let folder: ReceiptsFolder = folder("wait-stale");
    folder
        .publish(&receipt(OTHER_NONCE, MountOperation::Mount))
        .expect("the stale receipt is filed");
    let refusal: WaitRefusal = runtime()
        .block_on(wait_for_answer(&folder, &request(), Duration::ZERO))
        .expect_err("a stale receipt is not this request's answer");
    let WaitRefusal::TimedOut {
        request: waited,
        last,
        ..
    } = &refusal
    else {
        panic!("the wait times out: {refusal:?}");
    };
    assert_eq!(waited.as_ref(), &request());
    assert!(
        matches!(
            last,
            Some(LastObservation::Stale(StaleReason::Nonce { .. }))
        ),
        "{last:?}"
    );
    let message: String = refusal.message();
    assert!(message.contains(NONCE), "{message}");
    assert!(
        message.contains("journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0"),
        "{message}"
    );
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    {
        assert!(message.contains("zfs-unanswered-requests"), "{message}");
        assert!(
            message.contains("the next Git command in this repository"),
            "{message}"
        );
        assert!(message.contains("running commit server"), "{message}");
        assert!(message.contains("after the retry gap"), "{message}");
    }
    #[cfg(not(all(target_os = "linux", feature = "zfs-lost-event-nudge")))]
    assert!(
        !message.contains("the next Git command in this repository"),
        "a build without retries cannot offer one: {message}"
    );
    assert!(message.contains("not this request's answer"), "{message}");
    assert!(
        message.contains("`git monochromatic-git-policy-cli doctor`"),
        "the doctor is named as a person types it: {message}"
    );
    assert!(
        message.contains("git monochromatic-git-policy-cli doctor: zfs route:"),
        "the report's own marker is the line the sentence sends a person to: {message}"
    );
    assert!(
        message.contains("zfs: unresolved-requests:"),
        "the check a receipt's answer is read under is named: {message}"
    );
    // The guest report named every clone that asked, including its outstanding requests.
    assert!(
        message.contains("the requests it can read") && !message.contains("prints for no clone"),
        "the receipt check reports requests from the live pool: {message}"
    );
    assert!(
        message.contains("installs no handler unit"),
        "the sentence says this release installs the journal's unit nowhere: {message}"
    );
    assert!(
        !message.contains("once plan step 10") && !message.contains("whose unit plan step 19"),
        "and claims no `doctor` line or unit a later step would add: {message}"
    );
    assert!(
        message.contains("A deadline is not cancellation"),
        "{message}"
    );
}

/// A receipt for the same nonce but the other operation is stale,
/// and so is one from another boot.
#[test]
fn the_other_fields_are_compared_too() {
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    assert_eq!(
        standing_of(&request(), &answer),
        ReceiptStanding::Answer(answer.clone())
    );
    let other_operation: CloneMountReceipt = receipt(NONCE, MountOperation::Unmount);
    assert!(matches!(
        standing_of(&request(), &other_operation),
        ReceiptStanding::Stale(StaleReason::Operation { .. })
    ));
    let mut other_boot: CloneMountReceipt = answer;
    other_boot.boot = String::from("11111111-2222-4333-8444-555555555555");
    assert!(matches!(
        standing_of(&request(), &other_boot),
        ReceiptStanding::Stale(StaleReason::Boot { .. })
    ));
    let mut other_nonce: CloneMountReceipt = other_operation;
    other_nonce.nonce = RequestNonce::parse(OTHER_NONCE).expect("the other nonce is valid");
    assert!(matches!(
        standing_of(&request(), &other_nonce),
        ReceiptStanding::Stale(StaleReason::Nonce { .. })
    ));
    let mut other_dataset: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    other_dataset.dataset = DatasetGuid::parse("8").expect("8 is canonical");
    assert!(matches!(
        standing_of(&request(), &other_dataset),
        ReceiptStanding::Stale(StaleReason::Dataset { .. })
    ));
}

/// What:
///  The deadline the plan's step 7 states and leaves to step 22.
/// Why:
///   The value is provisional,
///  and this constant is the only place the control names it,
///  so the check reads the plan's number rather than a number of its own.
const PLAN_PROVISIONAL_DEADLINE: Duration = Duration::from_secs(30);

/// What:
///  The slowest answer the measurement document keeps,
///  in microseconds
///  (`package/git-policy/cli/doc/zfs-mount-receipt-deadline-measurement-2026-11-21.md`).
/// Why:
///   The deadline must leave far more room than any measured round,
///  and the check reads that round rather than asserting a history of its own.
const SLOWEST_KEPT_ANSWER: Duration = Duration::from_micros(12_149);

/// The provisional deadline is the plan's open value,
/// it leaves far more room than the slowest kept round,
/// and one poll is shorter than the deadline it sleeps inside.
#[test]
fn the_deadline_is_provisional_and_generous() {
    assert_eq!(
        PROVISIONAL_MOUNT_REQUEST_DEADLINE,
        PLAN_PROVISIONAL_DEADLINE
    );
    assert!(
        PROVISIONAL_MOUNT_REQUEST_DEADLINE > SLOWEST_KEPT_ANSWER,
        "the deadline leaves room over the slowest round"
    );
    assert!(
        MOUNT_REQUEST_POLL_INTERVAL < PROVISIONAL_MOUNT_REQUEST_DEADLINE,
        "the wait sleeps whole polls inside its deadline"
    );
    assert!(
        PROVISIONAL_MOUNT_REQUEST_DEADLINE.as_micros() % MOUNT_REQUEST_POLL_INTERVAL.as_micros()
            == 0,
        "the deadline is a whole number of polls"
    );
}

/// What:
///  A wait for a request whose results directory does not exist yet keeps
///  looking until its deadline and names the absent directory in the report.
/// Why:
///   The first request after a boot meets no directory at all,
///  and ending at once would refuse in no time instead of waiting for the handler to file its first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = waitForAnswer(absentFolder, request, 300n); expect(elapsed).toBeAtLeast(300n);
/// ```
#[test]
fn an_absent_results_directory_is_a_last_observation_and_never_the_end() {
    let absent: ReceiptsFolder =
        ReceiptsFolder::at(fixture("wait-absent").join("never-made"), this_uid());
    let deadline: Duration = Duration::from_millis(300);
    let started: std::time::Instant = std::time::Instant::now();
    let refusal: WaitRefusal = runtime()
        .block_on(wait_for_answer(&absent, &request(), deadline))
        .expect_err("no directory files no answer");
    let elapsed: Duration = started.elapsed();
    assert!(
        elapsed >= deadline,
        "the wait looked until its deadline: {elapsed:?}"
    );
    let WaitRefusal::TimedOut {
        last: Some(LastObservation::AbsentDirectory {
            path,
        }),
        ..
    } = &refusal
    else {
        panic!("the deadline reports the absent directory: {refusal:?}");
    };
    assert_eq!(path, &absent.directory().to_path_buf());
    let message: String = refusal.message();
    assert!(
        message.contains(
            absent
                .directory()
                .to_str()
                .expect("the fixture path is text")
        ),
        "{message}"
    );
}

/// What:
///  A results directory that appears and stays empty before the deadline is reported as no receipt,
///  never as a directory that was not there.
/// Why:
///   The report sends a person to the handler's journal,
///  and "the directory was not there at the deadline" is wrong once the wait read it successfully afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await join(waitForAnswer(folder, request, 400n), makeDirectoryAfter(20n)); expect(last?.kind).toBeUndefined();
/// ```
#[test]
fn a_directory_that_appears_empty_is_not_reported_as_absent() {
    let parent: PathBuf = fixture("wait-directory-appears");
    let absent: ReceiptsFolder = ReceiptsFolder::at(parent.join("late"), this_uid());
    let deadline: Duration = Duration::from_millis(400);
    runtime().block_on(async {
        let make = {
            let path: PathBuf = absent.directory().to_path_buf();
            async move {
                tokio::time::sleep(MOUNT_REQUEST_POLL_INTERVAL / 2).await;
                std::fs::create_dir_all(path.as_path()).expect("the results directory appears");
                std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o755))
                    .expect("the directory takes its mode");
            }
        };
        let request: MountRequest = request();
        let waited = wait_for_answer(&absent, &request, deadline);
        let (found, ()) = tokio::join!(waited, make);
        let refusal: WaitRefusal = found.expect_err("an empty directory files no answer");
        let WaitRefusal::TimedOut {
            last,
            ..
        } = &refusal
        else {
            panic!("the wait times out: {refusal:?}");
        };
        assert_eq!(
            last, &None,
            "the deadline reports no receipt rather than a directory that is there: {refusal:?}"
        );
    });
}

/// What:
///  How many reads the deadline of the sleep control holds,
///  which is how many sleeps a wait with that deadline takes between them.
/// Why:
///   The count is the control's own and not the route's,
///  so it is stated once here and the deadline and its bound both read it.
const READS_IN_THE_CONTROL_DEADLINE: u32 = 4;

/// What:
///  The reads a sleeping wait makes at the edges of its deadline:
///  the first read,
///  and the last look the loop takes once its final sleep returned.
/// Why:
///   The bound and the proof that the count is live both read this number,
///  so a wait that reads fewer times than this is a wait that never looked again.
const READS_AT_THE_DEADLINES_EDGES: u64 = 2;

/// What:
///  A wait that no receipt answers reads a bounded number of times in a fixed span,
///  which is the sleep between its reads.
/// Why:
///   Every other control hands the wait its receipt at once or a deadline that already passed,
///  so none of them holds the sleep:
///  a wait without it still answers,
///  and reads in a tight loop until its deadline.
///  The control counts the reads of one wait of its own on the thread it runs
///  that wait on,
///  so no other control's waits are in the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = waitAndCountReads(staleFolder, request, 4n * pollInterval); expect(reads).toBeLessThanOrEqual(4 + 2);
/// ```
#[test]
fn a_wait_with_no_answer_sleeps_between_its_reads() {
    let folder: ReceiptsFolder = folder("wait-poll-sleep");
    folder
        .publish(&receipt(OTHER_NONCE, MountOperation::Mount))
        .expect("a stale receipt keeps the wait looking");
    let deadline: Duration = MOUNT_REQUEST_POLL_INTERVAL * READS_IN_THE_CONTROL_DEADLINE;
    let allowed: u64 = u64::from(READS_IN_THE_CONTROL_DEADLINE) + READS_AT_THE_DEADLINES_EDGES;
    let before: u64 = reads_taken();
    let refusal: WaitRefusal = runtime()
        .block_on(wait_for_answer(&folder, &request(), deadline))
        .expect_err("a stale receipt never answers");
    let reads: u64 = reads_taken() - before;
    assert!(
        matches!(refusal, WaitRefusal::TimedOut { .. }),
        "the wait looked until its deadline: {refusal:?}"
    );
    assert!(
        reads >= READS_AT_THE_DEADLINES_EDGES,
        "the wait read more than once: {reads} reads"
    );
    assert!(
        reads <= allowed,
        "the wait slept between its reads: {reads} reads in {deadline:?} at {MOUNT_REQUEST_POLL_INTERVAL:?} a read"
    );
}

/// What:
///  An answer filed after the wait started ends it,
///  which is the second poll and the sleep between the two.
/// Why:
///   Every other control hands the wait a receipt that is already on the file or a zero deadline,
///  so nothing holds the poll loop:
///  removing the sleep or the second look would leave them all green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [found] = await join(waitForAnswer(folder, request, 5s), sleepThenPublish());
/// ```
#[test]
fn an_answer_filed_after_the_wait_started_ends_it() {
    let folder: ReceiptsFolder = folder("wait-second-poll");
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    runtime().block_on(async {
        let publish = {
            let late_folder: ReceiptsFolder = folder.clone();
            let late_answer: CloneMountReceipt = answer.clone();
            async move {
                tokio::time::sleep(MOUNT_REQUEST_POLL_INTERVAL / 2).await;
                late_folder
                    .publish(&late_answer)
                    .expect("the late answer is filed");
            }
        };
        let request: MountRequest = request();
        let waited = wait_for_answer(&folder, &request, Duration::from_secs(5));
        let (found, ()) = tokio::join!(waited, publish);
        assert_eq!(
            found.expect("the late answer ends the wait"),
            answer,
            "the second poll read the answer"
        );
    });
}

/// What:
///  A stand-in `/proc` and kstat folder for one liveness probe.
/// Why:
///  The controls hold the pool's write groups by a stand-in txgs file and never by load.
fn a_liveness_probe(
    name: &str,
    uptime_seconds: f64,
    txgs: &str,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let proc_root: PathBuf = root.join("proc");
    let kstat_root: PathBuf = root.join("kstat");
    std::fs::create_dir_all(proc_root.as_path()).expect("the stand-in /proc is made");
    std::fs::create_dir_all(kstat_root.join("one").as_path()).expect("the stand-in pool is made");
    std::fs::write(
        proc_root.join("uptime").as_path(),
        format!("{uptime_seconds:.2} {uptime_seconds:.2}\n"),
    )
    .expect("the stand-in uptime is written");
    std::fs::write(
        kstat_root.join("one").join("txgs").as_path(),
        txgs.as_bytes(),
    )
    .expect("the stand-in txgs file is written");
    return root;
}

/// What:
///  The txgs file of a healthy pool:
///  one open group four seconds old and quick committed groups.
/// Why:
///  The real pool always keeps one group open for its five-second timeout,
///  and healthy committed groups write in under 0.1 s.
fn a_healthy_txgs() -> &'static str {
    return "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
        1 80000000000 C 0 0 0 0 0 5000000000 0 0 5000000\n\
        2 81000000000 C 0 0 0 0 0 5000000000 0 0 4000000\n\
        3 96000000000 O 0 0 0 0 0 0 0 0 0\n";
}

/// What:
///  A probe reading the stand-in pool `pool` with the production ceiling.
/// Why:
///  Every control names the pool it reads and the ceiling it hands in.
fn the_probe_for<'a>(
    kstat_root: &'a std::path::Path,
    proc_root: &'a std::path::Path,
    pool: &str,
    ceiling: Duration,
) -> TheRequestsLiveness<'a> {
    return TheRequestsLiveness {
        kstat_root,
        proc_root,
        root_half_program: "/nonexistent-root-half",
        pool: String::from(pool),
        ceiling,
    };
}

/// What:
///  A receipt filed after the old bound is accepted while the pool's current group writes slowly.
/// Why:
///  The owner's report of 2026-12-26 is the failure this prevents:
///  a removal gave up at 30 s while the pool's write round ran 30.2 s and root's pass answered later.
#[test]
fn a_receipt_after_the_old_bound_is_accepted_while_the_pool_writes_slowly() {
    let stand_in: PathBuf = a_liveness_probe(
        "wait-alive-round",
        100.0,
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 70000000000 S 0 0 0 0 0 10000000000 0 0 0\n",
    );
    let proc_root: PathBuf = stand_in.join("proc");
    let kstat_root: PathBuf = stand_in.join("kstat");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-alive-round-results");
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    let publisher: CloneMountReceipt = answer.clone();
    let publishing_folder: ReceiptsFolder = folder.clone();
    let publish = async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        publishing_folder
            .publish(&publisher)
            .expect("the late receipt is filed");
    };
    runtime().block_on(async {
        let request: MountRequest = request();
        let waited = wait_for_recorded_answer_while_alive(
            &folder,
            &request,
            Duration::from_millis(100),
            None,
            &probe,
        );
        let (found, ()) = tokio::join!(waited, publish);
        assert_eq!(
            found.expect("a receipt after the deadline ends the wait while the pool writes slowly"),
            answer,
        );
    });
}

/// What:
///  A root half that never answers ends the wait in the time it takes today,
///  in words that say the root half is not running.
/// Why:
///  A dead root half is the state the old deadline still ends.
#[test]
fn a_dead_root_half_ends_the_wait_with_words_that_say_so() {
    let stand_in: PathBuf = a_liveness_probe("wait-dead-root", 100.0, a_healthy_txgs());
    let proc_root: PathBuf = stand_in.join("proc");
    let kstat_root: PathBuf = stand_in.join("kstat");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-dead-root-results");
    // The control injects the deadline the wait sees, and a dead root half must end at that deadline
    // without a real wait: zero leaves no time to pass, and the report still carries the words.
    let deadline: Duration = Duration::ZERO;
    let started: std::time::Instant = std::time::Instant::now();
    let refusal: WaitRefusal = runtime()
        .block_on(wait_for_recorded_answer_while_alive(
            &folder,
            &request(),
            deadline,
            None,
            &probe,
        ))
        .expect_err("a dead root half files no receipt");
    let elapsed: Duration = started.elapsed();
    assert!(
        elapsed < Duration::from_millis(250),
        "a dead root half ends at the injected deadline without waiting: {elapsed:?}"
    );
    let message: String = refusal.message();
    assert!(
        message.contains("the root half is not running"),
        "the report names the dead root half: {message}"
    );
    assert!(
        message.contains("The pool is not writing slowly"),
        "the report names the closed round: {message}"
    );
}

/// What:
///  A receipt after the old bound is accepted while a root process runs the root half,
///  even with a quiet pool.
/// Why:
///  Root's pass was still running at 14:31:25 after the removal had given up at 14:31:13.
#[test]
fn a_receipt_after_the_old_bound_is_accepted_while_the_root_half_runs() {
    a_late_receipt_is_accepted_beside("wait-alive-root", INSTALLED_ROOT_HALF);
}

/// What:
///  The same receipt is accepted while ZED runs the root half,
///  whose command line then holds only the program's file name.
/// Why:
///  ZED passes the bare name as the first word (`zed_exec.c`),
///  so a comparison with the whole path never saw the pass that answers most requests.
#[test]
fn a_receipt_after_the_old_bound_is_accepted_while_zed_runs_the_root_half() {
    a_late_receipt_is_accepted_beside(
        "wait-alive-zed",
        "history_event-mount_git_worktree_clone_datasets",
    );
}

/// What:
///  The path the root half is installed at.
/// Why:
///  The wait is told this path,
///  whatever first word the running process carries.
const INSTALLED_ROOT_HALF: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// What:
///  Files a receipt after the old bound while a stand-in process with `first_word` runs beside a quiet pool,
///  and requires the wait to take it.
/// Why:
///  The two ways root's pass is started differ only in that first word.
fn a_late_receipt_is_accepted_beside(
    name: &str,
    first_word: &str,
) {
    let stand_in: PathBuf = a_liveness_probe(name, 100.0, a_healthy_txgs());
    let proc_root: PathBuf = stand_in.join("proc");
    let kstat_root: PathBuf = stand_in.join("kstat");
    let process: PathBuf = proc_root.join("4321");
    std::fs::create_dir_all(process.as_path()).expect("the stand-in root process folder");
    std::fs::write(process.join("cmdline").as_path(), format!("{first_word}\0"))
        .expect("the stand-in root pass command line");
    let probe: TheRequestsLiveness<'_> = TheRequestsLiveness {
        kstat_root: kstat_root.as_path(),
        proc_root: proc_root.as_path(),
        root_half_program: INSTALLED_ROOT_HALF,
        pool: String::from("one"),
        ceiling: THE_WAIT_CEILING,
    };
    let folder: ReceiptsFolder = folder(format!("{name}-results").as_str());
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    let publisher: CloneMountReceipt = answer.clone();
    let publishing_folder: ReceiptsFolder = folder.clone();
    let publish = async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        publishing_folder
            .publish(&publisher)
            .expect("the late receipt is filed");
    };
    runtime().block_on(async {
        let request: MountRequest = request();
        let waited = wait_for_recorded_answer_while_alive(
            &folder,
            &request,
            Duration::from_millis(100),
            None,
            &probe,
        );
        let (found, ()) = tokio::join!(waited, publish);
        assert_eq!(
            found.expect("a receipt after the deadline ends the wait while the root half runs"),
            answer,
        );
    });
}

/// What:
///  A pool whose txgs file cannot be read ends the wait and says it was not read.
/// Why:
///  Reading txgs needs no privilege on an ordinary machine,
///  and where it cannot be read the words say so.
#[test]
fn an_unreadable_pool_record_ends_the_wait_and_says_so() {
    let stand_in: PathBuf = fixture("wait-unreadable-txgs");
    let proc_root: PathBuf = stand_in.join("proc");
    std::fs::create_dir_all(proc_root.as_path()).expect("the stand-in /proc is made");
    std::fs::write(proc_root.join("uptime").as_path(), "100.00 100.00\n")
        .expect("the stand-in uptime is written");
    let kstat_root: PathBuf = stand_in.join("no-such-kstat");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-unreadable-txgs-results");
    let refusal: WaitRefusal = runtime()
        .block_on(wait_for_recorded_answer_while_alive(
            &folder,
            &request(),
            Duration::from_millis(80),
            None,
            &probe,
        ))
        .expect_err("an unreadable round files no receipt");
    let message: String = refusal.message();
    assert!(
        message.contains("The pool's write groups could not be read"),
        "the report says the pool's write groups were not read: {message}"
    );
}

/// What:
///  The txgs file as the real pool writes it while healthy ends the wait at its deadline.
/// Why:
///  A healthy pool keeps one group in state O for four seconds,
///  and its committed groups write in under 0.1 s;
///  the wait must end at its deadline with a dead root half and a healthy pool.
#[test]
fn a_healthy_pool_open_round_ends_the_wait_at_its_deadline() {
    let stand_in: PathBuf = fixture("wait-healthy-pool");
    let proc_root: PathBuf = stand_in.join("proc");
    let kstat_root: PathBuf = stand_in.join("kstat");
    std::fs::create_dir_all(proc_root.as_path()).expect("the stand-in /proc is made");
    std::fs::create_dir_all(kstat_root.join("one").as_path()).expect("the stand-in pool is made");
    std::fs::write(proc_root.join("uptime").as_path(), "100.00 100.00\n")
        .expect("the stand-in uptime is written");
    std::fs::write(
        kstat_root.join("one").join("txgs").as_path(),
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 80000000000 C 0 0 0 0 0 5000000000 0 0 5000000\n\
         2 81000000000 C 0 0 0 0 0 5000000000 0 0 4000000\n\
         3 96000000000 O 0 0 0 0 0 0 0 0 0\n",
    )
    .expect("the stand-in txgs file is written");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-healthy-pool-results");
    let started = std::time::Instant::now();
    let ended = runtime().block_on(async {
        return tokio::time::timeout(
            Duration::from_secs(1),
            wait_for_recorded_answer_while_alive(
                &folder,
                &request(),
                Duration::from_millis(80),
                None,
                &probe,
            ),
        )
        .await;
    });
    let elapsed = started.elapsed();
    let refusal: WaitRefusal = ended
        .expect("the wait ends at its deadline with a healthy pool")
        .expect_err("no receipt is filed");
    assert!(
        elapsed < Duration::from_secs(1),
        "the wait ended in {elapsed:?}"
    );
    let message: String = refusal.message();
    assert!(
        message.contains("The pool is not writing slowly"),
        "the report says the pool is healthy: {message}"
    );
}

/// What:
///  A group in state S writing for three seconds keeps the wait going past its deadline.
/// Why:
///  The group syncing now is the pool writing;
///  its writing began at birth + otime + qtime + wtime.
#[test]
fn an_s_write_group_for_three_seconds_keeps_the_wait_going() {
    let stand_in: PathBuf = a_liveness_probe(
        "wait-s-three-seconds",
        100.0,
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 96000000000 S 0 0 0 0 0 1000000000 0 0 0\n",
    );
    let kstat_root: PathBuf = stand_in.join("kstat");
    let proc_root: PathBuf = stand_in.join("proc");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-s-three-seconds-results");
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    let publisher: CloneMountReceipt = answer.clone();
    let publishing_folder: ReceiptsFolder = folder.clone();
    let publish = async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        publishing_folder
            .publish(&publisher)
            .expect("the late receipt is filed");
    };
    runtime().block_on(async {
        let request: MountRequest = request();
        let waited = wait_for_recorded_answer_while_alive(
            &folder,
            &request,
            Duration::from_millis(100),
            None,
            &probe,
        );
        let (found, ()) = tokio::join!(waited, publish);
        assert_eq!(
            found.expect("a slow S group keeps the wait going past its deadline"),
            answer,
        );
    });
}

/// What:
///  A young open group and a newest committed group with 18 s of sync keep the wait going.
/// Why:
///  Between two slow writes the open group is young;
///  the newest committed group's sync time says the pool is still slow.
#[test]
fn a_young_open_group_with_a_slow_newest_commit_keeps_the_wait_going() {
    let stand_in: PathBuf = a_liveness_probe(
        "wait-slow-commit",
        100.0,
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 70000000000 C 0 0 0 0 0 5000000000 0 0 18000000000\n\
         2 96000000000 O 0 0 0 0 0 0 0 0 0\n",
    );
    let kstat_root: PathBuf = stand_in.join("kstat");
    let proc_root: PathBuf = stand_in.join("proc");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-slow-commit-results");
    let answer: CloneMountReceipt = receipt(NONCE, MountOperation::Mount);
    let publisher: CloneMountReceipt = answer.clone();
    let publishing_folder: ReceiptsFolder = folder.clone();
    let publish = async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        publishing_folder
            .publish(&publisher)
            .expect("the late receipt is filed");
    };
    runtime().block_on(async {
        let request: MountRequest = request();
        let waited = wait_for_recorded_answer_while_alive(
            &folder,
            &request,
            Duration::from_millis(100),
            None,
            &probe,
        );
        let (found, ()) = tokio::join!(waited, publish);
        assert_eq!(
            found.expect("a slow newest committed group keeps the wait going"),
            answer,
        );
    });
}

/// What:
///  A quick committed group after the slow one ends the wait.
/// Why:
///  The first quick round ends the slow stretch;
///  the wait ends at its deadline with words that say the pool is not writing slowly.
#[test]
fn a_quick_commit_after_a_slow_one_ends_the_wait() {
    let stand_in: PathBuf = a_liveness_probe(
        "wait-quick-after-slow",
        100.0,
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 70000000000 C 0 0 0 0 0 5000000000 0 0 18000000000\n\
         2 81000000000 C 0 0 0 0 0 5000000000 0 0 5000000\n\
         3 96000000000 O 0 0 0 0 0 0 0 0 0\n",
    );
    let kstat_root: PathBuf = stand_in.join("kstat");
    let proc_root: PathBuf = stand_in.join("proc");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-quick-after-slow-results");
    let started = std::time::Instant::now();
    let ended = runtime().block_on(async {
        return tokio::time::timeout(
            Duration::from_secs(1),
            wait_for_recorded_answer_while_alive(
                &folder,
                &request(),
                Duration::from_millis(80),
                None,
                &probe,
            ),
        )
        .await;
    });
    let elapsed = started.elapsed();
    let refusal: WaitRefusal = ended
        .expect("the wait ends at its deadline after the quick round")
        .expect_err("no receipt is filed");
    assert!(
        elapsed < Duration::from_secs(1),
        "the wait ended in {elapsed:?}"
    );
    assert!(
        refusal.message().contains("The pool is not writing slowly"),
        "{}",
        refusal.message()
    );
}

/// What:
///  Another pool's slow write does not keep this clone's wait going.
/// Why:
///  The wrapper knows the clone's pool and reads that pool's file only.
#[test]
fn another_pools_slow_write_does_not_keep_the_wait_going() {
    let stand_in: PathBuf = a_liveness_probe("wait-other-pool", 100.0, a_healthy_txgs());
    std::fs::create_dir_all(stand_in.join("kstat/two").as_path()).expect("the other pool folder");
    std::fs::write(
        stand_in.join("kstat/two/txgs").as_path(),
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 70000000000 S 0 0 0 0 0 10000000000 0 0 0\n",
    )
    .expect("the other pool txgs");
    let kstat_root: PathBuf = stand_in.join("kstat");
    let proc_root: PathBuf = stand_in.join("proc");
    let probe: TheRequestsLiveness<'_> = the_probe_for(
        kstat_root.as_path(),
        proc_root.as_path(),
        "one",
        THE_WAIT_CEILING,
    );
    let folder: ReceiptsFolder = folder("wait-other-pool-results");
    let started = std::time::Instant::now();
    let ended = runtime().block_on(async {
        return tokio::time::timeout(
            Duration::from_secs(1),
            wait_for_recorded_answer_while_alive(
                &folder,
                &request(),
                Duration::from_millis(80),
                None,
                &probe,
            ),
        )
        .await;
    });
    let elapsed = started.elapsed();
    let refusal: WaitRefusal = ended
        .expect("another pool's slow write does not extend this wait")
        .expect_err("no receipt is filed");
    assert!(
        elapsed < Duration::from_secs(1),
        "the wait ended in {elapsed:?}"
    );
    assert!(
        refusal.message().contains("The pool is not writing slowly"),
        "{}",
        refusal.message()
    );
}

/// What:
///  A stand-in S group that never ends ends at a short ceiling handed in,
///  with the words.
/// Why:
///  Nothing waits for ever;
///  the owner requires a ceiling,
///  and the report says what it saw,
///  that the request stays and what to type.
#[test]
fn a_never_ending_s_group_ends_at_the_ceiling_with_its_words() {
    let stand_in: PathBuf = a_liveness_probe(
        "wait-ceiling",
        100.0,
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
         1 96000000000 S 0 0 0 0 0 1000000000 0 0 0\n",
    );
    let ceiling: Duration = Duration::from_millis(150);
    let kstat_root: PathBuf = stand_in.join("kstat");
    let proc_root: PathBuf = stand_in.join("proc");
    let probe: TheRequestsLiveness<'_> =
        the_probe_for(kstat_root.as_path(), proc_root.as_path(), "one", ceiling);
    let folder: ReceiptsFolder = folder("wait-ceiling-results");
    let started = std::time::Instant::now();
    let ended = runtime().block_on(async {
        return tokio::time::timeout(
            Duration::from_secs(3),
            wait_for_recorded_answer_while_alive(
                &folder,
                &request(),
                Duration::from_millis(50),
                None,
                &probe,
            ),
        )
        .await;
    });
    let elapsed = started.elapsed();
    let refusal: WaitRefusal = ended
        .expect("the short ceiling ends the wait")
        .expect_err("no receipt is filed");
    assert!(
        elapsed >= ceiling,
        "the wait ended at {elapsed:?}, before its {ceiling:?} ceiling"
    );
    let message: String = refusal.message();
    for part in [
        "the wait stopped at its 150 millisecond ceiling",
        "the pool is still writing",
        "durable request stays on the clone",
        "git monochromatic-git-policy-cli doctor",
    ] {
        assert!(
            message.contains(part),
            "the report says {part:?}: {message}"
        );
    }
}

/// Real private records around the existing receipt reader.
#[path = "unanswered_requests_on_a_removal_and_its_reversal_tests.rs"]
mod unanswered_requests_on_a_removal;

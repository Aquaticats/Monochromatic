//! What:
//!  The guest arm of the resume:
//!  a removal entered once,
//!  its destruction plan left standing,
//!  and a bookmark made after that record so no line of it explains the bookmark,
//!  then the same resume once with no force,
//!  once with one,
//!  and once with two.
//! Why:
//!  The lineage arm holds the bookmark rule for a fresh removal
//!  and takes its plan away before the force scenes,
//!  so nothing in a guest had ever read the count at a plan that stands
//!  (issue 6722).
//!  The rule and the count are the records' own:
//!  a bookmark no live snapshot and no plan line explains refuses the whole removal,
//!  one force refuses at it,
//!  and two forces pass it and name it among the names that go with the clone's head
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "One force refuses at a bookmark nothing explains";
//!  `SPEC.md`,
//!  the bookmark rule and the force passage beside it).
//!  A resume that goes past the rule reads the clone's own `unmount` request before it rewrites the plan
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The removal intent"),
//!  and a state with no request is refused there,
//!  so this arm's unmount answer files the request the entry made with the release's own writer
//!  and answers it `done`,
//!  which is the state a run leaves after that write and before its receipt.
//!  Starting the root handler to file the receipt instead would cost a second program in the
//!  guest whose sweep reads a configuration and a pass record this fixture does not make,
//!  and nothing of this arm's claim is about the mount work.
//!  A run on this machine prints one `SKIPPED` line,
//!  which the recipe reads as a failure when it meant the arm to run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the removal resume guest arms', () => { /* plan, bookmark, no force, one, two */ });
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::TheLiveClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::AStagingFolderAControlAnswers;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    EnteredRemoval,
    RemovalEntry,
    enter_the_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_live_fixtures::{
    LivePoolFixture,
    PoolVariables,
    SLOT,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume::start_the_removal_with_force;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};

/// The variable naming the guest this arm may run in.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_RESUME_GUEST";
/// The variable naming the file-backed pool the arm builds.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_RESUME_POOL";
/// The variable naming the OpenZFS 2.4.4 prefix the guest carries.
const PREFIX_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_RESUME_PREFIX";
/// The variable naming the folder the pool's image and the fixture repository live under.
const ROOT_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_RESUME_ROOT";

/// The guest directory the fixture lives in when the driver names none.
const DEFAULT_ROOT: &str = "/var/lib/zfs-step-14-resume-fixture";
/// The pool the arm builds when the driver names none.
const DEFAULT_POOL: &str = "zfsstep14resume";
/// The clone's own snapshot,
/// which the plan the first entry writes names.
const OWN_SNAPSHOT: &str = "worktree-own";
/// What:
///  The snapshot the arm makes after the plan stands,
///  whose bookmark is the one nothing explains.
/// Why:
///  A bookmark a live snapshot explains passes,
///  and the plan's line explains a bookmark only of the tuple it already names,
///  so the bookmark has to come from a snapshot no line and no live object carries.
const MADE_AFTER_THE_PLAN: &str = "made-after-the-plan";
/// The bookmark of that snapshot,
/// which outlives it.
const NOTHING_EXPLAINS_IT: &str = "from-made-after";

/// The four variables and the two defaults this arm's fixture takes.
fn variables() -> PoolVariables {
    return PoolVariables {
        guest: GUEST_VARIABLE,
        pool: POOL_VARIABLE,
        prefix: PREFIX_VARIABLE,
        root: ROOT_VARIABLE,
        default_root: DEFAULT_ROOT,
        default_pool: DEFAULT_POOL,
    };
}

/// What:
///  The unmount answer the arm gives:
///  the request the entry made filed on the clone by the release's own writer,
///  then a `done` answer carrying that request's nonce.
/// Why:
///  The resume refuses a plan that stands while the clone carries no request,
///  so a scene with no request would stop before it rewrote anything and read no bookmark twice.
///  The property write is the release's own,
///  and the receipt is scripted because the root handler answers it and this fixture starts none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmount = { asked: 0, requestTheUnmount: (intent) => { write(intent); return { ...done, nonce: intent.nonce }; } };
/// ```
struct TheRequestFiledAndAnswered {
    /// The clone the request is written on.
    clone: String,
    /// The GUID the answer is filed for.
    clone_guid: DatasetGuid,
    /// How many requests reached this answer.
    asked: Cell<usize>,
}

impl RemovalUnmount for TheRequestFiledAndAnswered {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        // What: the clone-local values carried by the forced request.
        // Why:  the guest must file the same caller and force properties that accompany a real unmount.
        values: &monochromatic_zfs_request_to_openzfs_kernel_device::NvList,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        self.asked.set(self.asked.get() + 1);
        let writer: CloneIntentWriter = CloneIntentWriter::open(&LiveGate, self.clone.as_str())
            .map_err(|refusal| {
                return RemovalStop::UnmountFailed {
                    step: String::from("intent"),
                    said: refusal.message(),
                };
            })?;
        writer.request_carrying(intent, values).map_err(|refusal| {
            return RemovalStop::UnmountFailed {
                step: String::from("intent"),
                said: refusal.message(),
            };
        })?;
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

/// The clone's own `unmount` request as the pool answers it,
/// which is the value the reader a resume uses would parse.
fn the_request_on_the_clone(fixture: &LivePoolFixture) -> String {
    return fixture
        .ask(
            "zfs",
            &[
                "get",
                "-H",
                "-o",
                "value",
                DESIRED_STATE_PROPERTY,
                fixture.clone().as_str(),
            ],
        )
        .trim()
        .to_string();
}

/// The plan file's own bytes,
/// or an empty list when no plan stands.
fn the_plans_bytes(path: &Path) -> Option<Vec<u8>> {
    return std::fs::read(path).ok();
}

/// The plan's file name in the plan folder.
fn the_plans_path(
    fixture: &LivePoolFixture,
    clone_guid: DatasetGuid,
) -> PathBuf {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
        fixture.common().as_path(),
    )
    .join(clone_guid.file_name());
}

/// What:
///  The refusal a scene met,
///  or a panic naming the answer when the scene did not stop at all.
/// Why:
///  A scene green because it met another refusal than its own is not green,
///  so each count reads the stop it expects and names what it met instead,
///  and the sentence has to carry the spelling the record says passes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = theBookmarkRefusalOf(started, force);
/// ```
fn the_bookmark_refusal_of(
    started: Result<TheStart, RemovalStop>,
    force: &str,
) -> String {
    let stop: RemovalStop = match started {
        Ok(_) => panic!(
            "{force} must refuse at the bookmark rule, and this scene entered the removal instead"
        ),
        Err(stop) => stop,
    };
    assert!(
        stop.message().contains("--force --force"),
        "the refusal names the two forces that pass it, for {force}: {}",
        stop.message()
    );
    match &stop {
        RemovalStop::BookmarksRefused {
            refused,
            ..
        } => {
            assert_eq!(
                refused.len(),
                1,
                "{force} refuses at the one bookmark nothing explains, and the refusal named {refused:?}"
            );
            return refused[0].name.clone();
        }
        other => panic!("{force} stopped at the bookmark rule, not at {other:?}"),
    }
}

#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn the_removal_resume_guest_arms() {
    let Some(fixture) =
        LivePoolFixture::from_environment("the_removal_resume_guest_arms", &variables())
    else {
        return;
    };
    println!("RESUME guest={} pool={}", fixture.guest, fixture.pool);
    fixture.build(&[OWN_SNAPSHOT]);
    let reads: LiveRemovalReads = LiveRemovalReads::open().expect("the guest has /dev/zfs");
    let recorded: RecordedBinding = fixture.recorded();
    fixture.write_the_adds_records(&recorded);
    let common: PathBuf = fixture.common();
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir: common.as_path(),
        slot: SLOT,
    };
    let unmount: TheRequestFiledAndAnswered = TheRequestFiledAndAnswered {
        clone: fixture.clone(),
        clone_guid: recorded.clone_guid,
        asked: Cell::new(0),
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let probe: ZfsDatasetReader = ZfsDatasetReader::open().expect("the guest has /dev/zfs");
    // The first removal enters, and its own write is the plan every scene below resumes.
    let first_run: EnteredRemoval =
        enter_the_removal(&entry, &reads, &unmount, &TheLiveClock, &staging)
            .expect("the fresh removal enters against a healthy clone");
    assert_eq!(
        first_run.plan.attempts.len(),
        1,
        "the clone's one own snapshot is the plan's one tuple"
    );
    println!(
        "RESUME fresh=entered snapshots={} plan=stands",
        first_run.plan.attempts.len()
    );
    let plan_path: PathBuf = the_plans_path(&fixture, recorded.clone_guid);
    assert_eq!(
        plan_path, first_run.plan_path,
        "the entry published its record at the one place a resume reads a plan from"
    );
    // A bookmark made after the record: its snapshot goes and the kernel keeps the bookmark, and no line of the plan
    // names the tuple it carries.
    let made_after: String = format!("{}@{MADE_AFTER_THE_PLAN}", fixture.clone());
    let the_bookmark: String = format!("{}#{NOTHING_EXPLAINS_IT}", fixture.clone());
    fixture.run("zfs", &["snapshot", made_after.as_str()]);
    fixture.run(
        "zfs",
        &["bookmark", made_after.as_str(), the_bookmark.as_str()],
    );
    fixture.run("zfs", &["destroy", made_after.as_str()]);
    assert!(
        fixture.exists(the_bookmark.as_str()),
        "the kernel keeps a bookmark whose snapshot it destroyed"
    );
    assert!(
        !fixture.exists(made_after.as_str()),
        "the snapshot the bookmark came from is gone, so no live snapshot explains it"
    );
    println!("RESUME bookmark-nothing-explains={the_bookmark} source-snapshot=gone");
    // The state a resume may meet: the plan's own bytes and the request the first run filed on the clone.
    let the_plan_as_it_stood: Option<Vec<u8>> = the_plans_bytes(plan_path.as_path());
    let the_request_as_it_stood: String = the_request_on_the_clone(&fixture);
    assert!(
        the_request_as_it_stood.ends_with(":unmount"),
        "the first run left an `unmount` request on the clone: {the_request_as_it_stood}"
    );

    // Scene one: no force refuses at the bookmark rule, names the bookmark, and writes nothing.
    let asked_before: usize = unmount.asked.get();
    let no_force: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &entry,
            reads: &reads,
            unmount: &unmount,
            staging: &staging,
            clock: &TheLiveClock,
            probe: &probe,
            force: RemovalForce::none(),
            holders: None,
            forced_arm: None,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    assert_eq!(
        the_bookmark_refusal_of(no_force, "a removal with no force"),
        the_bookmark
    );
    assert_eq!(
        unmount.asked.get(),
        asked_before,
        "the bookmark rule refuses before the order asks for an unmount"
    );
    assert_eq!(
        the_plans_bytes(plan_path.as_path()),
        the_plan_as_it_stood,
        "a refused resume leaves the plan's own bytes as they stood"
    );
    assert_eq!(
        the_request_on_the_clone(&fixture),
        the_request_as_it_stood,
        "a refused resume files no request on the clone"
    );
    assert!(
        fixture.exists(the_bookmark.as_str()) && fixture.exists(fixture.clone().as_str()),
        "a refused resume destroys neither the bookmark nor the clone"
    );
    println!("RESUME no-force=refused refusal=bookmarks-refused asked=0 plan=kept request=kept");

    // Scene two: one force refuses at the same bookmark, which is the gradation the record gives.
    let one_force: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &entry,
            reads: &reads,
            unmount: &unmount,
            staging: &staging,
            clock: &TheLiveClock,
            probe: &probe,
            force: RemovalForce::of_count(1),
            holders: None,
            forced_arm: Some(&TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    assert_eq!(
        the_bookmark_refusal_of(one_force, "a removal with one force"),
        the_bookmark
    );
    assert_eq!(
        unmount.asked.get(),
        asked_before,
        "one force refuses at the bookmark rule before the order asks for an unmount"
    );
    assert_eq!(
        the_plans_bytes(plan_path.as_path()),
        the_plan_as_it_stood,
        "one force's refusal leaves the plan's own bytes as they stood"
    );
    println!("RESUME one-force=refused refusal=bookmarks-refused asked=0 plan=kept request=kept");

    // Scene three: two forces adopt the plan that stands, ask for the unmount again, keep every line, and name the
    // bookmark among the names that go with the clone's head.
    let two_forces: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &entry,
            reads: &reads,
            unmount: &unmount,
            staging: &staging,
            clock: &TheLiveClock,
            probe: &probe,
            force: RemovalForce::of_count(2),
            holders: None,
            forced_arm: Some(&TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    let adopted = match two_forces {
        Ok(TheStart::Present {
            entered,
        }) => entered,
        Ok(TheStart::Gone {
            ..
        }) => panic!("a clone the pool answers is never the head-gone path"),
        Err(stop) => panic!(
            "two forces pass a bookmark nothing explains, and this scene stopped instead: {}",
            stop.message()
        ),
    };
    assert_eq!(
        adopted.plan.attempts.first(),
        first_run.plan.attempts.first(),
        "the adopted plan keeps the first run's own line"
    );
    assert!(
        adopted.plan.attempts.len() > first_run.plan.attempts.len(),
        "the settlement writes a line at the name the pool answered live: {:?}",
        adopted.plan.attempts
    );
    assert_ne!(
        adopted.plan.facts.unmount_nonce, first_run.plan.facts.unmount_nonce,
        "the rewritten plan names this run's own request"
    );
    assert_eq!(
        adopted.plan.head, first_run.plan.head,
        "the head word is the plan's own and no force changes it"
    );
    assert!(
        adopted.lost.bookmarks.contains(&the_bookmark),
        "the loss names the bookmark that goes with the clone's head: {}",
        adopted.lost.text()
    );
    assert_eq!(
        the_request_on_the_clone(&fixture),
        format!("v1:{}:unmount", adopted.plan.facts.unmount_nonce.as_str()),
        "the clone carries this run's request, which is the nonce the rewritten plan records"
    );
    let rewritten: String =
        std::fs::read_to_string(plan_path.as_path()).expect("the plan this run published reads");
    assert!(
        rewritten.contains(adopted.plan.facts.unmount_nonce.as_str()),
        "the file holds the nonce this run asked under: {rewritten}"
    );
    assert!(
        fixture.exists(the_bookmark.as_str()),
        "the plan's rewrite destroys nothing, so the bookmark still stands until the names are sent"
    );
    println!(
        "RESUME two-forces=adopted refusal=none asked={} lines-kept=1 plan=rewritten bookmark=lost request=this-runs",
        unmount.asked.get() - asked_before
    );

    fixture.teardown();
    println!("RESUME done");
}

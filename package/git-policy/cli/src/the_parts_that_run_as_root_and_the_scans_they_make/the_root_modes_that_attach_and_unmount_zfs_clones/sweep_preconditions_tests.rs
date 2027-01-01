//! What:
//!  Controls of what a run checks before any attach:
//!  the probe's record for this boot,
//!  the pool's name and state,
//!  whether the checkout walks,
//!  and the checkout's covered entry.
//! Why:
//!  A failed prerequisite authorizes no attachment,
//!  and each failure sends a person somewhere else,
//!  so every answer of the record and every state is proved here without a device:
//!  a record is text and a checkout is a fixture folder.
//!  The covered entry is driven as a value,
//!  because the flag on a real entry is a root's act on a machine's own dataset.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(probeStanding(record, boot, path).kind).toBe('passed');
//! ```

use super::{
    BootFacts,
    checkout_state,
    complete,
    complete_with_entry,
    pool_name_of,
    pool_state,
    prepare,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReadyState;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_fingerprint::{
    FingerprintPaths,
    ProbeFingerprint,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_arms::{
    ProbeArm,
    ProbeStep,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_record::{
    ABSENT,
    ProbeRecord,
    RECORD_KIND,
    RECORD_VERSION,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_report::{
    ProbeReport,
    ProbeVerdict,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_status_line::StepLine;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReadRefusal,
    EntryReader,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_verdict::verify;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_checkout_mount::{
    CheckoutMount,
    CheckoutMountRefusal,
    CheckoutMounts,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_covered_entry::the_required_owner;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::{
    ProbeStanding,
    boot_identifier,
    probe_fingerprint_standing,
    probe_standing,
    read_probe_standing,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_refusals::ProbeRefusal;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use std::path::{
    Path,
    PathBuf,
};

/// The pinned parent the controls name.
const PARENT: &str = "zpcachyos/nosnap/clones";

/// The checkout the controls walk.
const CHECKOUT: &str = "/fixture/checkout";

/// The running machine's fingerprint,
/// which every record this control writes pins.
fn running() -> ProbeFingerprint {
    return ProbeFingerprint::read(&FingerprintPaths::live())
        .expect("this machine's fingerprint reads");
}

/// One record a probe that passed writes,
/// in the mode's own shape and with the running fingerprint.
fn passed_record(boot: &str) -> String {
    let live: ProbeFingerprint = running();
    return format!(
        "{RECORD_VERSION}\nkind {RECORD_KIND}\nstate finished\nboot {boot}\nkernel {}\nmodule {}\nsrcversion {}\nbuild-id {}\nhandler {}\ntime 2026-11-21T20:00:00-05:00\nverdict passed\nverdict-step none\n",
        live.kernel_release,
        live.module_version.as_deref().unwrap_or(ABSENT),
        live.module_srcversion.as_deref().unwrap_or(ABSENT),
        live.module_build_id.as_deref().unwrap_or(ABSENT),
        live.handler.as_deref().unwrap_or(ABSENT)
    );
}

/// One record a probe that failed writes.
fn failed_record(
    boot: &str,
    step: &str,
) -> String {
    return format!(
        "{RECORD_VERSION}\nkind {RECORD_KIND}\nstate finished\nboot {boot}\nverdict failed\nverdict-step {step}\n"
    );
}

/// One scripted checkout mount,
/// which the walk controls answer so no control reads this host's shared home.
struct ScriptedMounts {
    /// What it answers.
    answer: Result<CheckoutMount, CheckoutMountRefusal>,
}

impl CheckoutMounts for ScriptedMounts {
    fn mount_holding(
        &self,
        _checkout: &Path,
    ) -> Result<CheckoutMount, CheckoutMountRefusal> {
        return self.answer.clone();
    }
}

/// One checkout mount that is shared.
fn a_shared_mount() -> ScriptedMounts {
    return ScriptedMounts {
        answer: Ok(CheckoutMount {
            source: String::from("zpcachyos/ROOT/cos/home/monochromatic-git-checkout"),
            filesystem_type: String::from("zfs"),
            mount_point: PathBuf::from("/fixture/checkout"),
            shared: Some(String::from("shared:217")),
        }),
    };
}

/// One checkout mount that is private.
fn a_private_mount() -> ScriptedMounts {
    return ScriptedMounts {
        answer: Ok(CheckoutMount {
            source: String::from("zpcachyos/ROOT/cos/home/monochromatic-git-checkout"),
            filesystem_type: String::from("zfs"),
            mount_point: PathBuf::from("/fixture/checkout"),
            shared: None,
        }),
    };
}

/// One fixture folder of this control's own,
/// removed however the control ends.
struct Fixture {
    /// The folder.
    path: PathBuf,
}

impl Fixture {
    /// A fresh folder under this process's own temporary root.
    fn new(name: &str) -> Self {
        return Fixture {
            path: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
                format!("sweep-preconditions-{name}").as_str(),
            ),
        };
    }

    /// The folder,
    /// with a `.claude/worktrees` chain inside it when asked,
    /// and the record file when one is given.
    fn with_checkout(
        self,
        record: Option<&str>,
    ) -> Self {
        let parent: PathBuf = self.path.join("checkout").join(".claude").join("worktrees");
        std::fs::create_dir_all(parent.as_path()).expect("the checkout chain is made");
        if let Some(text) = record {
            std::fs::write(self.path.join("probe-record"), text).expect("the record is written");
        }
        return self;
    }

    /// The fixture checkout's path.
    fn checkout(&self) -> PathBuf {
        return self.path.join("checkout");
    }

    /// The record's path.
    fn record(&self) -> PathBuf {
        return self.path.join("probe-record");
    }
}

/// The statistics a pool's answer carries,
/// which this control reads no field of.
fn stats() -> monochromatic_zfs_request_to_openzfs_kernel_device::DmuObjsetStats {
    return monochromatic_zfs_request_to_openzfs_kernel_device::DmuObjsetStats {
        dds_num_clones: 0,
        dds_creation_txg: 1,
        dds_guid: 1,
        dds_type: 2,
        dds_is_snapshot: 0,
        dds_inconsistent: 0,
        dds_redacted: 0,
        dds_origin: [0; 256],
        dds_flags: 0,
    };
}

/// The identity a pool's answer for the pinned parent carries.
fn identity_of_one_dataset() -> DatasetIdentity {
    return DatasetIdentity {
        stats: stats(),
        properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
    };
}

/// A pool that answers one dataset and nothing else.
struct OneDataset {
    /// The dataset it holds.
    held: Option<String>,
    /// The words it refuses with,
    /// for a pool that is not ready.
    refusal: String,
    /// The errno the binding would carry,
    /// where a control names one.
    errno: Option<i32>,
}

impl DatasetReader for OneDataset {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return match &self.held {
            Some(held) if held == dataset => Ok(identity_of_one_dataset()),
            _ => Err(ReadFailure {
                said: self.refusal.clone(),
                errno: self.errno,
            }),
        };
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

/// This boot's identifier is the kernel's own,
/// and it is not empty.
#[test]
fn this_boots_identifier_is_the_kernels_own() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    assert!(!boot.is_empty());
    assert!(
        boot.len() <= 36,
        "the record's bound holds this boot: {boot}"
    );
}

/// A timed-out probe has no failing step.
/// Each real boot in the guest recorded its progress on separate lines.
/// Even a partial record must keep the sweep blocked without inventing a failed step.
#[test]
fn a_timed_out_probe_reports_its_progress_and_still_blocks_the_sweep() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let header: String = format!(
        "{RECORD_VERSION}\nkind {RECORD_KIND}\nstate finished\nboot {boot}\nverdict timed-out\nverdict-step none\n"
    );
    for (in_flight, last_finished) in [
        ("closing-scan", "unmount"),
        ("scan-after-holder", "scan-while-held"),
    ] {
        let record: String =
            format!("{header}last-finished {last_finished}\nin-flight {in_flight}\n");
        let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
            .expect_err("the timeout never enables a managed attach");
        let message: String = refusal.message();
        assert!(
            message.contains(format!("in progress was `{in_flight}`").as_str())
                && message.contains(format!("last completed step was `{last_finished}`").as_str())
                && message.contains("timed-out")
                && message.contains("Nothing was enumerated"),
            "{message}"
        );
    }
    for (progress, expected) in [
        ("", "no step in progress was recorded"),
        (
            "last-finished none\nin-flight none\n",
            "no completed step was recorded",
        ),
        (
            "last-finished unmount\nin-flight \n",
            "last completed step was `unmount`",
        ),
        (
            "in-flight closing-scan\n",
            "step in progress was `closing-scan`",
        ),
    ] {
        let refusal: ProbeRefusal =
            probe_standing(format!("{header}{progress}").as_str(), boot.as_str(), path)
                .expect_err("missing progress still blocks the sweep");
        let message: String = refusal.message();
        assert!(
            message.contains("timed-out")
                && !message.contains("`none`")
                && message.contains(expected),
            "{message}"
        );
    }
}

/// What:
///  A record that passed for this boot enables the managed route,
///  and every other verdict or boot blocks it.
/// Why:
///  An arm that could not run keeps the route blocked,
///  and a record another boot wrote says nothing about this kernel.
#[test]
fn a_record_enables_the_route_only_when_it_passed_for_this_boot() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    assert_eq!(
        probe_standing(passed_record(boot.as_str()).as_str(), boot.as_str(), path),
        Ok(ProbeStanding::Passed)
    );
    let blocked: ProbeRefusal = probe_standing(
        failed_record(boot.as_str(), "attach-exclusive-create").as_str(),
        boot.as_str(),
        path,
    )
    .expect_err("a failed arm blocks the route");
    assert!(
        matches!(blocked, ProbeRefusal::Blocked { .. }),
        "{blocked:?}"
    );
    assert!(
        blocked.message().contains("attach-exclusive-create"),
        "the refusal names the step: {}",
        blocked.message()
    );
    assert!(
        blocked.message().contains("Nothing was enumerated"),
        "the refusal says nothing acted: {}",
        blocked.message()
    );
    let skipped: ProbeRefusal = probe_standing(
        format!("boot {boot}\nverdict skipped\nverdict-step device\n").as_str(),
        boot.as_str(),
        path,
    )
    .expect_err("a skipped probe blocks the route");
    assert!(
        matches!(skipped, ProbeRefusal::Blocked { .. }),
        "{skipped:?}"
    );
    let another: ProbeRefusal = probe_standing(
        passed_record("00000000-0000-4000-8000-000000000000").as_str(),
        boot.as_str(),
        path,
    )
    .expect_err("another boot's record is stale");
    assert!(
        matches!(another, ProbeRefusal::AnotherBoot { .. }),
        "{another:?}"
    );
    assert!(
        another.message().contains("is another boot's"),
        "the refusal says the record is another boot's: {}",
        another.message()
    );
    let no_verdict: ProbeRefusal =
        probe_standing(format!("boot {boot}\n").as_str(), boot.as_str(), path)
            .expect_err("a record with no verdict enables nothing");
    assert!(
        matches!(no_verdict, ProbeRefusal::Unreadable { .. }),
        "{no_verdict:?}"
    );
}

/// The record a probe writes when an arm could not run,
/// from the record's own writer,
/// with every step before the walk's checkout passed.
/// Why:
///  The step lines handed in are the ones a guest's record held at 2026-12-13T18:47Z,
///  `checkout-root` not exercised with `several-mounted-checkouts`
///  and `read-source-name` not exercised with `no-mounted-checkout`,
///  and `ProbeRecord::text` writes them in the grammar the sweep reads
///  (`the_root_start_probe/probe_record.rs`).
fn a_record_blocked_before_the_attach(not_exercised: &[StepLine]) -> String {
    let live: ProbeFingerprint = running();
    let mut report: ProbeReport = ProbeReport::new();
    for step in [
        ProbeStep::Unshare,
        ProbeStep::PrivatePropagation,
        ProbeStep::ScratchTmpfs,
        ProbeStep::ScratchTree,
        ProbeStep::WalkSlot,
        ProbeStep::WalkRefusalControls,
    ] {
        report.record(StepLine::passed(step));
    }
    for line in not_exercised {
        report.record(line.clone());
    }
    let record: ProbeRecord = ProbeRecord {
        fingerprint: &live,
        time: "2026-12-13T18:47:00+00:00",
        source: None,
        source_refusal: None,
        report: &report,
        verdict: ProbeVerdict::Blocked {
            arm: ProbeArm::Walk,
        },
        worker_namespace: None,
        holder_namespace: None,
        skip_reason: None,
    };
    return record.text();
}

/// What:
///  A record whose verdict names no step still says which step did not run,
///  with the reason word beside it,
///  and the sweep never reads `none` as a step.
/// Why:
///  A guest's encrypted checkout blocked with two mounted instances of the checkout dataset,
///  and the sweep said the record named the step `none`,
///  which is no step and tells a person nothing.
///  An arm that could not run keeps the managed route blocked,
///  so the refusal names the step the record proves and every way forward.
#[test]
fn a_blocked_record_names_the_step_that_did_not_run_with_its_reason() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let record: String = a_record_blocked_before_the_attach(&[
        StepLine::not_exercised(ProbeStep::CheckoutRoot, "several-mounted-checkouts", None),
        StepLine::not_exercised(ProbeStep::ReadSourceName, "no-mounted-checkout", None),
    ]);
    assert!(
        record.contains(
            "step checkout-root not-exercised errno none reason several-mounted-checkouts"
        ),
        "{record}"
    );
    let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
        .expect_err("an arm that could not run blocks the route");
    let message: String = refusal.message();
    assert!(
        message.contains("verdict `blocked`")
            && message.contains("`checkout-root`")
            && message.contains("`several-mounted-checkouts`")
            && !message.contains("`none`"),
        "the refusal names the step and the reason and never `none`: {message}"
    );
    assert!(
        message.contains("leave one mounted instance")
            && message.contains("Nothing was enumerated"),
        "the refusal says what settles it and that nothing acted: {message}"
    );
}

/// What:
///  The step named is the earliest one in the probe's own order,
///  whatever order a record's lines stand in.
/// Why:
///  The step lines are the record's proof,
///  and a later step's reason says nothing about the step that stopped the probe first.
#[test]
fn the_step_named_is_the_earliest_the_record_proves() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let record: String = a_record_blocked_before_the_attach(&[
        StepLine::not_exercised(ProbeStep::ReadSourceName, "no-mounted-checkout", None),
        StepLine::not_exercised(ProbeStep::CheckoutRoot, "several-mounted-checkouts", None),
    ]);
    let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
        .expect_err("an arm that could not run blocks the route");
    let message: String = refusal.message();
    assert!(
        message.contains("`checkout-root`") && !message.contains("read-source-name"),
        "the refusal names the earliest step and not the later one: {message}"
    );
}

/// What:
///  A reason word this build does not read names the step and no cause.
/// Why:
///  The word is the record's,
///  and guessing which of the probe's look-ups it stood for is how a reader invents a cause the record never reported.
#[test]
fn an_unread_reason_word_names_the_step_and_invents_no_cause() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let record: String = a_record_blocked_before_the_attach(&[StepLine::not_exercised(
        ProbeStep::CheckoutRoot,
        "a-reason-this-build-does-not-read",
        None,
    )]);
    let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
        .expect_err("an arm that could not run blocks the route");
    let message: String = refusal.message();
    assert!(
        message.contains("`checkout-root`")
            && !message.contains("a-reason-this-build-does-not-read")
            && !message.contains("several-mounted-checkouts"),
        "the refusal names the step and no cause it cannot read: {message}"
    );
}

/// What:
///  A failed step is still the step the record names,
///  even beside a step that did not run.
/// Why:
///  A failure names the call that answered wrongly,
///  and a step that never ran is no substitute for it.
#[test]
fn a_failed_step_is_still_the_one_the_record_names() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let record: String = format!(
        "{}step checkout-root not-exercised errno none reason several-mounted-checkouts\n",
        failed_record(boot.as_str(), "move")
    );
    let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
        .expect_err("a failed arm blocks the route");
    let message: String = refusal.message();
    assert!(
        message.contains("names the step `move`") && !message.contains("checkout-root"),
        "the refusal names the failed step: {message}"
    );
}

/// What:
///  A record that names no step at all says so,
///  rather than naming `none` as a step.
/// Why:
///  A record written before this build has no step line to read,
///  and `none` is the record's word for an empty field,
///  never a step a person can look at.
#[test]
fn a_record_that_names_no_step_says_so() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let path: &Path = Path::new("/fixture/probe-record");
    let record: String = format!(
        "{RECORD_VERSION}\nkind {RECORD_KIND}\nstate finished\nboot {boot}\nverdict blocked\nverdict-step none\n"
    );
    let refusal: ProbeRefusal = probe_standing(record.as_str(), boot.as_str(), path)
        .expect_err("a blocked record refuses the route");
    let message: String = refusal.message();
    assert!(
        message.contains("names no step")
            && !message.contains("`none`")
            && message.contains("Nothing was enumerated"),
        "the refusal says the record names no step and never `none`: {message}"
    );
}

/// What:
///  A boot with no probe record attaches nothing,
///  and the refusal names the record and the modes a person runs.
/// Why:
///  The record is the only evidence that this boot's kernel passed the arms,
///  so its absence is a boot that attaches nothing rather than a boot that guesses.
#[test]
fn a_boot_with_no_record_attaches_nothing() {
    let fixture: Fixture = Fixture::new("no-record").with_checkout(None);
    let configuration: SweepConfiguration = SweepConfiguration {
        parent_dataset: String::from(PARENT),
        checkout: fixture.checkout(),
        checkout_dataset: String::from("zpcachyos/nosnap/checkout"),
    };
    let refusal: ProbeRefusal = prepare(
        &configuration,
        fixture.record().as_path(),
        &a_shared_mount(),
    )
    .expect_err("a missing record refuses the run");
    assert!(
        matches!(refusal, ProbeRefusal::Missing { .. }),
        "{refusal:?}"
    );
    assert!(
        refusal.message().contains("start-probe"),
        "the refusal names the mode that writes it: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains("every clone's mount intent stands untouched"),
        "the refusal says every intent stands: {}",
        refusal.message()
    );
}

/// The pool's name is the pinned parent's first component,
/// which is what the readiness record carries.
#[test]
fn the_pools_name_is_the_parents_first_component() {
    assert_eq!(pool_name_of(PARENT), "zpcachyos");
    assert_eq!(pool_name_of("pool"), "pool");
}

/// A pool whose parent answers is ready,
/// one whose parent is gone is not ready,
/// and one whose answer this route cannot read is unknown.
#[test]
fn the_pool_is_ready_only_when_the_parent_answers() {
    let answering: OneDataset = OneDataset {
        held: Some(String::from(PARENT)),
        refusal: String::from("no such pool"),
        errno: Some(libc::ENOENT),
    };
    assert_eq!(pool_state(&answering, PARENT), ReadyState::Ready);
    let gone: OneDataset = OneDataset {
        held: None,
        refusal: String::from("dataset does not exist"),
        errno: Some(libc::ENOENT),
    };
    assert_eq!(pool_state(&gone, PARENT), ReadyState::NotReady);
    let unreadable: OneDataset = OneDataset {
        held: None,
        refusal: String::from("the device answered EIO"),
        errno: Some(libc::EIO),
    };
    assert_eq!(pool_state(&unreadable, PARENT), ReadyState::Unknown);
    // A sentence that says a pool is gone is not the kernel's answer, so a read that kept no errno admits nothing.
    let words_only: OneDataset = OneDataset {
        held: None,
        refusal: String::from("dataset does not exist"),
        errno: None,
    };
    assert_eq!(pool_state(&words_only, PARENT), ReadyState::Unknown);
}

/// A checkout whose `.claude/worktrees` folder walks is ready,
/// and one that is not there is not ready.
#[test]
fn the_checkout_is_ready_only_when_the_walk_reaches_it() {
    let fixture: Fixture = Fixture::new("checkout").with_checkout(None);
    let (state, _said): (ReadyState, String) =
        checkout_state(fixture.checkout().as_path(), &a_shared_mount());
    assert_eq!(state, ReadyState::Ready);
    let absent: PathBuf = fixture.path.join("nothing-here");
    let (missing, said): (ReadyState, String) = checkout_state(absent.as_path(), &a_shared_mount());
    assert_eq!(missing, ReadyState::NotReady, "{said}");
    assert!(
        said.contains("nothing-here"),
        "the refusal names the checkout: {said}"
    );
}

/// A run whose prerequisites all hold is prepared,
/// and one whose checkout does not walk is refused before any device is opened.
#[test]
fn prepare_reads_the_record_and_the_checkout_before_any_device() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let fixture: Fixture =
        Fixture::new("prepared").with_checkout(Some(passed_record(boot.as_str()).as_str()));
    let configuration: SweepConfiguration = SweepConfiguration {
        parent_dataset: String::from(PARENT),
        checkout: fixture.checkout(),
        checkout_dataset: String::from("zpcachyos/nosnap/checkout"),
    };
    let prepared = prepare(
        &configuration,
        fixture.record().as_path(),
        &a_shared_mount(),
    )
    .expect("every check passed");
    assert_eq!(prepared.boot, boot);
    assert_eq!(prepared.checkout_state, ReadyState::Ready);
    assert_eq!(prepared.standing, ProbeStanding::Passed);
    let absent: SweepConfiguration = SweepConfiguration {
        parent_dataset: String::from(PARENT),
        checkout: fixture.path.join("nowhere"),
        checkout_dataset: String::from("zpcachyos/nosnap/checkout"),
    };
    let refused = prepare(&absent, fixture.record().as_path(), &a_shared_mount())
        .expect("the record passes, so the checkout is what the admission refuses");
    assert_eq!(refused.checkout_state, ReadyState::NotReady);
    let facts: BootFacts = BootFacts {
        boot: String::from("boot"),
        pool_name: String::from("zpcachyos"),
        pool_state: ReadyState::Ready,
        checkout: PathBuf::from(CHECKOUT),
        checkout_state: ReadyState::NotReady,
        checkout_said: String::from(
            "the walk from the checkout did not reach its worktrees folder",
        ),
    };
    let admission: ProbeRefusal = facts
        .admit()
        .expect_err("a checkout that is not ready admits nothing");
    assert!(
        matches!(admission, ProbeRefusal::CheckoutNotReady { .. }),
        "{admission:?}"
    );
    let shared: ProbeRefusal = ProbeRefusal::CheckoutNotReady {
        checkout: facts.checkout.clone(),
        state: ReadyState::Unknown,
        said: String::from(
            "The checkout must be a whole shared ZFS mount. Check the startup service.",
        ),
    };
    let explanation = shared.message();
    assert!(explanation.contains("Check the startup service. Nothing was enumerated"));
    assert!(!explanation.contains("load the pool's key"));
    assert!(!explanation.contains("zfs-root start-probe"));
    let unknown: BootFacts = BootFacts {
        checkout_state: ReadyState::Ready,
        pool_state: ReadyState::Unknown,
        ..facts
    };
    assert!(
        matches!(unknown.admit(), Err(ProbeRefusal::PoolNotReady { .. })),
        "an unknown pool admits nothing"
    );
}

/// What:
///  A private checkout's own refusal reaches the person who reads the admission,
///  instead of a sentence about a walk that did reach the folder.
/// Why:
///  The checkout's check builds the words that say why it is not ready,
///  and a person who reads "the walk did not reach its worktrees folder" about
///  a private mount looks at the wrong thing.
#[test]
fn a_private_checkout_is_refused_with_its_own_reason() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let fixture: Fixture =
        Fixture::new("shared-reason").with_checkout(Some(passed_record(boot.as_str()).as_str()));
    let configuration: SweepConfiguration = SweepConfiguration {
        parent_dataset: String::from(PARENT),
        checkout: fixture.checkout(),
        checkout_dataset: String::from("zpcachyos/nosnap/checkout"),
    };
    let private: ScriptedMounts = ScriptedMounts {
        answer: Ok(CheckoutMount {
            source: String::from("zpcachyos/ROOT/cos/home/monochromatic-git-checkout"),
            filesystem_type: String::from("zfs"),
            mount_point: fixture.checkout(),
            shared: None,
        }),
    };
    let prepared = prepare(&configuration, fixture.record().as_path(), &private)
        .expect("the record passes, so the checkout is what the admission refuses");
    assert_eq!(prepared.checkout_state, ReadyState::NotReady);
    assert!(
        prepared.checkout_said.contains("private"),
        "the prepared facts keep the checkout's own words: {}",
        prepared.checkout_said
    );
    let answering: OneDataset = OneDataset {
        held: Some(String::from(PARENT)),
        refusal: String::from("no such pool"),
        errno: Some(libc::ENOENT),
    };
    let refusal: ProbeRefusal =
        complete(prepared, &answering, PARENT).expect_err("a private checkout admits nothing");
    assert!(
        matches!(refusal, ProbeRefusal::CheckoutNotReady { .. }),
        "{refusal:?}"
    );
    let said: String = refusal.message();
    assert!(
        said.contains("private"),
        "the refusal names the state a person must clear: {said}"
    );
    assert!(
        said.contains("mount --make-shared"),
        "tell the operator which command makes the mount shared: {said}"
    );
    assert!(!said.contains("load the pool's key"), "{said}");
    assert!(
        !said.contains("did not reach its worktrees folder"),
        "the refusal does not name a walk that did reach the folder: {said}"
    );
}

/// What:
///  A record that names the live boot and a module other than the running one
///  is stale when it is read through the read the sweep makes.
/// Why:
///  The fingerprint helper's own control never reaches `read_probe_standing`,
///  so a read that stopped calling it would still pass every other control.
#[test]
fn a_record_of_another_module_is_stale_through_the_read_the_sweep_makes() {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let live: ProbeFingerprint = running();
    let record: String = passed_record(boot.as_str());
    let running_module: String = format!(
        "module {}",
        live.module_version.as_deref().unwrap_or(ABSENT)
    );
    let wrong: String = record.replacen(
        running_module.as_str(),
        "module 0.0.0-not-the-running-module",
        1,
    );
    assert_ne!(wrong, record, "the control changed the module line");
    let fixture: Fixture = Fixture::new("stale-module").with_checkout(Some(wrong.as_str()));
    let refusal: ProbeRefusal =
        read_probe_standing(fixture.record().as_path()).expect_err("another module is stale");
    assert!(
        matches!(
            &refusal,
            ProbeRefusal::Stale {
                line: "module",
                ..
            }
        ),
        "{refusal:?}"
    );
    assert!(
        refusal.message().contains("0.0.0-not-the-running-module"),
        "the refusal names the record's module: {}",
        refusal.message()
    );
}

/// What:
///  A record whose kernel,
///  module,
///  source version or build ID differs from the running one is stale,
///  and a file that is no `v1` `probe-result` is refused as such.
/// Why:
///  The SPEC's rule is that a record whose fingerprint differs from the running kernel,
///  module or boot is stale,
///  and comparing the boot and the verdict alone would accept a record written
///  before a module reload within one boot.
#[test]
fn a_record_of_another_kernel_or_module_is_stale() {
    let path: &Path = Path::new("/fixture/probe-record");
    let live: ProbeFingerprint = running();
    let record: String = passed_record(live.boot_id.as_str());
    probe_fingerprint_standing(record.as_str(), &live, path)
        .expect("the record pins the running machine");

    let another_kernel: ProbeFingerprint = ProbeFingerprint {
        kernel_release: format!("{}-other", live.kernel_release),
        ..live.clone()
    };
    let stale: ProbeRefusal = probe_fingerprint_standing(record.as_str(), &another_kernel, path)
        .expect_err("another kernel is stale");
    assert!(
        matches!(
            &stale,
            ProbeRefusal::Stale {
                line: "kernel",
                ..
            }
        ),
        "{stale:?}"
    );
    assert!(
        stale.message().contains(&another_kernel.kernel_release),
        "the refusal names the record's kernel: {}",
        stale.message()
    );

    let another_module: ProbeFingerprint = ProbeFingerprint {
        // This control once used the actual loaded version as its
        // alternative. Derive each difference from the live fingerprint.
        module_version: Some(format!(
            "{}-other",
            live.module_version.as_deref().unwrap_or_default()
        )),
        ..live.clone()
    };
    let module_stale: ProbeRefusal =
        probe_fingerprint_standing(record.as_str(), &another_module, path)
            .expect_err("another module is stale");
    assert!(
        matches!(
            &module_stale,
            ProbeRefusal::Stale {
                line: "module",
                ..
            }
        ),
        "{module_stale:?}"
    );

    let another_srcversion: ProbeFingerprint = ProbeFingerprint {
        module_srcversion: Some(format!(
            "{}F",
            live.module_srcversion.as_deref().unwrap_or_default()
        )),
        ..live.clone()
    };
    let srcversion_stale: ProbeRefusal =
        probe_fingerprint_standing(record.as_str(), &another_srcversion, path)
            .expect_err("another srcversion is stale");
    assert!(
        matches!(
            &srcversion_stale,
            ProbeRefusal::Stale {
                line: "srcversion",
                ..
            }
        ),
        "{srcversion_stale:?}"
    );

    let another_build: ProbeFingerprint = ProbeFingerprint {
        module_build_id: Some(format!(
            "{}ff",
            live.module_build_id.as_deref().unwrap_or_default()
        )),
        ..live.clone()
    };
    let build_stale: ProbeRefusal =
        probe_fingerprint_standing(record.as_str(), &another_build, path)
            .expect_err("another build is stale");
    assert!(
        matches!(
            &build_stale,
            ProbeRefusal::Stale {
                line: "build-id",
                ..
            }
        ),
        "{build_stale:?}"
    );

    let wrong_kind: String = record.replacen(
        "kind probe-result",
        "kind git-worktree-clone-mount-probe",
        1,
    );
    let refused: ProbeRefusal = probe_fingerprint_standing(wrong_kind.as_str(), &live, path)
        .expect_err("another kind is no record this route reads");
    assert!(
        matches!(refused, ProbeRefusal::NotARecord { .. }),
        "{refused:?}"
    );
    let no_version: String = record.replacen("v1\n", "", 1);
    assert!(
        matches!(
            probe_fingerprint_standing(no_version.as_str(), &live, path),
            Err(ProbeRefusal::NotARecord { .. })
        ),
        "a record without v1 is refused"
    );
}

/// What:
///  A checkout whose own mount is private is not ready,
///  and a mount that cannot be read is unknown,
///  which admits nothing.
/// Why:
///  An unmount at the slot reaches the copies other namespaces hold only when the checkout is shared,
///  so this route requires a shared immediate parent.
#[test]
fn a_private_checkout_is_not_ready() {
    let fixture: Fixture = Fixture::new("private-checkout").with_checkout(None);
    let (state, said): (ReadyState, String) =
        checkout_state(fixture.checkout().as_path(), &a_private_mount());
    assert_eq!(state, ReadyState::NotReady, "{said}");
    assert!(
        said.contains("private"),
        "the refusal names the propagation state: {said}"
    );
    assert!(
        said.contains("mount --make-shared"),
        "the refusal prints the command: {said}"
    );
    let unreadable: ScriptedMounts = ScriptedMounts {
        answer: Err(CheckoutMountRefusal::Unreadable {
            checkout: fixture.checkout(),
            reason: String::from("the table did not read"),
        }),
    };
    let (unknown, why): (ReadyState, String) =
        checkout_state(fixture.checkout().as_path(), &unreadable);
    assert_eq!(unknown, ReadyState::Unknown, "{why}");
    assert!(
        why.contains("the table did not read"),
        "the refusal keeps the read's words: {why}"
    );
}

/// The device number a control's facts name.
const THE_DEVICE: u64 = 1;

/// The inode number a control's facts name.
const THE_INODE: u64 = 2;

/// The mode of a directory no account but its owner may write.
const A_DIRECTORYS_MODE: u32 = 0o040755;

/// One scripted read of the covered entry,
/// which answers the facts it was handed.
struct OneCoveredEntry {
    /// What the read answers.
    answer: Result<CoveredEntryFacts, EntryReadRefusal>,
}

impl EntryReader for OneCoveredEntry {
    fn read(
        &self,
        _checkout: &Path,
    ) -> Result<CoveredEntryFacts, EntryReadRefusal> {
        return self.answer.clone();
    }
}

/// What:
///  The facts a fixture checkout's entry has when the read saw the underlay:
///  a directory on its holder's device,
///  owned by the account that holder belongs to,
///  with the flag as the argument says and the attribute reported.
/// Why:
///  The owner the check requires comes from the folder holding the checkout,
///  so a control that wrote its own account would prove a comparison the release never makes.
fn the_entry_facts(
    checkout: &Path,
    immutable: bool,
) -> CoveredEntryFacts {
    let owner: u32 = the_required_owner(checkout)
        .expect("the folder holding the fixture checkout reads its account");
    return CoveredEntryFacts {
        device: THE_DEVICE,
        inode: THE_INODE,
        owner,
        mode: A_DIRECTORYS_MODE,
        directory: true,
        immutable,
        attributes_reported: true,
        same_device_as_parent: true,
    };
}

/// Every path under one folder,
/// relative to it,
/// sorted,
/// so a control can say a refused run wrote nothing.
fn every_path_under(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        let listing: std::fs::ReadDir =
            std::fs::read_dir(next.as_path()).expect("the fixture folder lists");
        for entry in listing {
            let path: PathBuf = entry.expect("the entry reads").path();
            if path.is_dir() {
                pending.push(path.clone());
            }
            found.push(
                path.strip_prefix(folder)
                    .expect("every path lies under the folder")
                    .to_path_buf(),
            );
        }
    }
    found.sort();
    return found;
}

/// One walked fixture checkout whose probe record passed for this boot.
fn a_prepared_boot(name: &str) -> (Fixture, SweepConfiguration, super::PreparedBoot) {
    let boot: String = boot_identifier().expect("this host's boot identifier reads");
    let fixture: Fixture =
        Fixture::new(name).with_checkout(Some(passed_record(boot.as_str()).as_str()));
    let configuration: SweepConfiguration = SweepConfiguration {
        parent_dataset: String::from(PARENT),
        checkout: fixture.checkout(),
        checkout_dataset: String::from("zpcachyos/nosnap/checkout"),
    };
    let prepared: super::PreparedBoot = prepare(
        &configuration,
        fixture.record().as_path(),
        &a_shared_mount(),
    )
    .expect("every check before the device passed");
    return (fixture, configuration, prepared);
}

/// What:
///  A sweep whose covered entry is unprotected refuses before it enumerates a clone,
///  with the verdict's own sentence,
///  and writes nothing.
/// Why:
///  The design makes the flag a prerequisite of the automated attach,
///  so an attach under a checkout path the account may rename is the hazard the check exists for,
///  and a refused run that wrote a receipt would tell a later reader it acted.
#[test]
fn a_sweep_whose_covered_entry_is_unprotected_refuses_and_writes_nothing() {
    let (fixture, _configuration, prepared) = a_prepared_boot("covered-entry-clear");
    let facts: CoveredEntryFacts = the_entry_facts(fixture.checkout().as_path(), false);
    let owner: u32 = facts.owner;
    let before: Vec<PathBuf> = every_path_under(fixture.path.as_path());
    let answering: OneDataset = OneDataset {
        held: Some(String::from(PARENT)),
        refusal: String::from("no such pool"),
        errno: Some(libc::ENOENT),
    };
    let entry: OneCoveredEntry = OneCoveredEntry {
        answer: Ok(facts.clone()),
    };
    let refusal: ProbeRefusal = complete_with_entry(prepared, &answering, PARENT, &entry)
        .expect_err("a checkout path the account may rename admits no attach");
    assert!(
        refusal
            .message()
            .starts_with(verify(&facts, owner).message(&facts).as_str()),
        "the refusal begins with the verdict's sentence, word for word: {}",
        refusal.message()
    );
    assert!(
        refusal
            .message()
            .contains("does not carry the immutable attribute"),
        "the refusal names the clear flag: {}",
        refusal.message()
    );
    assert_eq!(
        every_path_under(fixture.path.as_path()),
        before,
        "a refused run wrote nothing at all"
    );
}

/// What:
///  A sweep whose covered entry is protected goes on with the facts it read,
///  so the attach that follows is unchanged.
/// Why:
///  The check must admit every attach the route served before it existed,
///  and a check that refused a protected entry would stop the whole route.
#[test]
fn a_sweep_whose_covered_entry_is_protected_goes_on_with_the_facts_it_read() {
    let (fixture, _configuration, prepared) = a_prepared_boot("covered-entry-protected");
    let answering: OneDataset = OneDataset {
        held: Some(String::from(PARENT)),
        refusal: String::from("no such pool"),
        errno: Some(libc::ENOENT),
    };
    let entry: OneCoveredEntry = OneCoveredEntry {
        answer: Ok(the_entry_facts(fixture.checkout().as_path(), true)),
    };
    let facts: BootFacts = complete_with_entry(prepared, &answering, PARENT, &entry)
        .expect("a protected entry admits the attach");
    assert_eq!(facts.pool_state, ReadyState::Ready);
    assert_eq!(facts.checkout_state, ReadyState::Ready);
    assert_eq!(facts.checkout, fixture.checkout());
}

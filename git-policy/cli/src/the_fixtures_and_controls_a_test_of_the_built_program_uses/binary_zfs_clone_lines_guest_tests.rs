//! What:
//!  Plan step 18's removal-side `doctor` lines against a real file-backed pool,
//!  in a throwaway guest:
//!  the healthy clone passes every line,
//!  the managed Git lock's line in its verified,
//!  lost and person-written states,
//!  and each broken fact moves the line that judges it.
//! Why:
//!  The lines read `/dev/zfs`,
//!  a real pool's property replies,
//!  the staging folder's live mounts and the all-namespace scan,
//!  so no host control may show them
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 18,
//!  "VM measurements";
//!  `package/git-policy/cli/e2e/doctor-zfs-route-guest.ts`).
//!  The arm builds the removal side's own fixture:
//!  one pool,
//!  a checkout with its origin snapshot,
//!  a clone with its own snapshot,
//!  a Git registration,
//!  and the binding record an add would have left
//!  (`removal_live_fixtures_tests.rs`,
//!  which steps 14 to 16's arms share).
//!  It prints `SKIPPED` where its own variable names no guest,
//!  so a host run reaches no pool and no mount.
//!  Every claim is a marker line the driver requires,
//!  so a section that silently stopped running fails the run instead of printing less.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = LivePoolFixture.fromEnvironment('doctor', variables);
//! fixture.build(['worktree-own']); expect(cloneFacts(fixture).every(pass)).toBe(true);
//! ```

use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::blocked_removal_checks::{
    BlockedRemovalFacts,
    check_blocked_removal,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_origin_checks::{
    CloneOriginFacts,
    RecordedOrigin,
    check_clone_origin,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_retention_checks::{
    AccountingFacts,
    CloneRetentionFacts,
    LOGICAL_REFERENCED_PROPERTY,
    REFERENCED_PROPERTY,
    USED_PROPERTY,
    WRITTEN_PROPERTY,
    check_clone_retention,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_snapshot_checks::{
    CloneSnapshotFacts,
    check_clone_snapshots,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_state_checks::{
    CloneStateFacts,
    check_clone_state,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::holder_checks::{
    HolderFacts,
    NamespaceHold,
    check_holders,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::managed_lock_checks::{
    ManagedLockFacts,
    check_managed_lock,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::registration_checks::{
    RegistrationFacts,
    check_registration,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::removal_plan_checks::{
    PlanFileReading,
    RemovalPlanFacts,
    check_removal_plan,
    recorded_outcomes,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::{
    StagingBind,
    staging_binds,
};
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
use git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::{
    Reading,
    reading_of,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_words::LOCK_WORDS_MAXIMUM_BYTES;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    Classification,
    DatasetGuidReads,
    InstallAnswer,
    classify_the_managed_lock,
    lock_file_path,
    read_the_recorded_facts,
    write_the_lost_lock,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::value_of;
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ReadFailure;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DESIRED_STATE_PROPERTY,
    MountOperation,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanFacts,
};
use crate::removal_live_fixtures::{
    LivePoolFixture,
    PoolVariables,
    SLOT,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    whole_inventory,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    GatedCloneIntentReads,
    SlotReadingSources,
    read_slot,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    IntentFacts,
    SlotReadings,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::{
    OriginMark,
    origin_mark,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    ZfsDevice,
};
use std::path::{
    Path,
    PathBuf,
};

/// The variable naming this arm's guest.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_GUEST";

/// The variable naming this arm's pool.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_POOL";

/// The variable naming this guest's OpenZFS prefix.
const PREFIX_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_PREFIX";

/// The variable naming the folder this arm's fixture lives under.
const ROOT_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_ROOT";

/// The folder the fixture lives in when the driver names none.
const DEFAULT_ROOT: &str = "/var/lib/zfs-doctor-removal-fixture";

/// The pool this arm builds when the driver names none.
const DEFAULT_POOL: &str = "zfsdoctorremoval";

/// The one intent nonce this arm writes.
const NONCE: &str = "0123456789abcdef0123456789abcdef";

//region The arm's own fixture

/// What:
///  The variables this arm's guest and pool are named by.
/// Why:
///  Two guest arms run in one crate run,
///  so each arm names its own pool and no arm destroys another's objects.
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
///  The fixture one arm runs against,
///  built and given the add's records.
/// Why:
///  A record that names a clone the pool does not hold would make every line unknown,
///  so the fixture's own identities are read from the live objects.
fn fixture() -> Option<(LivePoolFixture, PathBuf)> {
    let built: LivePoolFixture =
        LivePoolFixture::from_environment("the doctor removal lines", &variables())?;
    println!("CLONE-LINES guest={} pool={}", built.guest, built.pool);
    built.build(&[OWN_SNAPSHOT]);
    let recorded = built.recorded();
    built.write_the_adds_records(&recorded);
    let cache: PathBuf = built.root.join("cache");
    std::fs::create_dir_all(cache.as_path()).expect("the cache");
    return Some((built, cache));
}

/// The own snapshot the fixture's clone holds.
const OWN_SNAPSHOT: &str = "worktree-own";

/// The staging folder's name for the fixture's clone.
fn staging_folder(
    cache: &Path,
    guid: DatasetGuid,
) -> PathBuf {
    return cache
        .join(git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid));
}

/// What:
///  The pool the managed lock's proof asks for one dataset's GUID.
/// Why:
///  A mount of the record's clone over the slot proves the registration through
///  that clone's GUID,
///  and the read is the add route's own through the device;
///  this arm's slot is unmounted,
///  so the proof compares the slot folder's identity and never asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheGuestsPool implements DatasetGuidReads { guidOf(dataset) { return device().identityOf(dataset).guid; } }
/// ```
struct TheGuestsPool;

impl DatasetGuidReads for TheGuestsPool {
    fn guid_of(
        &self,
        dataset: &str,
    ) -> Result<DatasetGuid, String> {
        let device: ZfsDevice = ZfsDevice::open().map_err(|error| return error.to_string())?;
        let held: DatasetIdentity = device
            .objset_stats(dataset)
            .map_err(|error| return error.to_string())?;
        return DatasetGuid::parse(held.stats.dds_guid.to_string().as_str())
            .map_err(|refusal| return format!("{refusal:?}"));
    }
}

//endregion

//region The facts one clone's lines read

/// One mount table's rows,
/// parsed by the repository's own reader.
fn mount_rows() -> Vec<git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts>{
    let bytes: Vec<u8> = std::fs::read("/proc/self/mountinfo").expect("the mount table");
    return git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table(bytes.as_slice());
}

/// One dataset's or snapshot's accounting fields,
/// from its own object-stats reply.
fn accounting(
    device: &ZfsDevice,
    object: &str,
) -> AccountingFacts {
    let held: DatasetIdentity = device
        .objset_stats(object)
        .unwrap_or_else(|error| panic!("{object}'s accounting: {error}"));
    return AccountingFacts {
        object: String::from(object),
        used: value_of(&held.properties, USED_PROPERTY),
        referenced: value_of(&held.properties, REFERENCED_PROPERTY),
        logical_referenced: value_of(&held.properties, LOGICAL_REFERENCED_PROPERTY),
        written: value_of(&held.properties, WRITTEN_PROPERTY),
    };
}

/// What one slot's readings are,
/// from the machine.
fn readings_of(
    common: &Path,
    slot_path: &Path,
) -> SlotReadings {
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let intents: GatedCloneIntentReads<'_> = GatedCloneIntentReads::new(&LiveGate);
    return read_slot(
        common,
        SLOT,
        slot_path,
        &SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        },
    );
}

/// The record one slot's readings hold,
/// or the panic that says the fixture's record did not read.
fn record_of(
    readings: &SlotReadings
) -> &git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord{
    return match &readings.binding {
        BindingReading::Record(record) => record,
        other => panic!("the fixture's binding record must read, and it answered {other:?}"),
    };
}

/// One slot's registration facts,
/// with the registration's own `gitdir` read.
fn registration_of(
    readings: &SlotReadings,
    slot_path: &Path,
) -> RegistrationFacts {
    let recorded: Option<PathBuf> = record_of(readings).registration_path();
    let at_the_path: PathState = match &recorded {
        None => PathState::Absent,
        Some(path) => path_state(path.as_path()),
    };
    // Git writes an absolute back-link, and a person's hand-written one may be relative to the registration, so the
    // relative spelling is resolved here, once, rather than judged as damage by the check.
    let gitdir: Option<PathBuf> = recorded.as_ref().and_then(|path| {
        let text: String = std::fs::read_to_string(path.join("gitdir")).ok()?;
        let named: PathBuf = PathBuf::from(text.trim());
        return Some(if named.is_absolute() {
            named
        } else {
            path.join(named)
        });
    });
    return RegistrationFacts {
        slot: String::from(SLOT),
        recorded,
        at_the_path,
        gitdir,
        slot_git: slot_path.join(".git"),
        slot_git_state: path_state(slot_path.join(".git").as_path()),
    };
}

/// One path's state,
/// in the words the checks print.
fn path_state(path: &Path) -> PathState {
    return match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => PathState::Absent,
        Err(error) => PathState::Unreadable {
            why: error.to_string(),
        },
        Ok(metadata) if metadata.is_dir() => PathState::Directory {
            owner: owner_of(&metadata),
            mode: mode_of(&metadata),
        },
        Ok(metadata) if metadata.is_file() => PathState::File {
            owner: owner_of(&metadata),
            mode: mode_of(&metadata),
        },
        Ok(_) => PathState::WrongKind {
            found: String::from("a link or a device node"),
        },
    };
}

/// A file's owner.
fn owner_of(metadata: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt as _;
    return metadata.uid();
}

/// A file's permission bits.
fn mode_of(metadata: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt as _;
    return metadata.mode() & 0o7777;
}

/// What stands at the plan's file name for one clone.
fn plan_of(
    common: &Path,
    readings: &SlotReadings,
) -> RemovalPlanFacts {
    let clone: String = record_of(readings).clone_dataset.clone();
    let Some(found) = record_of(readings).clone_guid else {
        return RemovalPlanFacts {
            clone,
            reading: PlanFileReading::NoPlan,
        };
    };
    let path: PathBuf =
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(common)
            .join(found.file_name());
    return RemovalPlanFacts {
        clone,
        reading: match read_an_existing_plan(common, found) {
            Ok(None) => PlanFileReading::NoPlan,
            Ok(Some(plan)) => PlanFileReading::Standing {
                path,
                plan: Box::new(plan),
            },
            Err(refusal) => PlanFileReading::Unreadable {
                path,
                reason: format!("{refusal:?}"),
            },
        },
    };
}

/// The clone's own snapshots beside the plan's states.
fn snapshots_of(
    clone: &str,
    clone_createtxg: u64,
    plan: &RemovalPlanFacts,
) -> CloneSnapshotFacts {
    let reads: LiveRemovalReads = LiveRemovalReads::open().expect("the guest has /dev/zfs");
    let device: ZfsDevice = ZfsDevice::open().expect("the device opens in the guest");
    let guid: DatasetGuid = DatasetGuid::parse(
        device
            .objset_stats(clone)
            .expect("the clone answers")
            .stats
            .dds_guid
            .to_string()
            .as_str(),
    )
    .expect("the GUID is canonical");
    let live: Reading<
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveInventory,
    > = reading_of(whole_inventory(&reads, clone, guid).map_err(|said| {
        return ReadFailure {
            said,
            errno: None,
        };
    }));
    let recorded_states = match &plan.reading {
        PlanFileReading::Standing {
            plan: standing,
            ..
        } => recorded_outcomes(standing),
        PlanFileReading::NoPlan
        | PlanFileReading::Unreadable {
            ..
        } => Vec::new(),
    };
    let plan_stands: bool = matches!(plan.reading, PlanFileReading::Standing { .. });
    return CloneSnapshotFacts {
        clone: String::from(clone),
        clone_createtxg,
        live,
        plan_stands,
        recorded: recorded_states,
    };
}

/// The origin the record names and the mark its snapshot carries.
fn origin_of(readings: &SlotReadings) -> CloneOriginFacts {
    let record = record_of(readings);
    let Some(dataset) = record.origin_dataset.clone() else {
        return CloneOriginFacts {
            clone: record.clone_dataset.clone(),
            recorded: None,
            live: None,
        };
    };
    let snapshot: String = record.origin_snapshot.clone();
    let reader: git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader =
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader::open()
            .expect("the device opens in the guest");
    let mark: OriginMark = origin_mark(&reader, snapshot.as_str());
    return CloneOriginFacts {
        clone: record.clone_dataset.clone(),
        recorded: Some(RecordedOrigin {
            dataset,
            snapshot,
        }),
        live: Some(Reading::Read(mark)),
    };
}

/// What one clone and its snapshots retain.
fn retention_of(
    clone: &str,
    readings: &SlotReadings,
    snapshots: &CloneSnapshotFacts,
) -> CloneRetentionFacts {
    let device: ZfsDevice = ZfsDevice::open().expect("the device opens in the guest");
    let dataset: Reading<AccountingFacts> = reading_of(Ok(accounting(&device, clone)));
    let mut own: Vec<AccountingFacts> = Vec::new();
    let mut inherited: Vec<String> = Vec::new();
    if let Reading::Read(inventory) = &snapshots.live {
        for object in inventory.snapshots() {
            if object.createtxg > snapshots.clone_createtxg {
                own.push(accounting(&device, object.full_name().as_str()));
            } else {
                inherited.push(object.full_name());
            }
        }
    }
    return CloneRetentionFacts {
        clone: String::from(clone),
        dataset,
        snapshots: own,
        inherited,
        origin_snapshot: Some(record_of(readings).origin_snapshot.clone()),
    };
}

/// The namespaces that hold one clone,
/// from step 9's all-namespace scan,
/// the reader's own namespace included.
fn holders_of(clone: &str) -> HolderFacts {
    let device: ZfsDevice = ZfsDevice::open().expect("the device opens in the guest");
    let guid: DatasetGuid = DatasetGuid::parse(
        device
            .objset_stats(clone)
            .expect("the clone answers")
            .stats
            .dds_guid
            .to_string()
            .as_str(),
    )
    .expect("the GUID is canonical");
    let nonce: RequestNonce = RequestNonce::parse(NONCE).expect("the arm's nonce");
    let own_namespace: Option<String> =
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::namespace_target(Path::new("/proc/self/ns/mnt"));
    let scan =
        git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::scan_holders(&git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::HolderScanRequest {
            proc_root: Path::new("/proc"),
            source: clone,
            own_namespace: own_namespace.as_deref(),
            readers_root: git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::RootIdentity::of(Path::new("/proc/self/root")),
            dataset: guid,
            nonce: &nonce,
            time: now_with_offset(),
        });
    let mut holders: Vec<NamespaceHold> = Vec::new();
    for holder in &scan.holders {
        let pid: u32 = holder
            .task
            .file_name()
            .and_then(|name| return name.to_str())
            .and_then(|text| return text.parse().ok())
            .unwrap_or(0);
        let process_words: String = format!("process {pid}");
        for mount in &holder.mounts {
            holders.push(NamespaceHold {
                namespace: String::from(holder.namespace()),
                representative_pid: pid,
                source: String::from(clone),
                mount_point: mount.mount_point.clone(),
                process_words: process_words.clone(),
            });
        }
    }
    // The reader's own mounts are holders of a clone too: a removal blocked by
    // the caller's own mount is the state the caller must see, and the scan
    // keeps that table apart because a local unmount is the first thing it asks.
    if !scan.own_mounts.is_empty() {
        let own_pid: u32 = std::process::id();
        let own_process_words: String = format!("process {own_pid}");
        for mount in &scan.own_mounts {
            holders.push(NamespaceHold {
                namespace: own_namespace
                    .clone()
                    .unwrap_or_else(|| return String::from("mnt:[self]")),
                representative_pid: own_pid,
                source: String::from(clone),
                mount_point: mount.mount_point.clone(),
                process_words: own_process_words.clone(),
            });
        }
    }
    let incomplete: Vec<String> = scan
        .incomplete
        .iter()
        .map(|read| return format!("{read:?}"))
        .collect();
    return HolderFacts {
        clone: String::from(clone),
        holders,
        incomplete,
    };
}

/// The blocked-removal state,
/// with the scan's holders and whether one of them is the caller's own task.
fn blocked_of(
    readings: &SlotReadings,
    plan: &RemovalPlanFacts,
    holders: HolderFacts,
) -> BlockedRemovalFacts {
    let recorded_states = match &plan.reading {
        PlanFileReading::Standing {
            plan: standing,
            ..
        } => recorded_outcomes(standing),
        PlanFileReading::NoPlan
        | PlanFileReading::Unreadable {
            ..
        } => Vec::new(),
    };
    let intent: Option<String> = match &readings.intent {
        IntentFacts::Unmounting {
            nonce,
        } => Some(nonce.clone()),
        _ => None,
    };
    let own_pid: u32 = std::process::id();
    let mine: Vec<u32> = holders
        .holders
        .iter()
        .filter(|holder| return holder.representative_pid == own_pid)
        .map(|holder| return holder.representative_pid)
        .collect();
    let plan_stands: bool = matches!(plan.reading, PlanFileReading::Standing { .. });
    return BlockedRemovalFacts {
        slot: String::from(SLOT),
        clone: record_of(readings).clone_dataset.clone(),
        intent,
        plan_stands,
        recorded: recorded_states,
        holders,
        in_the_callers_session: mine,
        the_forced_arm_is_measured: false,
    };
}

/// The add's own nonce,
/// as the fixture's record holds it.
fn the_adds_nonce(common: &Path) -> RequestNonce {
    return match read_the_recorded_facts(common, SLOT) {
        Ok(facts) => facts.nonce,
        Err(refusal) => panic!("the fixture's record must read, and it answered {refusal:?}"),
    };
}

/// One slot's managed-lock facts,
/// read from the machine.
fn lock_of(
    common: &Path,
    slot_path: &Path,
) -> ManagedLockFacts {
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let classification: Classification =
        classify_the_managed_lock(common, SLOT, slot_path, &mounts, &TheGuestsPool);
    return ManagedLockFacts {
        slot: String::from(SLOT),
        classification,
    };
}

/// One clone's whole group of facts,
/// read from the machine.
fn clone_facts(
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    let readings: SlotReadings = readings_of(common, slot_path);
    let clone: String = record_of(&readings).clone_dataset.clone();
    let clone_createtxg: u64 = record_of(&readings).clone_createtxg.unwrap_or(0);
    let plan: RemovalPlanFacts = plan_of(common, &readings);
    let snapshots: CloneSnapshotFacts = snapshots_of(clone.as_str(), clone_createtxg, &plan);
    let holders: HolderFacts = holders_of(clone.as_str());
    let state: CloneStateFacts = CloneStateFacts {
        readings: readings.clone(),
        staging_binds: staging_rows(cache),
    };
    return git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts {
        state,
        registration: registration_of(&readings, slot_path),
        lock: lock_of(common, slot_path),
        plan: plan.clone(),
        origin: origin_of(&readings),
        retention: retention_of(clone.as_str(), &readings, &snapshots),
        blocked: blocked_of(&readings, &plan, holders.clone()),
        snapshots,
        holders,
    };
}

/// Every live mount under the cache whose name a removal derived.
fn staging_rows(cache: &Path) -> Vec<StagingBind> {
    return staging_binds(mount_rows().as_slice(), cache);
}

/// One line passed,
/// or the panic that prints what it answered instead.
fn passed(
    outcome: &CheckOutcome,
    what: &str,
) {
    assert!(
        matches!(outcome, CheckOutcome::Pass { .. }),
        "{what} passes: {outcome:?}"
    );
}

//endregion

//region The arm

/// The healthy clone passes every line,
/// and each broken fact moves the one that judges it.
#[test]
fn zfs_doctor_removal_lines_guest() {
    let Some((built, cache)) = fixture() else {
        return;
    };
    let common: PathBuf = built.common();
    let slot_path: PathBuf = built.slot_path();
    let clone: String = built.clone();
    write_a_complete_registration(&slot_path, &built.registration());
    writes_the_adds_lock(&built);
    let healthy: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts =
        clone_facts(common.as_path(), slot_path.as_path(), cache.as_path());
    assert_passes(&healthy);
    println!("DOCTOR-GUEST-REMOVAL healthy-lines-pass");
    let unlocked: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = loses_the_lock(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_the_lost_lock(&unlocked);
    println!("DOCTOR-GUEST-REMOVAL lost-lock-is-a-finding");
    let restored: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = writes_the_lock_again(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_the_written_lock(&restored, &built);
    println!("DOCTOR-GUEST-REMOVAL written-lock-passes-and-the-line-wrote-nothing");
    let foreign: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = a_person_locks_the_slot(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_the_foreign_lock(&foreign);
    println!("DOCTOR-GUEST-REMOVAL foreign-lock-is-a-finding");
    let interrupt: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = publishes_a_plan(&built, &cache);
    assert_interrupted(&interrupt);
    println!("DOCTOR-GUEST-REMOVAL interrupt-state-is-a-finding");
    let held: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = mounts_the_clone(&built, &cache, &slot_path);
    assert_held(&held);
    println!("DOCTOR-GUEST-REMOVAL blocked-removal-names-the-holder");
    unstages(&built, &clone, cache.as_path());
    let lost: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = destroys_the_recorded_snapshot(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_lost(&lost);
    println!("DOCTOR-GUEST-REMOVAL lost-snapshot-is-a-finding");
    let marked: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = marks_the_origin(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_marked(&marked);
    println!("DOCTOR-GUEST-REMOVAL origin-mark-is-a-finding");
    let pruned: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts = prunes_the_registration(
        &built,
        common.as_path(),
        slot_path.as_path(),
        cache.as_path(),
    );
    assert_pruned(&pruned);
    println!("DOCTOR-GUEST-REMOVAL pruned-registration-is-a-finding");
    let retained: git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts =
        clone_facts(common.as_path(), slot_path.as_path(), cache.as_path());
    assert_retained(&retained);
    println!("DOCTOR-GUEST-REMOVAL retention-names-its-fields");
    built.teardown();
}

/// The healthy clone passes the seven lines,
/// the managed lock's line among them,
/// and the scan finds no holder.
fn assert_passes(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let state: CheckOutcome = check_clone_state(&facts.state);
    let CheckOutcome::Pass {
        detail,
    } = state
    else {
        panic!("the healthy clone's state line passes: {state:?}");
    };
    assert!(detail.contains("known unmounted clone"), "{detail}");
    passed(
        &check_registration(&facts.registration),
        "the registration line",
    );
    let lock: CheckOutcome = check_managed_lock(&facts.lock);
    let CheckOutcome::Pass {
        detail: lock_detail,
    } = lock
    else {
        panic!("the lock the add wrote passes: {lock:?}");
    };
    assert!(
        lock_detail.contains("holds the managed Git lock its add wrote"),
        "{lock_detail}"
    );
    passed(
        &check_removal_plan(&facts.plan),
        "the plan line with no plan",
    );
    passed(
        &check_clone_snapshots(&facts.snapshots),
        "the snapshot line",
    );
    let origin: CheckOutcome = check_clone_origin(&facts.origin);
    let CheckOutcome::Pass {
        detail: origin_detail,
    } = origin
    else {
        panic!("an unmarked origin passes: {origin:?}");
    };
    assert!(origin_detail.contains("reads 0"), "{origin_detail}");
    passed(
        &check_clone_retention(&facts.retention),
        "the retention line",
    );
    passed(
        &check_blocked_removal(&facts.blocked),
        "the blocked line with nothing pending",
    );
    passed(
        &check_holders(&facts.holders),
        "the holders line with nothing mounted",
    );
}

/// The lock the add wrote,
/// put at the registration the fixture's record names.
fn writes_the_adds_lock(built: &LivePoolFixture) {
    let answer: InstallAnswer = write_the_lost_lock(
        built.registration().as_path(),
        SLOT,
        &the_adds_nonce(built.common().as_path()),
    );
    match answer {
        InstallAnswer::Wrote {
            ..
        } => {}
        other => panic!("the fixture's slot holds no lock yet, and the write answered {other:?}"),
    }
}

/// The slot whose lock is gone,
/// which a person's `git worktree unlock` or a kill leaves.
fn loses_the_lock(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    std::fs::remove_file(lock_file_path(built.registration().as_path())).expect("the lock goes");
    return clone_facts(common, slot_path, cache);
}

/// The lost lock's line names the nonce and the command that writes it again,
/// and never passes.
fn assert_the_lost_lock(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_managed_lock(&facts.lock);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a lost lock is a finding: {answer:?}");
    };
    assert_eq!(field, "lock");
    assert!(
        detail.contains("holds no managed Git lock for add nonce"),
        "{detail}"
    );
    assert!(
        detail.contains("writes the lock again and prints one line saying it did"),
        "{detail}"
    );
}

/// The next command that holds the slot's claim writes the lost lock again.
fn writes_the_lock_again(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    writes_the_adds_lock(built);
    return clone_facts(common, slot_path, cache);
}

/// The line passes the installed lock and writes nothing at its name:
/// the file's bytes are the whole bound before the answer and after two of them.
fn assert_the_written_lock(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts,
    built: &LivePoolFixture,
) {
    let path: PathBuf = lock_file_path(built.registration().as_path());
    let before: Vec<u8> = std::fs::read(path.as_path()).expect("the installed lock reads");
    assert_eq!(
        before.len() as u64,
        LOCK_WORDS_MAXIMUM_BYTES,
        "the sentence and Git's newline are the whole bound"
    );
    let first: CheckOutcome = check_managed_lock(&facts.lock);
    let second: CheckOutcome = check_managed_lock(&facts.lock);
    assert!(
        matches!(first, CheckOutcome::Pass { .. }),
        "the installed lock passes: {first:?}"
    );
    assert_eq!(first, second, "one fact answers one line");
    let after: Vec<u8> = std::fs::read(path.as_path()).expect("the lock still reads");
    assert_eq!(before, after, "the line wrote nothing at the lock's name");
}

/// A person's words at the lock's name,
/// as `git worktree lock` without a reason writes them.
fn a_person_locks_the_slot(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    let path: PathBuf = lock_file_path(built.registration().as_path());
    std::fs::remove_file(path.as_path()).expect("the installed lock goes");
    std::fs::write(path.as_path(), b"initializing\n").expect("a person's lock is written");
    return clone_facts(common, slot_path, cache);
}

/// The line names the words it found and the command that unlocks the slot,
/// and says the wrapper will not release it.
fn assert_the_foreign_lock(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_managed_lock(&facts.lock);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a person's lock is a finding: {answer:?}");
    };
    assert_eq!(field, "lock");
    assert!(
        detail.contains("words its add did not write (initializing)"),
        "{detail}"
    );
    assert!(detail.contains("git worktree unlock"), "{detail}");
}

/// A published plan and a written `unmount` intent leave the slot a removal in flight,
/// which the state line names.
fn publishes_a_plan(
    built: &LivePoolFixture,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    let common: PathBuf = built.common();
    let slot_path: PathBuf = built.slot_path();
    let record = built.recorded();
    let reads: LiveRemovalReads = LiveRemovalReads::open().expect("the guest has /dev/zfs");
    let clone_guid: DatasetGuid = DatasetGuid::parse(
        built
            .identity(built.clone().as_str())
            .0
            .to_string()
            .as_str(),
    )
    .expect("the clone's GUID");
    let inventory =
        whole_inventory(&reads, built.clone().as_str(), clone_guid).expect("the clone's inventory");
    let own: Vec<git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::PlanSnapshot> =
        inventory.own_snapshots(record.clone_createtxg);
    assert!(
        !own.is_empty(),
        "the fixture gives the clone one snapshot of its own"
    );
    let facts = PlanFacts {
        run: RequestNonce::parse(NONCE).expect("the arm's nonce"),
        owner: String::from("1:linux:1"),
        started: now_with_offset(),
        clone_dataset: record.clone_dataset.clone(),
        clone_guid: record.clone_guid.clone(),
        clone_createtxg: record.clone_createtxg,
        origin_dataset: record.origin_dataset.clone(),
        origin_dataset_guid: record.origin_dataset_guid.clone(),
        origin_snapshot: record.origin_snapshot.clone(),
        origin_snapshot_guid: record.origin_snapshot_guid.clone(),
        origin_snapshot_createtxg: record.origin_snapshot_createtxg,
        registration_id: Vec::from(SLOT.as_bytes()),
        // The fixture records a placeholder registration identity, so the plan's admin is the live object's own identity:
        // the plan names the directory's device, inode and birth time, and proves nothing about the record from it.
        admin: git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
            &std::fs::File::open(built.registration()).expect("the registration opens"),
        )
        .expect("the registration's identity")
        .encode(),
        target: slot_path.clone(),
        unmount_nonce: RequestNonce::parse(NONCE).expect("the arm's nonce"),
        unmount_mount_id: None,
    };
    let folder: PlanFolder = PlanFolder::open_or_create(common.as_path()).expect("the plan folder");
    let published: PathBuf = folder
        .publish(&DestructionPlan::first_write(facts, own.as_slice()))
        .expect("the plan is published");
    assert!(published.exists(), "the plan's file stands");
    built.run(
        "zfs",
        &[
            "set",
            format!(
                "{DESIRED_STATE_PROPERTY}=v1:{NONCE}:{}",
                MountOperation::Unmount.word()
            )
            .as_str(),
            built.clone().as_str(),
        ],
    );
    return clone_facts(common.as_path(), slot_path.as_path(), cache);
}

/// The plan's line names the head and every name,
/// and the state line names the removal in flight.
fn assert_interrupted(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let state: CheckOutcome = check_clone_state(&facts.state);
    let CheckOutcome::Finding {
        field,
        detail,
    } = state
    else {
        panic!("a removal in flight is a state finding: {state:?}");
    };
    assert_eq!(field, "plan");
    assert!(detail.contains("removal in flight"), "{detail}");
    let plan: CheckOutcome = check_removal_plan(&facts.plan);
    let CheckOutcome::Finding {
        field: plan_field,
        detail: plan_detail,
    } = plan
    else {
        panic!("a standing plan is a finding: {plan:?}");
    };
    assert_eq!(plan_field, "plan");
    assert!(plan_detail.contains(OWN_SNAPSHOT), "{plan_detail}");
    assert!(plan_detail.contains("head=present"), "{plan_detail}");
    let blocked: CheckOutcome = check_blocked_removal(&facts.blocked);
    passed(&blocked, "the blocked line with no holder");
}

/// The clone mounted in this namespace is a holder,
/// and the blocked line names it and the caller's session it belongs to.
fn mounts_the_clone(
    built: &LivePoolFixture,
    cache: &Path,
    slot_path: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    let clone: String = built.clone();
    let guid: DatasetGuid =
        DatasetGuid::parse(built.identity(clone.as_str()).0.to_string().as_str())
            .expect("the clone's GUID");
    let folder: PathBuf = staging_folder(cache, guid);
    std::fs::create_dir_all(folder.as_path()).expect("the staging folder");
    // `-u` sets the property without mounting: changing a legacy dataset's mountpoint to a path otherwise mounts it at
    // that path during the same command, and the explicit mount below would then refuse the dataset as already mounted.
    built.run(
        "zfs",
        &[
            "set",
            "-u",
            format!("mountpoint={}", folder.display()).as_str(),
            clone.as_str(),
        ],
    );
    built.run("zfs", &["mount", clone.as_str()]);
    let _ = slot_path;
    return clone_facts(built.common().as_path(), built.slot_path().as_path(), cache);
}

/// The holder is named by its namespace and task,
/// the blocked line names the loss and the caller's own session,
/// and the state line names the staged clone.
fn assert_held(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let holders: CheckOutcome = check_holders(&facts.holders);
    let CheckOutcome::Finding {
        field,
        detail,
    } = holders
    else {
        panic!("a mount in this namespace is a holder: {holders:?}");
    };
    assert_eq!(field, "holder");
    assert!(
        detail.contains(std::process::id().to_string().as_str()),
        "{detail}"
    );
    let blocked: CheckOutcome = check_blocked_removal(&facts.blocked);
    let CheckOutcome::Finding {
        field: blocked_field,
        detail: blocked_detail,
    } = blocked
    else {
        panic!("a holder blocks the removal: {blocked:?}");
    };
    assert_eq!(blocked_field, "removal");
    assert!(
        blocked_detail.contains("cancels itself"),
        "{blocked_detail}"
    );
    assert!(
        blocked_detail.contains("leave the folder"),
        "{blocked_detail}"
    );
    assert!(
        !blocked_detail.contains("never ends the caller or its session"),
        "{blocked_detail}"
    );
    let state: CheckOutcome = check_clone_state(&facts.state);
    let CheckOutcome::Finding {
        field: state_field,
        detail: state_detail,
    } = state
    else {
        panic!("a staged clone is a state finding: {state:?}");
    };
    assert_eq!(state_field, "staging");
    assert!(state_detail.contains("staging folder"), "{state_detail}");
}

/// The clone goes back to its legacy mountpoint,
/// so the snapshot arms read a clone nothing holds.
fn unstages(
    built: &LivePoolFixture,
    clone: &str,
    cache: &Path,
) {
    built.run("zfs", &["unmount", clone]);
    built.run("zfs", &["set", "mountpoint=legacy", clone]);
    let guid: DatasetGuid =
        DatasetGuid::parse(built.identity(clone).0.to_string().as_str()).expect("the clone's GUID");
    let folder: PathBuf = staging_folder(cache, guid);
    if folder.exists() {
        std::fs::remove_dir_all(folder.as_path()).expect("the staging folder goes");
    }
}

/// A snapshot the plan recorded as `planned` that the pool lost is a finding.
fn destroys_the_recorded_snapshot(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    built.run(
        "zfs",
        &[
            "destroy",
            format!("{}@{OWN_SNAPSHOT}", built.clone()).as_str(),
        ],
    );
    return clone_facts(common, slot_path, cache);
}

/// The snapshot line names the lost name,
/// and its GUID.
fn assert_lost(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_clone_snapshots(&facts.snapshots);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a lost planned snapshot is a finding: {answer:?}");
    };
    assert_eq!(field, "snapshots");
    assert!(detail.contains(OWN_SNAPSHOT), "{detail}");
    assert!(detail.contains("lists no such snapshot"), "{detail}");
}

/// The origin snapshot marked for deferred destroy is a finding naming the mark.
fn marks_the_origin(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    built.run("zfs", &["destroy", "-d", built.origin().as_str()]);
    return clone_facts(common, slot_path, cache);
}

/// The mark reads on,
/// the two counts are named,
/// and the line says what a person can do.
fn assert_marked(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_clone_origin(&facts.origin);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a marked origin is a finding: {answer:?}");
    };
    assert_eq!(field, "defer_destroy");
    assert!(detail.contains("cannot be cleared"), "{detail}");
    assert!(detail.contains("clone(s)"), "{detail}");
    assert!(detail.contains("user hold(s)"), "{detail}");
}

/// A registration directory that is gone is a finding naming the prune.
fn prunes_the_registration(
    built: &LivePoolFixture,
    common: &Path,
    slot_path: &Path,
    cache: &Path,
) -> git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts{
    std::fs::remove_dir_all(built.registration().as_path()).expect("the registration goes");
    return clone_facts(common, slot_path, cache);
}

/// The registration line names the path and the prune,
/// and never passes.
fn assert_pruned(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_registration(&facts.registration);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a pruned registration is a finding: {answer:?}");
    };
    assert_eq!(field, "registration");
    assert!(detail.contains("prune"), "{detail}");
    assert!(detail.contains("cannot rebuild"), "{detail}");
}

/// The retention line prints the named fields the pool reports,
/// one object's own at a time.
fn assert_retained(
    facts: &git_policy_cli::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts
) {
    let answer: CheckOutcome = check_clone_retention(&facts.retention);
    let CheckOutcome::Pass {
        detail,
    } = answer
    else {
        panic!("retention is a report: {answer:?}");
    };
    for field in [
        USED_PROPERTY,
        REFERENCED_PROPERTY,
        LOGICAL_REFERENCED_PROPERTY,
    ] {
        assert!(
            detail.contains(&format!("`{field}`")),
            "{field} is missing from {detail}"
        );
    }
    assert!(detail.contains("sums none of them"), "{detail}");
}

/// A complete registration on the fixture's slot:
/// the registration's `gitdir` names the slot's `.git`,
/// and the slot's `.git` names the registration,
/// as Git writes the pair.
fn write_a_complete_registration(
    slot_path: &Path,
    registration: &Path,
) {
    std::fs::create_dir_all(registration).expect("the registration");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", slot_path.join(".git").display()),
    )
    .expect("the registration's gitdir");
    let pointer: Vec<u8> = format!("gitdir: {}\n", registration.display()).into_bytes();
    std::fs::write(slot_path.join(".git"), pointer.as_slice()).expect("the slot's .git");
}

//endregion

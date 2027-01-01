//! What:
//!  Unit controls of the root half's origin snapshot mount request:
//!  the grammar,
//!  each identity refusal against a fake pool,
//!  the mount and unmount through fake kernel calls,
//!  and each way a mount is left behind.
//! Why:
//!  The real mount needs a ZFS guest's kernel;
//!  these controls prove every decision and each take-away without this machine's `/proc` or `/run`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(answerOriginSnapshotRequest(places, calls, facts, verified, reader, checkout, ...)).toBeDefined();
//! ```

use super::super::origin_snapshot_mount_answers::answer_origin_snapshot_request;
use super::super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::super::origin_snapshot_mount_folders::owner_still_runs;
use super::super::origin_snapshot_mount_handler::{
    origin_snapshot_mount_doctor_lines,
    reconcile_origin_snapshot_mounts,
};
use super::super::origin_snapshot_mount_places::{
    MOUNT_POINT_NAME,
    ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES,
    OriginSnapshotMountPlaces,
};
use super::super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::super::origin_snapshot_mount_request::{
    ORIGIN_SNAPSHOT_MOUNT_PROPERTY,
    OriginSnapshotMountRequest,
    RequestReading,
    RequestRefusal,
    help_lines,
    parse_request,
    read_request,
    request_text,
    root_half_does_not_know_request,
    root_half_help_names_the_request,
};
use super::super::sweep_clone_check::{
    VerifiedClone,
    verify,
};
use super::super::sweep_dataset_facts::{
    CloneObjectFacts,
    DMU_OBJECT_SET_FILESYSTEM,
    facts_of,
};
use super::super::sweep_dataset_reader::{
    DatasetReader,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DmuObjsetStats,
    NvList,
};
use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::fs::{MetadataExt, PermissionsExt as _};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

const PARENT: &str = "zpcachyos/nosnap/clones";
const CLONE: &str = "zpcachyos/nosnap/clones/one";
const CHECKOUT_DATASET: &str = "zpcachyos/nosnap/checkout";
const CLONE_GUID: u64 = 12_345_678_901_234_567_890;
const SNAPSHOT_GUID: u64 = 11_111_111_111_111_111_111;
const OTHER_GUID: u64 = 9_999_999_999_999_999_999;
const CREATETXG: u64 = 987_654;
const ORIGIN: &str = "zpcachyos/nosnap/checkout@git-worktree-clone-origin-0011223344556677";
const NONCE: &str = "00112233445566778899aabbccddeeff";
const BOOT: &str = "00112233-4455-6677-8899-aabbccddeeff";
/// Another valid boot identifier for the request left over from before a reboot.
const OTHER_BOOT: &str = "0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5c";
const TIME: &str = "2026-12-25T19:48:00-05:00";
/// A later clock reading,
/// so a second receipt would differ from the first.
const LATER_TIME: &str = "2026-12-25T19:49:00-05:00";
/// The suffixed clone name the set-aside path makes.
const SUFFIXED_CLONE: &str = "zpcachyos/nosnap/clones/one-001122334455";

/// One fixture folder of this control,
/// removed when the control ends.
struct Fixture {
    root: PathBuf,
    places: OriginSnapshotMountPlaces,
    claims: super::super::per_slot_root_claim::SlotClaimDirectory,
    checkout: PathBuf,
    account: u32,
}

impl Fixture {
    fn made(name: &str) -> Self {
        let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
            format!("origin-snapshot-{name}").as_str(),
        );
        let _ = std::fs::remove_dir_all(root.as_path());
        let checkout: PathBuf = root.join("Monochromatic");
        std::fs::create_dir_all(checkout.as_path()).expect("the checkout folder");
        let account: u32 = std::fs::metadata(root.as_path()).expect("root facts").uid();
        let base: PathBuf = root.join("origin-snapshots");
        let receipts: ReceiptsFolder = ReceiptsFolder::at(root.join("results"), account);
        let fallback_receipts: ReceiptsFolder =
            ReceiptsFolder::at(root.join("clone-results"), account);
        let places: OriginSnapshotMountPlaces =
            OriginSnapshotMountPlaces::at(base, account, receipts, fallback_receipts);
        return Self {
            root: root.clone(),
            places,
            claims: super::super::per_slot_root_claim::SlotClaimDirectory::at(
                root.join("claims"),
                account,
            ),
            checkout,
            account,
        };
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.root.as_path());
    }
}

/// A fake pool holding one snapshot.
struct FakePool {
    snapshot: Option<DmuObjsetStats>,
}

impl DatasetReader for FakePool {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == ORIGIN {
            return match self.snapshot {
                Some(stats) => Ok(DatasetIdentity {
                    stats,
                    properties: NvList::new(),
                }),
                None => Err(ReadFailure::at(String::from("not there"))),
            };
        }
        return Err(ReadFailure::at(String::from("not there")));
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<super::super::sweep_dataset_reader::ListedChild>, String> {
        return Ok(None);
    }
}

fn stats(
    guid: u64,
    is_snapshot: u8,
    createtxg: u64,
    origin: &str,
) -> DmuObjsetStats {
    let mut origin_bytes: [u8; 256] = [0; 256];
    origin_bytes[..origin.len()].copy_from_slice(origin.as_bytes());
    return DmuObjsetStats {
        dds_num_clones: 0,
        dds_creation_txg: createtxg,
        dds_guid: guid,
        dds_type: DMU_OBJECT_SET_FILESYSTEM,
        dds_is_snapshot: is_snapshot,
        dds_inconsistent: 0,
        dds_redacted: 0,
        dds_origin: origin_bytes,
        dds_flags: 0,
    };
}

fn pair(
    value: &str,
    source: &str,
) -> NvList {
    let mut list: NvList = NvList::new();
    list.add_str("value", value);
    list.add_str("source", source);
    return list;
}

fn pair_number(
    value: u64,
    source: &str,
) -> NvList {
    let mut list: NvList = NvList::new();
    list.add_u64("value", value);
    list.add_str("source", source);
    return list;
}

fn request_mount(account: u32) -> OriginSnapshotMountRequest {
    return OriginSnapshotMountRequest {
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse(NONCE).expect("nonce"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        snapshot_guid: DatasetGuid::parse(SNAPSHOT_GUID.to_string().as_str()).expect("guid"),
        snapshot_createtxg: CREATETXG,
        account,
        owner_pid: std::process::id() as i64,
        owner_birth: current_birth_identity().expect("birth"),
    };
}

fn facts_with_request(request: &OriginSnapshotMountRequest) -> (CloneObjectFacts, VerifiedClone) {
    let mut properties: NvList = NvList::new();
    properties.add_nvlist("mountpoint", pair("legacy", CLONE));
    properties.add_nvlist("setuid", pair_number(0, CLONE));
    properties.add_nvlist("devices", pair_number(0, CLONE));
    properties.add_nvlist(
        ORIGIN_SNAPSHOT_MOUNT_PROPERTY,
        pair(request_text(request).as_str(), CLONE),
    );
    let identity: DatasetIdentity = DatasetIdentity {
        stats: stats(CLONE_GUID, 0, 42, ORIGIN),
        properties,
    };
    let facts: CloneObjectFacts = facts_of(CLONE, &identity);
    let verified: VerifiedClone = verify(&facts, PARENT, CHECKOUT_DATASET).expect("verified");
    return (facts, verified);
}

fn snapshot_identity() -> DmuObjsetStats {
    return stats(SNAPSHOT_GUID, 1, CREATETXG, "");
}

/// Fake kernel calls recording what they were asked.
struct FakeCalls {
    mounts: std::cell::RefCell<Vec<(String, u64)>>,
    unmounts: std::cell::RefCell<u32>,
    failed_unmount_errno: std::cell::Cell<i32>,
    mount_error: std::cell::RefCell<Option<String>>,
}

impl FakeCalls {
    fn new() -> Self {
        return Self {
            mounts: std::cell::RefCell::new(Vec::new()),
            unmounts: std::cell::RefCell::new(0),
            failed_unmount_errno: std::cell::Cell::new(0),
            mount_error: std::cell::RefCell::new(None),
        };
    }
}

impl OriginSnapshotMountCalls for FakeCalls {
    fn mount(
        &self,
        source: &str,
        _folder: &File,
        attributes: u64,
    ) -> Result<u64, String> {
        if let Some(error) = self.mount_error.borrow().clone() {
            return Err(error);
        }
        self.mounts
            .borrow_mut()
            .push((String::from(source), attributes));
        return Ok(77);
    }

    fn unmount(
        &self,
        _parent: &File,
        _name: &str,
        _expected_mount_id: u64,
    ) -> Result<bool, (i32, String)> {
        *self.unmounts.borrow_mut() += 1;
        if self.failed_unmount_errno.get() != 0 {
            return Err((self.failed_unmount_errno.get(), String::from("Busy")));
        }
        return Ok(true);
    }

    fn mount_id(
        &self,
        _folder: &File,
    ) -> Result<u64, String> {
        return Ok(1);
    }

    fn remove_dir(
        &self,
        base: &File,
        name: &str,
    ) -> Result<(), String> {
        let folder: File = match rustix::fs::openat(
            base,
            OsStr::new(name),
            rustix::fs::OFlags::RDONLY
                | rustix::fs::OFlags::DIRECTORY
                | rustix::fs::OFlags::NOFOLLOW
                | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        )
        .map(File::from)
        {
            Ok(folder) => folder,
            Err(error) if error.raw_os_error() == libc::ENOENT => return Ok(()),
            Err(error) => return Err(error.to_string()),
        };
        match rustix::fs::unlinkat(
            &folder,
            OsStr::new(MOUNT_POINT_NAME),
            rustix::fs::AtFlags::REMOVEDIR,
        ) {
            Ok(()) => {}
            Err(error) if error.raw_os_error() == libc::ENOENT => {}
            Err(error) => return Err(error.to_string()),
        }
        return match rustix::fs::unlinkat(base, OsStr::new(name), rustix::fs::AtFlags::REMOVEDIR) {
            Ok(()) => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
}

fn answer(
    fixture: &Fixture,
    calls: &FakeCalls,
    facts: &CloneObjectFacts,
    verified: &VerifiedClone,
    pool: &FakePool,
) -> Result<Option<String>, String> {
    return answer_at(fixture, calls, facts, verified, pool, BOOT, TIME);
}

/// Answer one request for the given boot and time.
fn answer_at(
    fixture: &Fixture,
    calls: &FakeCalls,
    facts: &CloneObjectFacts,
    verified: &VerifiedClone,
    pool: &FakePool,
    boot: &str,
    time: &str,
) -> Result<Option<String>, String> {
    return answer_origin_snapshot_request(
        &fixture.places,
        calls,
        facts,
        verified,
        pool,
        fixture.checkout.as_path(),
        CHECKOUT_DATASET,
        boot,
        time,
    );
}

/// The phase directory the armed marker variable names.
fn phase_directory() -> PathBuf {
    let value: String =
        std::env::var(PHASE_SIGNAL_VARIABLE).expect("the control armed a phase marker");
    let (_phase, rest) = value.split_once(':').expect("phase and action");
    let (_action, directory) = rest.split_once(':').expect("action and directory");
    return PathBuf::from(directory);
}

/// Wait a bounded moment for the marker file the paused pass writes.
fn wait_for_marker(path: &Path) {
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "the marker {} did not appear",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn write_record(
    fixture: &Fixture,
    record: &OriginSnapshotMountRecord,
    mount_id: &str,
) {
    std::fs::create_dir_all(fixture.places.records().as_path()).expect("records folder");
    let path: PathBuf = fixture
        .places
        .records()
        .join(record.dataset_guid.file_name());
    std::fs::write(
        path.as_path(),
        format!(
            "v1\nclone={}\nslot={}\ndatasetGuid={}\nnonce={}\nsource={}\nsnapshotGuid={}\nsnapshotCreatetxg={}\naccount={}\nownerPid={}\nownerBirth={}\nmountId={}\n",
            record.clone,
            record.slot,
            record.dataset_guid.file_name(),
            record.nonce.as_str(),
            record.source,
            record.snapshot_guid.file_name(),
            record.snapshot_createtxg,
            record.account,
            record.owner_pid,
            record.owner_birth,
            mount_id
        )
        .as_bytes(),
    )
    .expect("record written");
}

/// The grammar reads a request it wrote,
/// and the help marker tells halves apart.
#[test]
fn a_request_round_trips_and_help_carries_its_marker() {
    let fixture: Fixture = Fixture::made("grammar");
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    assert_eq!(
        parse_request(request_text(&request).as_str()).expect("parsed"),
        request
    );
    let (facts, _verified) = facts_with_request(&request);
    assert!(matches!(
        read_request(Some(&facts.properties), CLONE),
        RequestReading::Request(_)
    ));
    assert!(root_half_help_names_the_request(help_lines().as_str()));
    assert!(!root_half_help_names_the_request("no such words"));
    assert!(root_half_does_not_know_request("no mode").contains("today's order"));
}

/// The grammar refuses each malformed shape.
#[test]
fn malformed_requests_are_refused() {
    let good: &str = "v1|00112233445566778899aabbccddeeff|mount|1|2|3|0|4|linux:1";
    assert!(parse_request(good).is_ok());
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|mount"),
        Err(RequestRefusal::FieldCount { .. })
    ));
    assert!(matches!(
        parse_request("v2|00112233445566778899aabbccddeeff|mount|1|2|3|0|4|linux:1"),
        Err(RequestRefusal::WrongVersion { .. })
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|other|1|2|3|0|4|linux:1"),
        Err(RequestRefusal::UnknownOperation { .. })
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeef|mount|1|2|3|0|4|linux:1"),
        Err(RequestRefusal::Nonce(_))
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|mount|01|2|3|0|4|linux:1"),
        Err(RequestRefusal::Guid(_))
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|mount|1|2|03|0|4|linux:1"),
        Err(RequestRefusal::Count { .. })
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|mount|1|2|3|0|0|linux:1"),
        Err(RequestRefusal::OwnerPid { .. })
    ));
    assert!(matches!(
        parse_request("v1|00112233445566778899aabbccddeeff|mount|1|2|3|0|4|bad birth"),
        Err(RequestRefusal::OwnerBirth { .. })
    ));
}

/// Every identity mismatch is refused and no mount is made.
#[test]
fn each_identity_mismatch_is_refused() {
    let fixture: Fixture = Fixture::made("identity");
    let calls: FakeCalls = FakeCalls::new();
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let base: OriginSnapshotMountRequest = request_mount(fixture.account);
    let mut cases: Vec<(&str, OriginSnapshotMountRequest)> = Vec::new();
    let mut wrong_dataset: OriginSnapshotMountRequest = base.clone();
    wrong_dataset.dataset_guid = DatasetGuid::parse(OTHER_GUID.to_string().as_str()).expect("guid");
    cases.push(("dataset-guid", wrong_dataset));
    let mut wrong_snapshot: OriginSnapshotMountRequest = base.clone();
    wrong_snapshot.snapshot_guid =
        DatasetGuid::parse(OTHER_GUID.to_string().as_str()).expect("guid");
    cases.push(("snapshot-guid", wrong_snapshot));
    let mut wrong_txg: OriginSnapshotMountRequest = base.clone();
    wrong_txg.snapshot_createtxg = 1;
    cases.push(("snapshot-createtxg", wrong_txg));
    let mut wrong_account: OriginSnapshotMountRequest = base.clone();
    wrong_account.account += 1;
    cases.push(("account", wrong_account));
    let mut dead_owner: OriginSnapshotMountRequest = base.clone();
    dead_owner.owner_pid = 999_999;
    dead_owner.owner_birth = String::from("linux:1");
    let (dead_facts, dead_verified) = facts_with_request(&dead_owner);
    let dead_answer: Result<Option<String>, String> =
        answer(&fixture, &calls, &dead_facts, &dead_verified, &pool);
    let dead_line: String = dead_answer
        .expect("a refusal receipt")
        .expect("an ended add's request is answered with a refusal line");
    assert!(dead_line.contains("refused"), "{dead_line}");
    for (step, request) in cases {
        let (facts, verified) = facts_with_request(&request);
        let result: Result<Option<String>, String> =
            answer(&fixture, &calls, &facts, &verified, &pool);
        let line: String = result.expect("a refusal receipt").expect("a line");
        assert!(line.contains("refused"), "{step}: {line}");
        assert_eq!(*calls.unmounts.borrow(), 0, "{step}");
    }
    // A snapshot of another dataset is refused too.
    let (mut other_facts, verified) = facts_with_request(&base);
    let other_identity: DatasetIdentity = DatasetIdentity {
        stats: stats(
            CLONE_GUID,
            0,
            42,
            "zpcachyos/nosnap/other@git-worktree-clone-origin-0011223344556677",
        ),
        properties: other_facts.properties.clone(),
    };
    other_facts = facts_of(CLONE, &other_identity);
    let _ = answer(&fixture, &calls, &other_facts, &verified, &pool).expect("a refusal receipt");
    assert!(calls.mounts.borrow().is_empty());
}

/// A proved mount mounts read-only and answers with a done receipt;
/// its unmount takes it away.
#[test]
fn a_proved_mount_is_read_only_private_and_unmounted_by_its_own_request() {
    let fixture: Fixture = Fixture::made("mount");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let (facts, verified) = facts_with_request(&request);
    let line: String = answer(&fixture, &calls, &facts, &verified, &pool)
        .expect("mounted")
        .expect("a line");
    assert!(line.contains("mounted"), "{line}");
    assert_eq!(calls.mounts.borrow().len(), 1);
    assert_eq!(calls.mounts.borrow()[0].1, ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES);
    assert_ne!(
        ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES & libc::MOUNT_ATTR_RDONLY,
        0
    );
    assert_ne!(
        ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES & libc::MOUNT_ATTR_NOSUID,
        0
    );
    assert_ne!(ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES & libc::MOUNT_ATTR_NODEV, 0);
    let guid: DatasetGuid = DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid");
    let receipt = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("done receipt");
    assert_eq!(receipt.outcome, ReceiptOutcome::Done);
    assert_eq!(receipt.operation, MountOperation::Mount);
    assert_eq!(receipt.nonce.as_str(), NONCE);
    assert!(receipt.mount.is_some());
    assert!(
        origin_snapshot_mount_doctor_lines(&fixture.places)
            .iter()
            .any(|seen| return seen.contains("a snapshot mount stands"))
    );
    let unmount_request: OriginSnapshotMountRequest = OriginSnapshotMountRequest {
        operation: MountOperation::Unmount,
        ..request.clone()
    };
    let (unmount_facts, _) = facts_with_request(&unmount_request);
    let unmount_line: String = answer(&fixture, &calls, &unmount_facts, &verified, &pool)
        .expect("unmounted")
        .expect("a line");
    assert!(unmount_line.contains("unmounted"), "{unmount_line}");
    assert_eq!(*calls.unmounts.borrow(), 1);
    assert!(!fixture.places.private_path(&request.nonce).exists());
}

/// An add killed leaves its mount;
/// the next sweep takes it away.
#[test]
fn a_mount_left_by_a_killed_add_is_taken_away_by_the_next_sweep() {
    let fixture: Fixture = Fixture::made("killed-add");
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path()).expect("private");
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account: fixture.account,
        owner_pid: 999_999,
        owner_birth: String::from("linux:1"),
        mount_id: Some(77),
    };
    write_record(&fixture, &record, "77");
    let lines: Vec<String> =
        reconcile_origin_snapshot_mounts(&fixture.places, &calls, BOOT, TIME, &fixture.claims);
    assert!(
        lines
            .iter()
            .any(|seen| return seen.contains("no longer runs")),
        "{lines:?}"
    );
    assert_eq!(*calls.unmounts.borrow(), 1);
    assert!(
        !fixture
            .places
            .records()
            .join(CLONE_GUID.to_string())
            .exists()
    );
}

/// A handler killed between mount and receipt leaves the record without a mount id;
/// the next sweep finds the mount and files the receipt.
#[test]
fn a_kill_between_mount_and_receipt_is_finished_without_unmounting() {
    let fixture: Fixture = Fixture::made("killed-handler");
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path()).expect("private");
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account: fixture.account,
        owner_pid: request.owner_pid,
        owner_birth: request.owner_birth.clone(),
        mount_id: None,
    };
    write_record(&fixture, &record, "none");
    struct MountedCalls {
        asked: std::cell::Cell<u32>,
    }
    impl OriginSnapshotMountCalls for MountedCalls {
        fn mount(
            &self,
            _source: &str,
            _folder: &File,
            _attributes: u64,
        ) -> Result<u64, String> {
            return Ok(5);
        }
        fn unmount(
            &self,
            _parent: &File,
            _name: &str,
            _expected_mount_id: u64,
        ) -> Result<bool, (i32, String)> {
            panic!("must not unmount a standing mount");
        }
        fn mount_id(
            &self,
            _folder: &File,
        ) -> Result<u64, String> {
            let seen: u32 = self.asked.get();
            self.asked.set(seen + 1);
            return if seen == 0 { Ok(1) } else { Ok(88) };
        }
        fn remove_dir(
            &self,
            _base: &File,
            _name: &str,
        ) -> Result<(), String> {
            return Ok(());
        }
    }
    let calls: MountedCalls = MountedCalls {
        asked: std::cell::Cell::new(0),
    };
    let lines: Vec<String> =
        reconcile_origin_snapshot_mounts(&fixture.places, &calls, BOOT, TIME, &fixture.claims);
    assert!(
        lines.iter().any(|seen| return seen.contains("filed again")),
        "{lines:?}"
    );
    let receipt = fixture
        .places
        .receipts
        .read(DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"))
        .expect("read")
        .expect("receipt");
    assert_eq!(receipt.outcome, ReceiptOutcome::Done);
    assert_eq!(receipt.nonce, request.nonce);
    assert!(owner_still_runs(
        request.owner_pid,
        request.owner_birth.as_str()
    ));
}

/// A busy unmount leaves the mount and says so,
/// and a later sweep reports it in doctor.
#[test]
fn a_busy_unmount_leaves_the_mount_and_names_it_to_doctor() {
    let fixture: Fixture = Fixture::made("busy");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let (facts, verified) = facts_with_request(&request);
    answer(&fixture, &calls, &facts, &verified, &pool).expect("mounted");
    calls.failed_unmount_errno.set(libc::EBUSY);
    let unmount_request: OriginSnapshotMountRequest = OriginSnapshotMountRequest {
        operation: MountOperation::Unmount,
        ..request.clone()
    };
    let (unmount_facts, _) = facts_with_request(&unmount_request);
    let refused: Result<Option<String>, String> =
        answer(&fixture, &calls, &unmount_facts, &verified, &pool);
    assert!(refused.is_err());
    assert!(refused.unwrap_err().contains("still mounted"));
    let receipt = fixture
        .places
        .receipts
        .read(DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"))
        .expect("read")
        .expect("receipt");
    assert_eq!(receipt.outcome, ReceiptOutcome::Cancelled);
    assert!(
        origin_snapshot_mount_doctor_lines(&fixture.places)
            .iter()
            .any(|seen| return seen.contains("a snapshot mount stands"))
    );
    let _ = Path::new(".");
}

/// A mount answered done and left its receipt,
/// then an unmount that cannot be answered files its own refusal rather than leaving the old receipt in place.
#[test]
fn a_done_mount_receipt_does_not_hide_an_unmount_refusal() {
    let fixture: Fixture = Fixture::made("mount-then-unmount-refused");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let mount_request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let (mount_facts, verified) = facts_with_request(&mount_request);
    answer(&fixture, &calls, &mount_facts, &verified, &pool).expect("mounted");
    let guid: DatasetGuid = DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid");
    let mounted = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("the mount receipt stands");
    assert_eq!(mounted.outcome, ReceiptOutcome::Done);
    let aside: PathBuf = fixture.root.join("old-base");
    std::fs::rename(fixture.places.base.as_path(), aside.as_path())
        .expect("the base folder moves aside");
    std::fs::write(fixture.places.base.as_path(), b"not a folder\n")
        .expect("a file blocks the base folder");
    let unmount_request: OriginSnapshotMountRequest = OriginSnapshotMountRequest {
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse("ffffffffffffffffffffffffffffffff")
            .expect("the unmount nonce is canonical"),
        ..mount_request.clone()
    };
    let (unmount_facts, _) = facts_with_request(&unmount_request);
    let refused: Result<Option<String>, String> =
        answer(&fixture, &calls, &unmount_facts, &verified, &pool);
    assert!(refused.is_err(), "the blocked unmount is refused");
    let receipt = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("the refusal receipt stands");
    assert_eq!(receipt.outcome, ReceiptOutcome::Refused);
    assert_eq!(receipt.operation, MountOperation::Unmount);
    assert_eq!(receipt.nonce, unmount_request.nonce);
    let said: String = receipt.said.unwrap_or_default();
    assert!(said.contains("cannot be made"), "{said}");
    assert!(said.contains("AppArmor"), "{said}");
}

/// A record whose mount is not there is removed without an unmount attempt.
#[test]
fn a_record_without_a_mount_is_taken_away_without_unmounting() {
    let fixture: Fixture = Fixture::made("no-mount-record");
    let calls: FakeCalls = FakeCalls::new();
    calls.failed_unmount_errno.set(libc::EINVAL);
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path()).expect("private");
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account: fixture.account,
        owner_pid: 999_999,
        owner_birth: String::from("linux:1"),
        mount_id: None,
    };
    write_record(&fixture, &record, "none");
    let lines: Vec<String> =
        reconcile_origin_snapshot_mounts(&fixture.places, &calls, BOOT, TIME, &fixture.claims);
    assert!(
        lines
            .iter()
            .any(|seen| return seen.contains("no longer runs")),
        "{lines:?}"
    );
    assert_eq!(
        *calls.unmounts.borrow(),
        0,
        "nothing is mounted, so no unmount is tried"
    );
    assert!(
        !fixture
            .places
            .records()
            .join(CLONE_GUID.to_string())
            .exists()
    );
    assert!(!fixture.places.private_path(&request.nonce).exists());
}

/// An unmount request whose record names no mount and whose folder holds no mount waits for nothing and files done.
#[test]
fn an_unmount_of_a_record_without_a_mount_answers_done_without_unmounting() {
    let fixture: Fixture = Fixture::made("unmount-no-mount");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let (facts, verified) = facts_with_request(&request);
    answer(&fixture, &calls, &facts, &verified, &pool).expect("mounted");
    let record_path: PathBuf = fixture.places.records().join(CLONE_GUID.to_string());
    let record_text: String = std::fs::read_to_string(record_path.as_path()).expect("record");
    // Remove the mount id from the record and remove the mount point's directory so nothing is mounted there.
    let without_id: String = record_text.replace("mountId=77\n", "mountId=none\n");
    std::fs::write(record_path.as_path(), without_id.as_bytes()).expect("record without id");
    *calls.unmounts.borrow_mut() = 0;
    let unmount_request: OriginSnapshotMountRequest = OriginSnapshotMountRequest {
        operation: MountOperation::Unmount,
        ..request.clone()
    };
    let (unmount_facts, _) = facts_with_request(&unmount_request);
    let line: String = answer(&fixture, &calls, &unmount_facts, &verified, &pool)
        .expect("done")
        .expect("line");
    assert!(line.contains("unmounted"), "{line}");
    assert_eq!(
        *calls.unmounts.borrow(),
        0,
        "no mount stood, so no unmount was tried"
    );
    assert!(!fixture.places.private_path(&request.nonce).exists());
}

/// An ended add's property with no record left is refused once for the boot,
/// stays silent while that receipt stands,
/// and is answered again in the next boot so no event counts it unanswered for ever.
#[test]
fn an_ended_adds_request_without_a_record_is_refused_once_and_answered_after_a_reboot() {
    let fixture: Fixture = Fixture::made("ended-request");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let mut request: OriginSnapshotMountRequest = request_mount(fixture.account);
    request.owner_pid = 999_999;
    request.owner_birth = String::from("linux:1");
    let (facts, verified) = facts_with_request(&request);
    let seen: String = answer(&fixture, &calls, &facts, &verified, &pool)
        .expect("no error")
        .expect("the ended add's request is refused with one line");
    assert!(seen.contains("refused"), "{seen}");
    let guid: DatasetGuid = DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid");
    let first = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("the refusal receipt is filed");
    assert_eq!(first.outcome, ReceiptOutcome::Refused);
    assert_eq!(first.failed_step.as_deref(), Some("owner-gone"));
    assert_eq!(first.boot, BOOT);
    let said: String = first.said.clone().expect("the refusal records why");
    assert!(
        !said.contains("999999"),
        "the answer names no process: {said}"
    );
    assert!(
        !said.contains("linux:1"),
        "the answer names no process birth: {said}"
    );
    let again: Option<String> =
        answer_at(&fixture, &calls, &facts, &verified, &pool, BOOT, LATER_TIME).expect("no error");
    assert!(
        again.is_none(),
        "a receipt that answers this request keeps the same boot silent: {again:?}"
    );
    let still_first = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("receipt stays");
    assert_eq!(
        still_first.time, TIME,
        "no second receipt rewrote the first"
    );
    let rebooted: Option<String> =
        answer_at(&fixture, &calls, &facts, &verified, &pool, OTHER_BOOT, TIME).expect("no error");
    assert!(
        rebooted
            .as_deref()
            .is_some_and(|line| return line.contains("refused")),
        "a request left over from before a reboot is answered in this boot: {rebooted:?}"
    );
    let next_boot = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("the next boot's receipt is filed");
    assert_eq!(next_boot.boot, OTHER_BOOT);
    assert_eq!(next_boot.outcome, ReceiptOutcome::Refused);
}

/// A request from another process namespace,
/// whose process this root namespace cannot see,
/// is refused at once and names no path or process.
#[test]
fn a_request_from_another_process_namespace_is_refused_at_once() {
    let fixture: Fixture = Fixture::made("other-namespace-request");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let mut request: OriginSnapshotMountRequest = request_mount(fixture.account);
    request.owner_pid = i64::from(std::process::id());
    request.owner_birth = String::from("linux:1");
    let (facts, verified) = facts_with_request(&request);
    let seen: String = answer(&fixture, &calls, &facts, &verified, &pool)
        .expect("no error")
        .expect("the other namespace's request is refused without waiting");
    assert!(seen.contains("refused"), "{seen}");
    let guid: DatasetGuid = DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid");
    let receipt = fixture
        .places
        .receipts
        .read(guid)
        .expect("read")
        .expect("the refusal receipt is filed");
    assert_eq!(receipt.outcome, ReceiptOutcome::Refused);
    let said: String = receipt.said.expect("the refusal records why");
    assert!(
        !said.contains("linux:1"),
        "the answer names no process: {said}"
    );
    assert!(
        !said.contains(std::process::id().to_string().as_str()),
        "the answer names no process number: {said}"
    );
    let root: String = fixture.root.display().to_string();
    assert!(
        !said.contains(root.as_str()),
        "the answer names no path: {said}"
    );
}

/// The reconcile reads a record again once it holds the slot's claim,
/// so a record changed while the claim was awaited is acted on as it now stands.
#[test]
fn the_reconcile_reads_a_record_again_after_it_holds_the_claim() {
    let phase: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
        "origin-snapshot-before-claim-phase",
    );
    std::fs::create_dir_all(phase.as_path()).expect("phase folder");
    let signal: String = format!("origin-snapshot-before-claim:pause:{}", phase.display());
    let named: [(&str, &std::ffi::OsStr); 1] =
        [(PHASE_SIGNAL_VARIABLE, std::ffi::OsStr::new(signal.as_str()))];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "the_reconcile_reads_a_record_again_after_it_holds_the_claim",
        named.as_slice(),
        &[],
        || {
            let fixture: Fixture = Fixture::made("record-changed-before-claim");
            let request: OriginSnapshotMountRequest = request_mount(fixture.account);
            std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path())
                .expect("private folder");
            let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
                clone: String::from(CLONE),
                slot: String::from("one"),
                dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
                nonce: request.nonce.clone(),
                source: String::from(ORIGIN),
                snapshot_guid: request.snapshot_guid,
                snapshot_createtxg: CREATETXG,
                account: fixture.account,
                owner_pid: 999_999,
                owner_birth: String::from("linux:1"),
                mount_id: Some(77),
            };
            write_record(&fixture, &record, "77");
            let directory: PathBuf = phase_directory();
            let reached: PathBuf = directory.join("origin-snapshot-before-claim.reached");
            let release: PathBuf = directory.join("origin-snapshot-before-claim.release");
            let (lines, unmounts): (Vec<String>, u32) = std::thread::scope(|scope| {
                let worker = scope.spawn(|| {
                    let calls: FakeCalls = FakeCalls::new();
                    let lines: Vec<String> = reconcile_origin_snapshot_mounts(
                        &fixture.places,
                        &calls,
                        BOOT,
                        TIME,
                        &fixture.claims,
                    );
                    return (lines, *calls.unmounts.borrow());
                });
                wait_for_marker(reached.as_path());
                let mut changed: OriginSnapshotMountRecord = record.clone();
                changed.owner_pid = i64::from(std::process::id());
                changed.owner_birth = current_birth_identity().expect("this process has a birth");
                super::super::origin_snapshot_mount_record::write_record(&fixture.places, &changed)
                    .expect("record changed while the handler waited for its claim");
                std::fs::write(release.as_path(), b"").expect("release the paused handler");
                return worker.join().expect("the handler thread");
            });
            assert_eq!(
                unmounts, 0,
                "the stale ended owner's record did not take the live owner's mount away: {lines:?}"
            );
            assert!(
                fixture
                    .places
                    .records()
                    .join(CLONE_GUID.to_string())
                    .exists(),
                "the record the live owner's reading found stays"
            );
            assert!(
                lines.iter().any(|seen| return seen.contains("filed again")),
                "the reread record answers its live owner: {lines:?}"
            );
            assert!(
                !lines
                    .iter()
                    .any(|seen| return seen.contains("no longer runs")),
                "the changed record is not judged by the dead owner it replaced: {lines:?}"
            );
        },
    );
}

/// A boot pass holds the one slot claim the event pass takes for a suffixed clone,
/// so the event pass acts on no clone at the same moment.
#[test]
fn a_boot_pass_holds_the_slots_claim_for_a_suffixed_clone() {
    let phase: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
        "origin-snapshot-before-act-phase",
    );
    std::fs::create_dir_all(phase.as_path()).expect("phase folder");
    let signal: String = format!("origin-snapshot-before-act:pause:{}", phase.display());
    let named: [(&str, &std::ffi::OsStr); 1] =
        [(PHASE_SIGNAL_VARIABLE, std::ffi::OsStr::new(signal.as_str()))];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_boot_pass_holds_the_slots_claim_for_a_suffixed_clone",
        named.as_slice(),
        &[],
        || {
            let fixture: Fixture = Fixture::made("suffixed-slot-claim");
            let request: OriginSnapshotMountRequest = request_mount(fixture.account);
            std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path())
                .expect("private folder");
            let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
                clone: String::from(SUFFIXED_CLONE),
                slot: String::from("one"),
                dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
                nonce: request.nonce.clone(),
                source: String::from(ORIGIN),
                snapshot_guid: request.snapshot_guid,
                snapshot_createtxg: CREATETXG,
                account: fixture.account,
                owner_pid: 999_999,
                owner_birth: String::from("linux:1"),
                mount_id: Some(77),
            };
            write_record(&fixture, &record, "77");
            let directory: PathBuf = phase_directory();
            let reached: PathBuf = directory.join("origin-snapshot-before-act.reached");
            let release: PathBuf = directory.join("origin-snapshot-before-act.release");
            let (held, lines, unmounts): (bool, Vec<String>, u32) = std::thread::scope(|scope| {
                let worker = scope.spawn(|| {
                    let calls: FakeCalls = FakeCalls::new();
                    let lines: Vec<String> = reconcile_origin_snapshot_mounts(
                        &fixture.places,
                        &calls,
                        BOOT,
                        TIME,
                        &fixture.claims,
                    );
                    return (lines, *calls.unmounts.borrow());
                });
                wait_for_marker(reached.as_path());
                let event_claim = fixture.claims.claim("one");
                let held: bool = matches!(
                    event_claim,
                    Err(super::super::per_slot_root_claim::ClaimRefusal::Held { .. })
                );
                if let Ok(claim) = event_claim {
                    claim.release();
                }
                std::fs::write(release.as_path(), b"").expect("release the paused handler");
                let (lines, unmounts): (Vec<String>, u32) =
                    worker.join().expect("the handler thread");
                return (held, lines, unmounts);
            });
            assert!(
                held,
                "the event pass's claim on the suffixed clone's slot is held by the boot pass: {lines:?}"
            );
            assert_eq!(
                unmounts, 1,
                "the boot pass takes the ended add's mount away once: {lines:?}"
            );
        },
    );
}

/// A record write replaces the file whole through a sibling and is world-readable;
/// the folders have their modes.
#[test]
fn a_record_write_is_atomic_and_world_readable() {
    let fixture: Fixture = Fixture::made("record-write");
    let base: File =
        super::super::origin_snapshot_mount_folders::prepare_base(&fixture.places, None)
            .expect("base");
    drop(base);
    let records_mode: u32 = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(fixture.places.records())
            .expect("records")
            .permissions(),
    ) & 0o7777;
    assert_eq!(
        records_mode, 0o750,
        "the records folder is root's and its group mask carries only the account's entry"
    );
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account: fixture.account,
        owner_pid: 1,
        owner_birth: String::from("linux:1"),
        mount_id: None,
    };
    let path: PathBuf = fixture.places.records().join(CLONE_GUID.to_string());
    let write = || {
        return super::super::origin_snapshot_mount_record::write_record(&fixture.places, &record);
    };
    write().expect("first write");
    let mode: u32 = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(path.as_path())
            .expect("record")
            .permissions(),
    ) & 0o7777;
    assert_eq!(
        mode, 0o640,
        "the record file is root's and its group mask carries only the account's read"
    );
    std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o444))
        .expect("read-only record");
    write().expect("a sibling replaces the read-only record whole");
    let listed: Vec<String> = std::fs::read_dir(fixture.places.records())
        .expect("listed")
        .flatten()
        .map(|e| return e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        listed,
        vec![CLONE_GUID.to_string()],
        "no staging sibling is left: {listed:?}"
    );
}

/// A named-user ACL entry gives one other account its own permissions and leaves every other
/// account out through group and other bits of zero.
#[test]
fn the_acl_entries_name_only_the_account_and_leave_others_out() {
    use std::os::fd::AsRawFd as _;
    let fixture: Fixture = Fixture::made("acl-second-account");
    let account: u32 = if fixture.account == 65_534 {
        65_533
    } else {
        65_534
    };
    let base: File =
        super::super::origin_snapshot_mount_folders::prepare_base(&fixture.places, Some(account))
            .expect("base");
    let read_acl = |path: &PathBuf| -> Vec<(u16, u16, u32)> {
        let file: File = File::open(path.as_path()).expect("entry");
        let mut bytes: [u8; 256] = [0u8; 256];
        let read: isize = unsafe {
            libc::fgetxattr(
                file.as_raw_fd(),
                b"system.posix_acl_access\0".as_ptr() as *const libc::c_char,
                bytes.as_mut_ptr() as *mut libc::c_void,
                bytes.len(),
            )
        };
        assert!(read >= 4, "the entry carries an ACL xattr: {read}");
        let count: usize = read as usize;
        assert_eq!(&bytes[0..4], &2u32.to_le_bytes(), "POSIX ACL version 2");
        let mut entries: Vec<(u16, u16, u32)> = Vec::new();
        let mut at: usize = 4;
        while at + 8 <= count {
            entries.push((
                u16::from_le_bytes([bytes[at], bytes[at + 1]]),
                u16::from_le_bytes([bytes[at + 2], bytes[at + 3]]),
                u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]]),
            ));
            at += 8;
        }
        return entries;
    };
    assert_eq!(
        read_acl(&fixture.places.records()),
        vec![
            (1, 7, u32::MAX),
            (2, 5, account),
            (4, 0, u32::MAX),
            (16, 5, u32::MAX),
            (32, 0, u32::MAX),
        ],
        "the records folder names the account for read and search, with group and other empty"
    );
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let mount_point: File = super::super::origin_snapshot_mount_folders::make_private_folder(
        &base,
        request.nonce.as_str(),
        account,
    )
    .expect("private folder and mount point");
    drop(mount_point);
    for path in [
        fixture.places.private_path(&request.nonce),
        fixture.places.mount_path(&request.nonce),
    ] {
        assert_eq!(
            read_acl(&path),
            vec![
                (1, 7, u32::MAX),
                (2, 1, account),
                (4, 0, u32::MAX),
                (16, 1, u32::MAX),
                (32, 0, u32::MAX),
            ],
            "the private folder and mount point give the account search alone, with group and other empty: {}",
            path.display()
        );
    }
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account,
        owner_pid: 1,
        owner_birth: String::from("linux:1"),
        mount_id: None,
    };
    super::super::origin_snapshot_mount_record::write_record(&fixture.places, &record)
        .expect("record write");
    let path: PathBuf = fixture.places.records().join(CLONE_GUID.to_string());
    assert_eq!(
        read_acl(&path),
        vec![
            (1, 6, u32::MAX),
            (2, 4, account),
            (4, 0, u32::MAX),
            (16, 4, u32::MAX),
            (32, 0, u32::MAX),
        ],
        "the record file gives the account read alone, with group and other empty"
    );
}

/// The private folder and its mount point stay the owner's with traverse-only mode for others.
#[test]
fn the_private_folder_stays_the_roots_and_traversable() {
    let fixture: Fixture = Fixture::made("folder-mode");
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    let (facts, verified) = facts_with_request(&request);
    answer(&fixture, &calls, &facts, &verified, &pool).expect("mounted");
    let private_mode: u32 = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(fixture.places.private_path(&request.nonce))
            .expect("private")
            .permissions(),
    ) & 0o7777;
    assert_eq!(
        private_mode, 0o710,
        "the private folder is the root's and only the owning account's ACL entry traverses"
    );
    let point_mode: u32 = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(fixture.places.mount_path(&request.nonce))
            .expect("point")
            .permissions(),
    ) & 0o7777;
    assert_eq!(
        point_mode, 0o710,
        "the mount point is the root's and only the owning account's ACL entry traverses"
    );
}

/// A slot another pass holds is left to that pass,
/// so its origin snapshot record is not reconciled here.
#[test]
fn a_held_slot_skips_reconciliation_of_its_record() {
    let fixture: Fixture = Fixture::made("held-reconcile");
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(fixture.account);
    std::fs::create_dir_all(fixture.places.mount_path(&request.nonce).as_path()).expect("private");
    let record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: String::from(CLONE),
        slot: String::from("one"),
        dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid"),
        nonce: request.nonce.clone(),
        source: String::from(ORIGIN),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: CREATETXG,
        account: fixture.account,
        owner_pid: 999_999,
        owner_birth: String::from("linux:1"),
        mount_id: Some(77),
    };
    write_record(&fixture, &record, "77");
    let held = fixture.claims.claim("one").expect("slot claim");
    let lines: Vec<String> =
        reconcile_origin_snapshot_mounts(&fixture.places, &calls, BOOT, TIME, &fixture.claims);
    assert!(lines.is_empty(), "{lines:?}");
    assert!(
        fixture
            .places
            .records()
            .join(CLONE_GUID.to_string())
            .exists(),
        "the held record stays for its holder"
    );
    drop(held);
    let reconciled: Vec<String> =
        reconcile_origin_snapshot_mounts(&fixture.places, &calls, BOOT, TIME, &fixture.claims);
    assert!(
        !reconciled.is_empty(),
        "once the pass releases the slot, the next pass reconciles its record: {reconciled:?}"
    );
}

/// A refusal whose own folders cannot be made is filed in the clone mount results folder,
/// naming the act,
/// the path,
/// the system's own words and AppArmor's rules.
#[test]
fn a_refusal_whose_folders_cannot_be_made_is_filed_in_the_clone_results_folder() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
        "origin-snapshot-locked",
    );
    let _ = std::fs::remove_dir_all(root.as_path());
    std::fs::create_dir_all(root.as_path()).expect("fixture root");
    let checkout: PathBuf = root.join("Monochromatic");
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout folder");
    let account: u32 = std::fs::metadata(root.as_path()).expect("root facts").uid();
    let locked: PathBuf = root.join("locked");
    std::fs::create_dir_all(locked.as_path()).expect("locked parent");
    std::fs::set_permissions(locked.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("the locked parent takes its mode");
    let places: OriginSnapshotMountPlaces = OriginSnapshotMountPlaces::at(
        locked.join("origin-snapshots"),
        account,
        ReceiptsFolder::at(locked.join("results"), account),
        ReceiptsFolder::at(root.join("clone-results"), account),
    );
    let pool: FakePool = FakePool {
        snapshot: Some(snapshot_identity()),
    };
    let calls: FakeCalls = FakeCalls::new();
    let request: OriginSnapshotMountRequest = request_mount(account);
    let (facts, verified) = facts_with_request(&request);
    let answer: Result<Option<String>, String> = answer_origin_snapshot_request(
        &places,
        &calls,
        &facts,
        &verified,
        &pool,
        checkout.as_path(),
        CHECKOUT_DATASET,
        BOOT,
        TIME,
    );
    assert!(
        answer.is_err(),
        "the answer reports the failed folder: {answer:?}"
    );
    let guid: DatasetGuid = DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("guid");
    let receipt = places
        .fallback_receipts
        .read_origin_snapshot_answer(guid)
        .expect("read")
        .expect("the refusal is filed where the account looks");
    assert_eq!(receipt.outcome, ReceiptOutcome::Refused);
    let said: String = receipt.said.unwrap_or_default();
    assert!(said.contains("cannot be made"), "{said}");
    assert!(
        !said.contains("Open {"),
        "no Rust debug form reaches the person: {said}"
    );
    assert!(
        said.contains("could not be made or opened"),
        "the refusal's own message is used: {said}"
    );
    assert!(
        said.contains("origin-snapshots"),
        "the path that failed is named: {said}"
    );
    assert!(
        said.contains("Permission denied"),
        "the system's own words are named: {said}"
    );
    assert!(
        said.contains("AppArmor"),
        "AppArmor's rules are one thing to look at: {said}"
    );
    std::fs::set_permissions(locked.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the locked parent is writable again");
    let _ = std::fs::remove_dir_all(root.as_path());
}

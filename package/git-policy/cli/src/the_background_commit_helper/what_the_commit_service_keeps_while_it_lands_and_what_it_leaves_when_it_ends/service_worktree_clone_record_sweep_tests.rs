//! Controls for the bounded removal of settled worktree-clone slot records:
//! removed worktrees lose their released claims and stale receipts,
//! a standing worktree keeps its claim,
//! a live holder refuses a new claimant while the collection runs,
//! a stale listing cannot leave two owners,
//! and each unsettled fact keeps the slot's files.

use super::{
    MachineFacts,
    RECORD_SLOTS_REMOVED_PER_PASS,
    sweep_settled_worktree_clone_records,
};
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
    take_claim_with_purpose_seamed,
};
use crate::converting_the_main_checkout::single_owner_claim_files::generations;
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::{
    ScriptedMountTable,
    row,
    the_designs_table,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    RETIRED_MOUNT_SUFFIX,
    claim_prefix,
    home_folder,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::sweeping_the_cut_off_adds_with_nothing_left_pool::PoolLook;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The longest a control waits for another thread's signal.
const PATIENCE: Duration = Duration::from_secs(30);

/// The boot identifier a test machine states.
const MACHINE_BOOT: &str = "this-boot";

/// The checkout mount number a test machine states.
const MACHINE_CHECKOUT_MOUNT: u64 = 77;

/// The boot identifier on a receipt from an earlier boot.
const OLD_BOOT: &str = "old-boot";

/// The checkout mount number on a receipt from an earlier checkout mount.
const OLD_CHECKOUT_MOUNT: u64 = 11;

/// The clone mount number on a planted receipt.
const CLONE_MOUNT: u64 = 22;

/// The checkout dataset the design's table names.
const CHECKOUT_DATASET: &str = "tank/ROOT/cos/home/monochromatic-git-checkout";

/// The container beside that checkout dataset.
const CLONE_CONTAINER: &str = "tank/ROOT/cos/home/monochromatic-git-worktree-clone-datasets";

/// A pool stand-in that names the objects it holds.
struct FakePool {
    /// The dataset names the pool answers present.
    held: BTreeSet<String>,
}

impl PoolLook for FakePool {
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String> {
        return Ok(!self.held.contains(name));
    }

    fn pool_is_readable(&self) -> Result<(), String> {
        return Ok(());
    }
}

/// A pool with nothing standing.
fn empty_pool() -> FakePool {
    return FakePool {
        held: BTreeSet::new(),
    };
}

/// The machine facts a test states.
fn machine() -> MachineFacts {
    return MachineFacts {
        boot: Some(String::from(MACHINE_BOOT)),
        checkout_mount: Some(MACHINE_CHECKOUT_MOUNT),
    };
}

/// A mount table with no rows.
fn no_mounts() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[]);
}

/// A table with the design's checkout mounted at the fixture root.
fn design_mounts(root: &Path) -> ScriptedMountTable {
    let root_text: &str = root.to_str().expect("a UTF-8 fixture root");
    return ScriptedMountTable::text(the_designs_table(root_text, CHECKOUT_DATASET).as_str());
}

/// A table with a mount standing at one slot path.
fn mounts_at(
    root: &Path,
    slot_path: &Path,
) -> ScriptedMountTable {
    let root_text: &str = root.to_str().expect("a UTF-8 fixture root");
    let slot_text: &str = slot_path.to_str().expect("a UTF-8 slot path");
    let rows: Vec<String> = vec![
        row(1, 0, "/", root_text, "tmpfs", "tmpfs"),
        row(50, 1, "/", slot_text, "zfs", "tank/clones/mounted"),
    ];
    return ScriptedMountTable::holding(rows.as_slice());
}

/// The claim of a slot taken and released as a finished command leaves it.
fn release_a_claim(
    home: &Path,
    slot: &str,
) {
    let prefix: std::ffi::OsString = claim_prefix(slot);
    let mut claim: OwnerClaim =
        match take_claim(home, prefix.as_os_str()).expect("the slot claim is taken") {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => panic!("the slot started free, found {owner:?}"),
        };
    claim.release().expect("the claim releases");
    drop(claim);
}

/// Write a receipt of one finished removal.
fn plant_receipt(
    home: &Path,
    slot: &str,
    boot: &str,
    checkout_mount: u64,
    slot_path: &Path,
) {
    let digest: String = format!("{:064x}", 1);
    let line: String = format!(
        "git-zfs-v1 {boot} {checkout_mount} {CLONE_MOUNT} {digest} {}\n",
        slot_path.display()
    );
    std::fs::write(
        home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}")),
        line.as_bytes(),
    )
    .expect("the receipt writes");
}

/// The names of the entries of the record folder.
fn entries_of(home: &Path) -> BTreeSet<String> {
    return std::fs::read_dir(home)
        .expect("the record folder lists")
        .flatten()
        .filter_map(|entry| return entry.file_name().into_string().ok())
        .collect();
}

/// Removes real Git worktrees,
/// then counts what the record folder keeps:
/// only the standing worktree's claim,
/// with the old claims and stale receipts
/// of the removed ones gone over two bounded passes.
#[test]
fn removed_worktrees_lose_their_records_and_a_standing_one_keeps_its_claim() {
    let root: PathBuf = fixture("record-sweep-removed-worktrees");
    let repo: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = repo.join(".git");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let worktrees: PathBuf = repo.join(".claude").join("worktrees");
    std::fs::create_dir_all(worktrees.as_path()).expect("the worktrees folder");
    let gone_count: usize = RECORD_SLOTS_REMOVED_PER_PASS + 1;
    for index in 0..gone_count {
        let slot: String = format!("gone-{index}");
        let slot_path: PathBuf = worktrees.join(slot.as_str());
        let slot_text: &str = slot_path.to_str().expect("a UTF-8 slot path");
        git(&repo, &["worktree", "add", "--detach", slot_text, "HEAD"]);
        release_a_claim(home.as_path(), slot.as_str());
        git(&repo, &["worktree", "remove", "--force", slot_text]);
        plant_receipt(
            home.as_path(),
            slot.as_str(),
            OLD_BOOT,
            OLD_CHECKOUT_MOUNT,
            slot_path.as_path(),
        );
    }
    let standing: &str = "standing";
    let standing_path: PathBuf = worktrees.join(standing);
    let standing_text: &str = standing_path.to_str().expect("a UTF-8 slot path");
    git(
        &repo,
        &["worktree", "add", "--detach", standing_text, "HEAD"],
    );
    release_a_claim(home.as_path(), standing);
    let machine: MachineFacts = machine();
    let pool: FakePool = empty_pool();
    let mounts: ScriptedMountTable = no_mounts();
    let first: usize = sweep_settled_worktree_clone_records(
        common.as_path(),
        &pool as &dyn PoolLook,
        &mounts as &dyn MountedDatasets,
        &machine,
    );
    assert_eq!(
        first, RECORD_SLOTS_REMOVED_PER_PASS,
        "one pass clears only its bound"
    );
    let second: usize =
        sweep_settled_worktree_clone_records(common.as_path(), &pool, &mounts, &machine);
    assert_eq!(second, gone_count - RECORD_SLOTS_REMOVED_PER_PASS);
    assert_eq!(
        sweep_settled_worktree_clone_records(common.as_path(), &pool, &mounts, &machine),
        0,
        "nothing of a standing worktree is collected"
    );
    let kept: BTreeSet<String> = entries_of(home.as_path());
    assert_eq!(
        kept,
        BTreeSet::from([format!("{standing}.claim.1")]),
        "only the standing worktree's claim stays"
    );
    remove(root.as_path());
}

/// Each unsettled fact keeps both the claim and the receipt of its slot,
/// while a gone slot beside it loses both.
#[test]
fn each_unsettled_fact_keeps_the_slots_records() {
    for case in ["binding", "registration", "mount", "dataset"] {
        let root: PathBuf = fixture(format!("record-sweep-guard-{case}").as_str());
        let common: PathBuf = root.join(".git");
        let home: PathBuf = home_folder(common.as_path());
        std::fs::create_dir_all(home.as_path()).expect("the record folder");
        let kept: &str = "kept-slot";
        let kept_path: PathBuf = root.join(".claude").join("worktrees").join(kept);
        release_a_claim(home.as_path(), kept);
        plant_receipt(
            home.as_path(),
            kept,
            OLD_BOOT,
            OLD_CHECKOUT_MOUNT,
            kept_path.as_path(),
        );
        match case {
            "binding" => {
                std::fs::write(home.join(format!("{kept}.binding")), b"record\n")
                    .expect("the binding writes");
            }
            "registration" => {
                std::fs::create_dir_all(common.join("worktrees").join(kept))
                    .expect("the registration stands");
            }
            "mount" | "dataset" => {}
            _other => panic!("unknown guard case {case}"),
        }
        let gone: &str = "gone-slot";
        let gone_path: PathBuf = root.join(".claude").join("worktrees").join(gone);
        release_a_claim(home.as_path(), gone);
        plant_receipt(
            home.as_path(),
            gone,
            OLD_BOOT,
            OLD_CHECKOUT_MOUNT,
            gone_path.as_path(),
        );
        let pool: FakePool = match case {
            "dataset" => FakePool {
                held: BTreeSet::from([format!("{CLONE_CONTAINER}/{kept}")]),
            },
            _other => empty_pool(),
        };
        let mounts: ScriptedMountTable = match case {
            "mount" => mounts_at(root.as_path(), kept_path.as_path()),
            "dataset" => design_mounts(root.as_path()),
            _other => no_mounts(),
        };
        let machine: MachineFacts = machine();
        let removed: usize =
            sweep_settled_worktree_clone_records(common.as_path(), &pool, &mounts, &machine);
        assert_eq!(removed, 1, "{case}: only the gone slot goes");
        assert!(
            home.join(format!("{kept}.claim.1")).exists(),
            "{case}: the claim stays"
        );
        assert!(
            home.join(format!("{kept}{RETIRED_MOUNT_SUFFIX}")).exists(),
            "{case}: the receipt stays"
        );
        assert!(
            !home.join(format!("{gone}.claim.1")).exists(),
            "{case}: the gone claim goes"
        );
        assert!(
            !home.join(format!("{gone}{RETIRED_MOUNT_SUFFIX}")).exists(),
            "{case}: the gone receipt goes"
        );
        remove(root.as_path());
    }
}

/// A receipt whose boot and checkout mount still match stays while the slot's
/// released claim goes;
/// after either differs,
/// the receipt goes too.
#[test]
fn a_receipt_stays_while_its_boot_and_checkout_mount_still_match() {
    for (case, receipt_boot, receipt_checkout) in [
        ("same", MACHINE_BOOT, MACHINE_CHECKOUT_MOUNT),
        ("older-boot", OLD_BOOT, MACHINE_CHECKOUT_MOUNT),
        ("older-checkout", MACHINE_BOOT, OLD_CHECKOUT_MOUNT),
    ] {
        let root: PathBuf = fixture(format!("record-sweep-receipt-{case}").as_str());
        let common: PathBuf = root.join(".git");
        let home: PathBuf = home_folder(common.as_path());
        std::fs::create_dir_all(home.as_path()).expect("the record folder");
        let slot: &str = "receipt-slot";
        let slot_path: PathBuf = root.join(".claude").join("worktrees").join(slot);
        release_a_claim(home.as_path(), slot);
        plant_receipt(
            home.as_path(),
            slot,
            receipt_boot,
            receipt_checkout,
            slot_path.as_path(),
        );
        let machine: MachineFacts = machine();
        let removed: usize = sweep_settled_worktree_clone_records(
            common.as_path(),
            &empty_pool(),
            &no_mounts(),
            &machine,
        );
        assert_eq!(removed, 1, "{case}: the slot's claim went");
        let prefix: std::ffi::OsString = claim_prefix(slot);
        assert_eq!(
            generations(home.as_path(), prefix.as_os_str()).expect("claims list"),
            Vec::<u64>::new(),
            "{case}: the released claim went"
        );
        assert_eq!(
            home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}")).exists(),
            case == "same",
            "{case}: the receipt stays only while its question can be asked"
        );
        remove(root.as_path());
    }
}

/// A live holder keeps its record,
/// refuses a new claimant during collection,
/// and after it releases the collection removes the slot's claim and receipt.
#[test]
fn a_live_holder_refuses_a_new_claim_while_the_collection_runs() {
    let root: PathBuf = fixture("record-sweep-live-holder");
    let common: PathBuf = root.join(".git");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let slot: &str = "held-slot";
    let slot_path: PathBuf = root.join(".claude").join("worktrees").join(slot);
    let prefix: std::ffi::OsString = claim_prefix(slot);
    let mut holder: OwnerClaim =
        match take_claim(home.as_path(), prefix.as_os_str()).expect("the first claim") {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => panic!("the slot started free, found {owner:?}"),
        };
    plant_receipt(
        home.as_path(),
        slot,
        OLD_BOOT,
        OLD_CHECKOUT_MOUNT,
        slot_path.as_path(),
    );
    let machine: MachineFacts = machine();
    assert_eq!(
        sweep_settled_worktree_clone_records(
            common.as_path(),
            &empty_pool(),
            &no_mounts(),
            &machine
        ),
        0,
        "a live holder keeps the slot"
    );
    let refused = take_claim(home.as_path(), prefix.as_os_str());
    let ClaimOutcome::Busy(owner) = refused.expect("the second claim answers") else {
        panic!("the live holder must refuse the second claimant");
    };
    assert_eq!(owner.pid, i64::from(std::process::id()));
    assert!(
        home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}")).exists(),
        "the receipt stays while the holder lives"
    );
    holder.release().expect("the holder releases");
    drop(holder);
    assert_eq!(
        sweep_settled_worktree_clone_records(
            common.as_path(),
            &empty_pool(),
            &no_mounts(),
            &machine
        ),
        1,
        "the released slot's claim and receipt go"
    );
    assert_eq!(
        generations(home.as_path(), prefix.as_os_str()).expect("claims list"),
        Vec::<u64>::new()
    );
    assert!(!home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}")).exists());
    remove(root.as_path());
}

/// An old claimant that read the newest released generation before the
/// collection deleted the slot's files meets a new claimant after that
/// deletion;
/// the publication order leaves exactly one of them holding a claim.
#[test]
fn an_old_claimant_and_a_new_one_leave_only_one_owner_after_the_collection() {
    let root: PathBuf = fixture("record-sweep-stale-listing");
    let common: PathBuf = root.join(".git");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let slot: &str = "stale-slot";
    let slot_path: PathBuf = root.join(".claude").join("worktrees").join(slot);
    release_a_claim(home.as_path(), slot);
    plant_receipt(
        home.as_path(),
        slot,
        OLD_BOOT,
        OLD_CHECKOUT_MOUNT,
        slot_path.as_path(),
    );
    let prefix: std::ffi::OsString = claim_prefix(slot);
    let (reached_sender, reached_receiver) = std::sync::mpsc::channel::<()>();
    let (resume_sender, resume_receiver) = std::sync::mpsc::channel::<()>();
    let thread_home: PathBuf = home.clone();
    let thread_prefix: std::ffi::OsString = prefix.clone();
    let old_claimant = std::thread::spawn(move || {
        let mut first_time: bool = true;
        let mut hold = || {
            if first_time {
                first_time = false;
                reached_sender
                    .send(())
                    .expect("the old claimant reached the seam");
                resume_receiver
                    .recv_timeout(PATIENCE)
                    .expect("the old claimant resumed");
            }
        };
        let mut nothing_listing = || {};
        let mut nothing_publishing = || {};
        return take_claim_with_purpose_seamed(
            thread_home.as_path(),
            thread_prefix.as_os_str(),
            ClaimPurpose::AnythingElse,
            &mut nothing_listing,
            &mut nothing_publishing,
            &mut hold,
        );
    });
    reached_receiver
        .recv_timeout(PATIENCE)
        .expect("the old claimant paused after reading the released generation");
    let machine: MachineFacts = machine();
    assert_eq!(
        sweep_settled_worktree_clone_records(
            common.as_path(),
            &empty_pool(),
            &no_mounts(),
            &machine
        ),
        1,
        "the collection clears the released slot"
    );
    let new_holder: OwnerClaim =
        match take_claim(home.as_path(), prefix.as_os_str()).expect("the new claimant answers") {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => panic!("the new claimant started free, found {owner:?}"),
        };
    resume_sender.send(()).expect("the old claimant resumes");
    let old_outcome = old_claimant.join().expect("the old claimant thread ends");
    let ClaimOutcome::Busy(owner) = old_outcome.expect("the old claimant answers") else {
        panic!("the old claimant must lose to the new holder");
    };
    assert_eq!(owner.pid, i64::from(std::process::id()));
    assert_eq!(
        generations(home.as_path(), prefix.as_os_str()).expect("claims list"),
        vec![1],
        "only the new holder's generation remains"
    );
    assert!(home.join(format!("{slot}.claim.1")).exists());
    drop(new_holder);
    remove(root.as_path());
}

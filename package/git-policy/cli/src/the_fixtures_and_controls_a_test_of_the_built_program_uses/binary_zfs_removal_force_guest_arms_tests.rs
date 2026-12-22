//! What:
//!  The three arms of the forced removal that need a real pool and a real mount:
//!  a clone an interrupted removal left on the staging folder,
//!  the forced run's live proof and its snapshot batch,
//!  and a clone the wrapper cannot prove.
//! Why:
//!  Each is a fact only a kernel and a pool answer:
//!  a dataset cannot be destroyed while it is mounted,
//!  a snapshot goes before the head that holds it,
//!  and a reused dataset name answers a GUID the add's record did not record.
//!  The host controls answer every seam with a scripted value,
//!  so only these arms show what a person's command does to the guest's own datasets,
//!  and each reads the pool and the records after the command rather than the command's words alone.
//!  They run where `CLI_GIT_ZFS_REMOVAL_FORCE_GUEST` names the guest,
//!  printing `SKIP` everywhere else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = arm.wrapperGit(['worktree', 'remove', '--force', '--force', shown(arm.place.slot)]);
//! expect(said).toContain('two forces were given, so this removal destroyed the dataset');
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    OWN_SNAPSHOT_PREFIX,
    SLOT,
    in_the_guest,
    shown,
};
use super::zfs_removal_force_guest_records::the_record_home;
use super::zfs_sweep_guest::{
    DESIRED_STATE,
    NONCE,
    ORIGIN_PREFIX,
    command_ok,
    mount_request,
    mount_the_clone_where_no_service_has_a_copy,
    zfs,
    zfs_ok,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::write_record;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::{
    LiveRemovalStagingFolder,
    RemovalStagingFolder,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The folder the handler files its receipts in,
/// which is the release's own `RESULTS_DIRECTORY`.
const THE_RECEIPTS_FOLDER: &str = "/run/git-worktree-clone-mount-results";

/// What:
///  Arm 1:
///  a clone an interrupted removal left mounted on its staging folder.
/// Why:
///  The project decided that one force unmounts such a clone there and then destroys it,
///  and that the forced run acts on the handler's own answer to the unmount it asks for,
///  so the arm first shows the pool refusing the destroy while the clone is mounted,
///  then the forced command's report and the pool's answer after the handler's receipt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = arm.wrapperGit(['worktree', 'remove', '--force', slot]);
/// expect(arm.mountsOfTheClone()).toEqual([]);
/// ```
#[test]
fn zfs_removal_force_guest_the_staging_folder_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(1);
    arm.attach_at_the_slot();
    // A removal writes its `unmount` intent on the clone before it asks the handler for anything, and an interrupted
    // one leaves that intent standing. The add's own `mount` request is what the fixture sets, and a sweep's turn reads
    // it as a request to attach, so leaving it there would have the sweeper put the clone back at its slot between this
    // arm's unmount and the removal's own later reads.
    zfs_ok(
        arm.sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}=v1:{NONCE}:unmount").as_str(),
            arm.clone.as_str(),
        ],
    );
    arm.snapshot(format!("{OWN_SNAPSHOT_PREFIX}a").as_str());
    let name: String = staging_folder_name(arm.clone_guid);
    let (staging, cache): (PathBuf, std::fs::File) = the_staging_folder(&arm, name.as_str());
    let staging_file: std::fs::File =
        std::fs::File::open(staging.as_path()).expect("the staging folder opens");
    let identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&staging_file).expect("the staging folder's identity reads");
    let (handle_type, handle): (i32, Vec<u8>) = LiveStagingCalls
        .name_handle(&staging_file)
        .expect("the kernel names the staging folder by a handle");
    let (namespace_device, namespace_inode): (u64, u64) = LiveStagingCalls
        .namespace_pair()
        .expect("this process's mount namespace reads");
    let boot: String = std::fs::read_to_string(BOOT_ID_PATH)
        .expect("the guest's boot identifier reads")
        .trim()
        .to_string();
    // The record is written before the bind, as the handler's own turn writes it.
    let record: StagedFolderRecord = StagedFolderRecord {
        component: name.clone(),
        dataset: arm.clone.clone(),
        guid: arm.clone_guid,
        identity,
        handle_type,
        handle,
        nonce: String::from(NONCE),
        namespace_device,
        namespace_inode,
        boot,
    };
    write_record(&cache, &record).expect("the staged-folder record is written");
    let bind: std::fs::File = LiveStagingCalls
        .bind_the_folder(&staging_file, &cache, OsStr::new(name.as_str()))
        .expect("the staging folder is bound onto the cache");
    LiveStagingCalls
        .make_private(&bind)
        .expect("the bind is made private");
    // What: the checkout's mount is private while the clone is mounted and moved,
    //  and shared again afterwards.
    // Why:  only a release from before the checkout had to be shared leaves a clone on its staging folder,
    //  and the kernel moves no mount whose parent is shared (`man 2 mount`, `MS_MOVE`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mountTheCloneWhereNoServiceHasACopy(checkout, slot, clone); moveClone(slot, bind); run('mount', ['--make-shared', checkout]);
    // ```
    mount_the_clone_where_no_service_has_a_copy(
        arm.checkout.as_path(),
        arm.place.slot.as_path(),
        arm.clone.as_str(),
    );
    let slot_file: std::fs::File =
        std::fs::File::open(arm.place.slot.as_path()).expect("the slot opens");
    LiveStagingCalls
        .move_clone(&slot_file, &bind)
        .expect("the clone's mount is moved onto the staging folder");
    command_ok("mount", &["--make-shared", shown(arm.checkout.as_path())]);
    // Every descriptor this arm holds is released, because a descriptor on a mount holds that mount busy and the
    // handler's own unmount is what this arm is about.
    drop(slot_file);
    drop(bind);
    drop(staging_file);
    drop(cache);
    let rows: Vec<String> = arm.mounts_of_the_clone();
    assert_eq!(
        rows.len(),
        1,
        "the clone stands on the staging folder and nowhere else: {rows:?}"
    );
    // The two rows the handler's own branch choice reads, printed before the wrapper runs: a mount keeps its number when
    // it is moved, so a table read that ordered the folder's rows by number is what the receipt alone cannot show.
    for line in rows_at(
        &[staging.as_path(), arm.place.slot.as_path()],
        &[arm.clone.as_str(), format!("{}/cache", arm.pool).as_str()],
    ) {
        println!("REMOVAL-FORCE arm=1 before={line}");
    }
    // What the pool answers a destroy of a mounted dataset, measured on a throwaway dataset of this arm's own pool and
    // printed rather than asserted: this guest's OpenZFS discards a `mountpoint=legacy` mount when the dataset goes, and
    // a reading of this kernel is not a sentence this release promises.
    let probe_dataset: String = format!("{}/probe", arm.pool);
    zfs_ok(
        arm.sbin.as_str(),
        &["create", "-o", "mountpoint=legacy", probe_dataset.as_str()],
    );
    let probe_folder: PathBuf = arm.root.join("probe-mnt");
    std::fs::create_dir_all(probe_folder.as_path()).expect("the probe's folder is made");
    command_ok(
        "mount",
        &[
            "-t",
            "zfs",
            probe_dataset.as_str(),
            shown(probe_folder.as_path()),
        ],
    );
    let probe: (bool, String, String) = zfs(
        arm.sbin.as_str(),
        "zfs",
        &["destroy", "-r", probe_dataset.as_str()],
        None,
    );
    let still_mounted: bool = super::zfs_sweep_guest::mount_row(probe_folder.as_path()).is_some();
    println!(
        "REMOVAL-FORCE arm=1 pool-on-a-mounted-dataset destroyed={} row-left={still_mounted} said={}{}",
        probe.0,
        probe.1.trim(),
        probe.2.trim()
    );
    let sweeper: Child = arm.start_the_sweeper();
    let removed: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    // The wrapper's own sentence and the handler's own lines are printed before the assertion: a refusal's words are the
    // handler's, the wrapper prints only the outcome it read, and the lines say which reader of the staged record
    // refused.
    println!("REMOVAL-FORCE arm=1 said={said}");
    for line in handler_lines(arm.pool.as_str()) {
        println!("REMOVAL-FORCE arm=1 handler={line}");
    }
    for line in rows_at(
        &[staging.as_path(), arm.place.slot.as_path()],
        &[arm.clone.as_str(), format!("{}/cache", arm.pool).as_str()],
    ) {
        println!("REMOVAL-FORCE arm=1 after={line}");
    }
    // The handler's own receipt is printed before the assertion: a refusal's words are the handler's and the wrapper
    // prints only the outcome it read.
    println!(
        "REMOVAL-FORCE arm=1 receipt={}",
        the_receipt_of(arm.clone_guid)
    );
    assert_eq!(
        removed.status.code(),
        Some(0),
        "one force unmounts the clone there and destroys it: {said}"
    );
    // The report names the slot, not the path it stands at, which is the word a person types.
    assert!(
        said.contains(&format!(
            "the ZFS worktree clone at `{SLOT}` (dataset `{}`) is destroyed",
            arm.clone
        )),
        "the loss is printed in the same invocation: {said}"
    );
    assert!(
        said.contains(&format!(
            "destroyed snapshot {}@{OWN_SNAPSHOT_PREFIX}a",
            arm.clone
        )),
        "the clone's own snapshot went with it: {said}"
    );
    assert!(
        said.contains("the clone's head destroy answered and its absence is proved."),
        "the head went after the batch: {said}"
    );
    assert!(
        arm.mounts_of_the_clone().is_empty(),
        "the clone's mount is gone: {:?}",
        arm.mounts_of_the_clone()
    );
    assert!(
        mount_of_folder(staging.as_path()).is_none(),
        "the bind over the staging folder is gone too"
    );
    assert!(!arm.exists(arm.clone.as_str()), "the clone dataset is gone");
    let receipt: String = the_receipt_of(arm.clone_guid);
    assert!(
        receipt.contains("done") && receipt.contains("unmount"),
        "the handler's own receipt is the answer the forced run verified: {receipt}"
    );
    println!(
        "REMOVAL-FORCE arm=1 one-force=unmounted-there-then-destroyed receipt=done staging=gone"
    );
    arm.tear_down();
}

/// What:
///  Arm 2:
///  the forced run's live proof and its snapshot batch against a real clone.
/// Why:
///  The owner's answer makes a forced run destroy what the pool lists for its clone,
///  and the run that reaches the live proof is the one with two forces over a clone the wrapper cannot prove,
///  so the arm reuses the name its record holds,
///  reads the pool's own snapshot list before the command,
///  compares it,
///  in the pool's order,
///  with the names the report records as destroyed,
///  and then reads the pool after the head went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(destroyed).toEqual(poolSnapshotsBefore);
/// ```
#[test]
fn zfs_removal_force_guest_the_snapshot_batch_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(2);
    // The forced run whose proof is the live one is the run that cannot prove the clone: the name this arm's record
    // holds answers another object, and two forces destroy what the pool lists for that object.
    let again: String = format!(
        "{}@{ORIGIN_PREFIX}{NONCE}-batch",
        arm.place.checkout_dataset
    );
    zfs_ok(arm.sbin.as_str(), &["snapshot", again.as_str()]);
    zfs_ok(
        arm.sbin.as_str(),
        &["destroy", "-r", "-f", arm.clone.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &["clone", again.as_str(), arm.clone.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(NONCE)).as_str(),
            arm.clone.as_str(),
        ],
    );
    arm.attach_at_the_slot();
    arm.snapshot(format!("{OWN_SNAPSHOT_PREFIX}a").as_str());
    arm.snapshot(format!("{OWN_SNAPSHOT_PREFIX}b").as_str());
    let before: Vec<String> = arm.the_snapshots();
    assert_eq!(
        before,
        vec![
            format!("{OWN_SNAPSHOT_PREFIX}a"),
            format!("{OWN_SNAPSHOT_PREFIX}b")
        ],
        "the pool lists the clone's own snapshots before the run"
    );
    let sweeper: Child = arm.start_the_sweeper();
    let removed: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    println!("REMOVAL-FORCE arm=2 said={said}");
    assert_eq!(
        removed.status.code(),
        Some(0),
        "two forces prove the clone by the pool's own answer and destroy it: {said}"
    );
    assert!(
        said.contains("the record held `")
            && said.contains("` and the pool answered `")
            && said.contains("`"),
        "the live proof's line names both GUIDs: {said}"
    );
    let destroyed: Vec<String> = destroyed_in(&said);
    assert_eq!(
        destroyed, before,
        "every snapshot the pool listed is recorded as destroyed, in the pool's own order: {said}"
    );
    assert!(
        said.contains("the clone's head destroy answered and its absence is proved."),
        "the head went after the batch: {said}"
    );
    assert!(!arm.exists(arm.clone.as_str()), "the clone dataset is gone");
    assert!(
        arm.the_snapshots().is_empty(),
        "the pool lists no snapshot under the clone: {:?}",
        arm.the_snapshots()
    );
    assert_eq!(arm.plan_entries(), 0, "no plan stands after the removal");
    assert!(
        !the_record_home(arm.place.common.as_path())
            .join(binding_name(SLOT))
            .exists(),
        "the binding record went with the other records"
    );
    println!(
        "REMOVAL-FORCE arm=2 live-proof=pool-list snapshots-before={before:?} destroyed={destroyed:?} head=gone"
    );
    arm.tear_down();
}

/// What:
///  Arm 3:
///  a clone the wrapper cannot prove,
///  because the name its record holds answers another GUID.
/// Why:
///  The owner answered that two forces destroy the dataset the record names even
///  when the pool's answer does not match it,
///  and that nothing can prove afterwards which clone it was.
///  The arm makes the pool's answer differ from the record's by reusing the name the way a person or a script can,
///  and then reads both GUIDs out of the refusals and out of the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain(`the record held ${recorded} and the pool answered ${live}`);
/// ```
#[test]
fn zfs_removal_force_guest_a_clone_the_wrapper_cannot_prove_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(3);
    let recorded: DatasetGuid = arm.clone_guid;
    // The name the record holds is reused by another object: the record keeps its GUID and the pool answers a new one.
    let again: String = format!(
        "{}@{ORIGIN_PREFIX}{NONCE}-again",
        arm.place.checkout_dataset
    );
    zfs_ok(arm.sbin.as_str(), &["snapshot", again.as_str()]);
    zfs_ok(
        arm.sbin.as_str(),
        &["destroy", "-r", "-f", arm.clone.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &["clone", again.as_str(), arm.clone.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(NONCE)).as_str(),
            arm.clone.as_str(),
        ],
    );
    let live: DatasetGuid =
        super::zfs_slot_state_guest_fixture::guid_of(arm.sbin.as_str(), arm.clone.as_str());
    assert_ne!(
        recorded, live,
        "the pool answers another object under the name the record holds"
    );
    arm.attach_at_the_slot();
    arm.snapshot(format!("{OWN_SNAPSHOT_PREFIX}a").as_str());
    let snapshots: Vec<String> = arm.the_snapshots();
    let sweeper: Child = arm.start_the_sweeper();
    let none: std::process::Output =
        arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    let one: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    for (forces, answer) in [("none", &none), ("one", &one)] {
        let said: String = Arm::said(answer);
        assert_eq!(
            answer.status.code(),
            Some(1),
            "with {forces} force the clone cannot be proved and nothing is destroyed: {said}"
        );
        assert!(
            said.contains(&format!("the clone of the slot `{SLOT}` cannot be proved")),
            "the refusal says what it could not prove: {said}"
        );
        assert!(
            said.contains(recorded.file_name().as_str())
                && said.contains(live.file_name().as_str()),
            "the refusal names the record's GUID and the pool's: {said}"
        );
        assert!(
            said.contains(&format!("`git worktree remove --force --force -- {SLOT}`")),
            "the refusal names the two forces that pass it: {said}"
        );
        assert!(
            arm.exists(arm.clone.as_str()),
            "nothing was destroyed with {forces} force"
        );
        assert_eq!(
            arm.the_snapshots(),
            snapshots,
            "no snapshot went with {forces} force"
        );
        assert_eq!(arm.plan_entries(), 0, "no plan was written");
    }
    let two_forces_sweeper: Child = arm.start_the_sweeper();
    let two: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(two_forces_sweeper);
    let said: String = Arm::said(&two);
    assert_eq!(
        two.status.code(),
        Some(0),
        "two forces destroy the dataset the record names: {said}"
    );
    assert!(
        said.contains(&format!(
            "two forces were given, so this removal destroyed the dataset `{}`",
            arm.clone
        )),
        "the report names the dataset it destroyed: {said}"
    );
    assert!(
        said.contains(&format!(
            "the record held `{}` and the pool answered `{}`",
            recorded.file_name(),
            live.file_name()
        )),
        "the report names both GUIDs: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the dataset the record named is gone"
    );
    // What: the snapshot the live clone's `origin` property named went, and the checkout's own snapshot the add
    //  recorded still stands.
    // Why: the act names the snapshot from the pool's answer for the clone it destroyed, never from the slot's record,
    //  which is about another object when a name was reused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arm.exists(again)).toBe(false);
    // expect(arm.exists(theRecordsOrigin)).toBe(true);
    // ```
    let the_records_origin: String =
        format!("{}@{ORIGIN_PREFIX}{NONCE}", arm.place.checkout_dataset);
    assert!(
        said.contains(format!("the origin cleanup destroyed the snapshot `{again}`").as_str()),
        "the report names the snapshot the live clone was made from: {said}"
    );
    assert!(
        !arm.exists(again.as_str()),
        "the snapshot the live clone was made from is gone"
    );
    assert!(
        arm.exists(the_records_origin.as_str()),
        "the snapshot the add's record holds was never asked for and still stands"
    );
    println!(
        "REMOVAL-FORCE arm=3 refused=none-and-one destroyed=two recorded-guid={} pool-guid={} destroyed-snapshots={snapshots:?}",
        recorded.file_name(),
        live.file_name()
    );
    println!("REMOVAL-FORCE arm=3 origin-of-the-live-clone=destroyed record-origin=standing");
    arm.tear_down();
}

/// What:
///  Arm 12:
///  a clone the wrapper cannot prove whose origin snapshot a second clone is still made from.
/// Why:
///  The owner answered on 2026-11-28 that the removal destroys that snapshot only
///  "when no other clone depends on it",
///  so this arm asks for the destroy with a second clone of that snapshot standing,
///  and reads that the snapshot stays,
///  that the report names it and the count that pins it,
///  and that the removal still ends as a removal of the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(arm.exists(shared)).toBe(true);
/// expect(said).toContain('1 other clone(s) are made from it');
/// ```
#[test]
fn zfs_removal_force_guest_a_reused_names_origin_another_clone_depends_on_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(12);
    let shared: String = format!(
        "{}@{ORIGIN_PREFIX}{NONCE}-shared",
        arm.place.checkout_dataset
    );
    zfs_ok(arm.sbin.as_str(), &["snapshot", shared.as_str()]);
    zfs_ok(
        arm.sbin.as_str(),
        &["destroy", "-r", "-f", arm.clone.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &["clone", shared.as_str(), arm.clone.as_str()],
    );
    let bystander: String = format!("{}/another-clone", the_container_of(&arm));
    zfs_ok(
        arm.sbin.as_str(),
        &["clone", shared.as_str(), bystander.as_str()],
    );
    zfs_ok(
        arm.sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}={}", mount_request(NONCE)).as_str(),
            arm.clone.as_str(),
        ],
    );
    arm.attach_at_the_slot();
    arm.snapshot(format!("{OWN_SNAPSHOT_PREFIX}a").as_str());
    let sweeper: Child = arm.start_the_sweeper();
    let two: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&two);
    println!("REMOVAL-FORCE arm=12 said={said}");
    assert_eq!(
        two.status.code(),
        Some(0),
        "two forces destroy the clone and leave the snapshot another clone is made from: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the dataset the record named is gone"
    );
    assert!(
        arm.exists(shared.as_str()),
        "the snapshot another clone is still made from stands"
    );
    assert!(
        said.contains(format!("the snapshot `{shared}`").as_str())
            && said.contains("is still there")
            && said.contains("it is still pinned")
            && said.contains("1 other clone(s) are made from it"),
        "the report names the snapshot and the count that pins it: {said}"
    );
    assert_eq!(arm.plan_entries(), 0, "no plan stands after the removal");
    println!(
        "REMOVAL-FORCE arm=12 origin-of-the-live-clone=standing another-clone-holds-it=yes report-names-it=yes"
    );
    arm.tear_down();
}

/// What:
///  The empty staging folder an interrupted removal of this clone left under the account's cache,
///  with its claim,
///  and the cache's own descriptor.
/// Why:
///  The handler's staged unmount opens the folder from the record's handle and unmounts what stands on it,
///  and the folder's name is the clone's GUID,
///  so the arm makes the folder the way a removal does.
///  The releases of 2026-12-13 to 2026-12-16 wrote a claim and could leave a clone on this folder,
///  and the root handler answers no unmount that neither a claim nor a plan stands for.
///  The cache dataset and its pin are the fixture's
///  (`binary_zfs_removal_force_guest_pool.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [staging, cache] = the_staging_folder(arm, stagingFolderName(guid));
/// ```
fn the_staging_folder(
    arm: &Arm,
    name: &str,
) -> (PathBuf, std::fs::File) {
    let interrupted: LiveRemovalStagingFolder = LiveRemovalStagingFolder::new();
    interrupted
        .make_the_folder(arm.clone_guid, arm.place.common.as_path(), NONCE)
        .expect("the interrupted removal makes its staging folder and its claim");
    // Dropping the attempt marks its claim ended, as the end of the removal that left this state did.
    drop(interrupted);
    let cache: std::fs::File = open_cache(Path::new("/root")).expect("the cache opens");
    let staging: PathBuf = PathBuf::from("/root/.cache").join(name);
    return (staging, cache);
}

/// The lines of one arm's handler log that say what the handler's own turn did about the staged folder,
/// which is the one answer a receipt's outcome word cannot carry.
///
/// Why:
///  The sweeper writes every line the handler says into the guest's shared folder,
///  and a run that reads only the receipt's outcome word cannot tell which reader of the staged record refused.
///  Only the lines a person needs are printed,
///  so an arm's log stays a page.
fn handler_lines(pool: &str) -> Vec<String> {
    let path: String = super::zfs_removal_force_guest_pool::the_sweeper_log(pool);
    let text: String = match std::fs::read_to_string(path.as_str()) {
        Ok(text) => text,
        Err(error) => return vec![format!("{path} could not be read: {error}")],
    };
    return text
        .lines()
        .filter(|line| {
            let lower: String = line.to_lowercase();
            return lower.contains("stag") || lower.contains("unmount");
        })
        .map(String::from)
        .collect();
}

/// What:
///  Every row of this process's mount table whose mount point is one of these paths or whose source is one of these
///  datasets,
///  as its number,
///  its parent's number,
///  its root and its source.
/// Why:
///  The handler chooses what to unmount from the mount a lookup of the folder's name lands on,
///  a mount keeps the number it was given when it is moved,
///  and a mount attached at its parent's root prints its mount point as `/` rather than as the path under it,
///  so the numbers,
///  the parent links and the sources are the facts a receipt cannot carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = rowsAt([staging, slot], [clone, 'pool/cache']);
/// ```
fn rows_at(
    paths: &[&Path],
    sources: &[&str],
) -> Vec<String> {
    let Ok(text): Result<String, std::io::Error> = std::fs::read_to_string("/proc/self/mountinfo")
    else {
        return vec![String::from("this process's mount table could not be read")];
    };
    let mut rows: Vec<String> = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // The optional fields come before the separator, so the filesystem type and the source stand after it.
        let Some(separator) = fields.iter().position(|field| return *field == "-") else {
            continue;
        };
        if fields.len() <= separator + 2 {
            continue;
        }
        let point: PathBuf = PathBuf::from(fields[4]);
        let named_here: bool = paths.iter().any(|path| return *path == point.as_path());
        let named_source: bool = sources.contains(&fields[separator + 2]);
        if !named_here && !named_source {
            continue;
        }
        rows.push(format!(
            "id {} parent {} root {} point {} type {} source {}",
            fields[0],
            fields[1],
            fields[3],
            fields[4],
            fields[separator + 1],
            fields[separator + 2]
        ));
    }
    return rows;
}

/// The one mount row whose mount point is this folder,
/// which is how an arm proves a bind left.
fn mount_of_folder(folder: &Path) -> Option<String> {
    return super::zfs_sweep_guest::mount_row(folder);
}

/// The clone container this arm's clone stands in,
/// which a bystander clone of the same snapshot is made in.
fn the_container_of(arm: &Arm) -> String {
    return arm
        .clone
        .rsplit_once('/')
        .map(|pair| return String::from(pair.0))
        .expect("the clone's name holds the container it stands in");
}

/// Every snapshot name a removal's report records as destroyed,
/// in its order.
fn destroyed_in(said: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in said.lines() {
        let Some(name) = line.strip_prefix("  destroyed snapshot ") else {
            continue;
        };
        let Some((_, snapshot)) = name.split_once('@') else {
            continue;
        };
        names.push(String::from(snapshot));
    }
    return names;
}

/// What:
///  The receipt the handler filed for one clone,
///  as the guest's own bytes.
/// Why:
///  The forced run verifies this answer before it destroys anything,
///  so the arm reads the file the handler wrote rather than trusting the wrapper's own sentence about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receipt = theReceiptOf(guid);
/// ```
fn the_receipt_of(guid: DatasetGuid) -> String {
    let path: PathBuf = Path::new(THE_RECEIPTS_FOLDER).join(guid.file_name());
    return std::fs::read_to_string(path.as_path()).unwrap_or_else(|error| {
        panic!(
            "the handler's receipt at {} reads ({error}); the folder holds {:?}",
            path.display(),
            std::fs::read_dir(THE_RECEIPTS_FOLDER).map(|entries| {
                return entries
                    .filter_map(|entry| return entry.ok())
                    .map(|entry| return entry.file_name())
                    .collect::<Vec<std::ffi::OsString>>();
            })
        )
    });
}

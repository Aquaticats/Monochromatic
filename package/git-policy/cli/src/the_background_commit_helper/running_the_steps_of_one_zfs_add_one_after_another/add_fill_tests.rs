//! Controls for the fill's own decisions:
//!  whether its restore still has to run,
//!  and the trash reading:
//!  no trash is none,
//!  one trash with its own record is the fill's,
//!  a recordless folder from a cut between folder and manifest blocks nothing,
//!  and a second exchange trash is told from the leave-out trash by the manifests.

use super::the_restore_still_runs;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_at,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::the_trash_of_a_filled_clone;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::leave_out_the_clone;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_restore::restore_the_clone;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_origin_records::publish_left_out_changes;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    Capture,
    CaptureInput,
    CapturedIndex,
    capture_the_source,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::publish_marker;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::publish_origin_proof;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    index_for_the_fill,
    pending_stands,
    published_stands,
    write_the_private_index,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::plan_to;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    passed,
};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;
use std::sync::Arc;

/// What:
///  The restore runs while the private index stands and stops as soon as the publication took that name away.
/// Why:
///  A restore pointed at a private name that the publication removed would read an empty index,
///  so the state the publication leaves must be told from the one before it.
///  The exchange is past the restore for the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRestoreStillRuns(admin, clone, false)).toBe(true); // index.pending stands
/// expect(theRestoreStillRuns(admin, clone, false)).toBe(false); // index published
/// ```
#[test]
fn the_restore_stops_once_the_publication_took_the_private_name() {
    let root: PathBuf = fixture("fill-restore-guard");
    let admin: PathBuf = root.join("registration");
    let clone: PathBuf = root.join("clone");
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    std::fs::create_dir_all(clone.join(".git")).expect("the copied administration");
    // Before the fill writes anything: the copied `.git` stands and no index does.
    assert!(
        the_restore_still_runs(admin.as_path(), clone.as_path(), false),
        "the copied administration is the state before the private index"
    );
    std::fs::write(
        admin.join(crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME),
        b"index",
    )
    .expect("the private index");
    assert!(
        the_restore_still_runs(admin.as_path(), clone.as_path(), false),
        "the private name stands, so the restore runs"
    );
    std::fs::rename(
        admin.join(crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME),
        admin.join(crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::INDEX_NAME),
    )
    .expect("the publication");
    assert!(
        !the_restore_still_runs(admin.as_path(), clone.as_path(), false),
        "the publication removed the private name, so the restore is behind the fill"
    );
    assert!(
        !the_restore_still_runs(admin.as_path(), clone.as_path(), true),
        "an add resumed after the exchange is past the restore"
    );
    remove(root.as_path());
}

/// A clone root with a trash place.
fn a_clone_root(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    std::fs::create_dir_all(root.join(TRASH_PARENT)).expect("the trash place");
    return root;
}

/// Make one trash below the root and answer its name.
fn make_a_trash(
    root: &std::path::Path,
    fill: u8,
) -> String {
    let name: String = std::iter::repeat_n(format!("{fill:02x}"), 20).collect();
    assert!(is_trash_name(name.as_str()));
    let folder: PathBuf = root.join(TRASH_PARENT).join(name.as_str());
    std::fs::create_dir(folder.as_path()).expect("the trash");
    let parent: std::fs::File =
        std::fs::File::open(root.join(TRASH_PARENT)).expect("the parent opens");
    let identity = identity_at(&parent, std::ffi::OsStr::new(name.as_str())).expect("the identity");
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity,
        entries: Vec::new(),
        kept: false,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    worktree_trash_own_manifest::write(root, &manifest).expect("the manifest");
    return name;
}

#[test]
fn a_clone_with_no_trash_answers_none() {
    let root: PathBuf = a_clone_root("fill-no-trash");
    assert_eq!(
        the_trash_of_a_filled_clone(root.as_path()).expect("no trash is no refusal"),
        None
    );
    remove(root.as_path());
}

#[test]
fn a_trash_with_its_own_record_is_the_fill_s() {
    let root: PathBuf = a_clone_root("fill-one-trash");
    let name: String = make_a_trash(root.as_path(), 0xab);
    let found: TrashManifest = the_trash_of_a_filled_clone(root.as_path())
        .expect("the record reads")
        .expect("one trash stands");
    assert_eq!(found.name, name);
    remove(root.as_path());
}

/// A trash below the root holding `entries_count` entries and recording copied Git administration when `copied`.
/// Why:
///  The controls of the manifests' decision need manifests of both shapes the add can leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = makeATrashWithRecord(root, 0x22, 0, someCopiedId);
/// ```
fn make_a_trash_with_record(
    root: &std::path::Path,
    fill: u8,
    entries_count: usize,
    copied: Option<ObjectId>,
) -> String {
    let name: String = std::iter::repeat_n(format!("{fill:02x}"), 20).collect();
    assert!(is_trash_name(name.as_str()));
    let folder: PathBuf = root.join(TRASH_PARENT).join(name.as_str());
    std::fs::create_dir(folder.as_path()).expect("the trash");
    let parent: std::fs::File =
        std::fs::File::open(root.join(TRASH_PARENT)).expect("the parent opens");
    let identity = identity_at(&parent, std::ffi::OsStr::new(name.as_str())).expect("the identity");
    let entries: Vec<ObjectId> = (0..entries_count)
        .map(|index: usize| {
            return ObjectId {
                device: 1,
                inode: 2 + index as u64,
                birth: None,
            };
        })
        .collect();
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity,
        entries,
        kept: true,
        copied_git: copied,
        inherited: 0,
        written_indices: Box::default(),
    };
    worktree_trash_own_manifest::write(root, &manifest).expect("the manifest");
    return name;
}

/// A cut between folder and manifest leaves a trash folder with no record,
///  and it blocks nothing.
/// Why:
///  The folder of a trash made before its manifest was written proves nothing,
///  so the add decides from the manifests what is its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createTrashFolder(root, 'cd...'); expect(theTrashOfAFilledClone(root)).toBeUndefined();
/// ```
#[test]
fn a_cut_between_folder_and_manifest_blocks_no_trash_read() {
    let root: PathBuf = a_clone_root("fill-cut-folder-manifest");
    let cut: String = std::iter::repeat_n(String::from("cd"), 20).collect();
    std::fs::create_dir(root.join(TRASH_PARENT).join(cut.as_str()))
        .expect("the folder of a trash cut before its manifest");
    assert_eq!(
        the_trash_of_a_filled_clone(root.as_path()).expect("a recordless folder blocks nothing"),
        None,
        "no manifest names a trash of this add"
    );
    let own: String = make_a_trash_with_record(root.as_path(), 0x11, 1, None);
    let found: TrashManifest = the_trash_of_a_filled_clone(root.as_path())
        .expect("the recordless folder blocks nothing")
        .expect("the recorded trash is the add's own");
    assert_eq!(found.name, own);
    remove(root.as_path());
}

/// Two trash manifests are told apart by what they record.
/// Why:
///  A release that made an exchange trash beside the leave-out trash left two manifests;
///  the one that records the copied Git administration is the add's own for the exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// makeATrashWithRecord(root, 0x11, 2, undefined);
/// const exchange = makeATrashWithRecord(root, 0x22, 0, someCopiedId);
/// expect(theTrashOfAFilledClone(root)?.name).toBe(exchange);
/// ```
#[test]
fn a_second_trash_is_told_apart_by_its_manifest() {
    let root: PathBuf = a_clone_root("fill-two-trash-manifests");
    make_a_trash_with_record(root.as_path(), 0x11, 2, None);
    let exchange: String = make_a_trash_with_record(
        root.as_path(),
        0x22,
        0,
        Some(ObjectId {
            device: 1,
            inode: 9,
            birth: None,
        }),
    );
    let found: TrashManifest = the_trash_of_a_filled_clone(root.as_path())
        .expect("two trashes are no refusal")
        .expect("the add's own trash stands");
    assert_eq!(
        found.name, exchange,
        "the trash recording the copied administration is the add's own for the exchange"
    );
    assert!(found.copied_git.is_some());
    remove(root.as_path());
}

/// A clone's leave-out manifest is marked as kept until its worktree is removed,
/// while no manifest stays none.
#[test]
fn a_clones_leave_out_marks_its_trash_kept() {
    let root: PathBuf = a_clone_root("fill-kept-trash");
    let name: String = make_a_trash(root.as_path(), 0xcd);
    let manifest: TrashManifest = the_trash_of_a_filled_clone(root.as_path())
        .expect("the record reads")
        .expect("one trash stands");
    assert!(
        !manifest.kept,
        "a manifest written by the fixture itself is not marked kept"
    );
    let marked_option: Option<TrashManifest> =
        super::super::add_fill_leave_outs::a_clones_trash(Some(manifest));
    let mut marked: TrashManifest = marked_option.expect("one trash");
    assert!(marked.kept);
    marked.entries = vec![
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId {
            device: 1,
            inode: 2,
            birth: None,
        },
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId {
            device: 1,
            inode: 3,
            birth: None,
        },
    ];
    marked.inherited = 1;
    assert_eq!(
        marked.removal_targets().len(),
        1,
        "a clone's own entry stays while the inherited one is emptied"
    );
    assert_eq!(
        marked.removal_targets()[0].0,
        crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name(0)
    );
    assert_eq!(
        super::super::add_fill_leave_outs::a_clones_trash(None),
        None
    );
    assert_eq!(name.len(), 40);
    remove(root.as_path());
}

/// What:
///  A ZFS add's leave-out moves an earlier add's trash the source carried into this add's trash,
///  as the snapshot add does.
/// Why:
///   The ZFS route sets its clone root aside through the same leave-out;
/// a trash the source carried and its manifest proves is moved into the clone's trash,
/// counted as inherited so the service empties it while the clone's own entries stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantProvedTrash(source); plantProvedTrash(clone); const manifest = leaveOutTheClone(input); expect(!existsSync(join(clone, TRASH_PARENT, old))).toBe(true); expect(manifest.inherited).toBeGreaterThan(0);
/// ```
#[test]
fn a_clones_leave_out_moves_an_earlier_adds_trash_the_source_carried() {
    let root: PathBuf = fixture("fill-inherited-trash");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".git/info/exclude"), b".claude/\n")
        .expect("the trash place is ignored");
    std::fs::write(repo.join("plain.txt"), b"plain\n").expect("the tracked file");
    git(repo.as_path(), &["add", "--", "plain.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=plain"]);
    let head: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let common_dir: PathBuf = repo.join(".git");
    let earlier: String = "ab".repeat(20);
    let clone: PathBuf = root.join("slot");
    let source_trash: PathBuf = repo.join(TRASH_PARENT).join(earlier.as_str());
    let clone_trash: PathBuf = clone.join(TRASH_PARENT).join(earlier.as_str());
    for trash in [source_trash.as_path(), clone_trash.as_path()] {
        std::fs::create_dir_all(trash.join("d0")).expect("the earlier trash entry");
        std::fs::write(trash.join("d0/payload"), b"left out\n").expect("the entry's file");
    }
    let parent: std::fs::File =
        std::fs::File::open(clone.join(TRASH_PARENT)).expect("the trash parent");
    let trash_identity: ObjectId =
        identity_at(&parent, OsStr::new(earlier.as_str())).expect("the earlier trash's identity");
    let manifest: TrashManifest = TrashManifest {
        name: earlier.clone(),
        trash: trash_identity,
        entries: Vec::new(),
        kept: false,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    worktree_trash_own_manifest::write(clone.as_path(), &manifest)
        .expect("the earlier trash says what it is");
    let index_bytes: Vec<u8> = std::fs::read(common_dir.join("index")).expect("the index");
    let repo_config =
        read_config_snapshot(&git_context(), repo.as_path()).expect("the configuration");
    let source: SnapshotSource = SnapshotSource {
        root: repo.clone(),
        git_dir: common_dir.clone(),
        common_dir: common_dir.clone(),
        clean: CleanSource {
            head_commit: head.clone(),
            head_tree: Vec::new(),
            tracked: 1,
            index_seconds: 0,
            hash_length: 20,
            attribute_blobs: Vec::new(),
            index_bytes,
        },
        nested: Vec::new(),
        config: repo_config,
        trash_ignored: true,
        left_out_candidates: None,
        dirty: None,
    };
    let plan = plan_to(clone.clone());
    let nonce: RequestNonce =
        RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("the nonce");
    let capture: Capture = Capture {
        nonce: nonce.clone(),
        repository: Vec::new(),
        source: Vec::new(),
        checkout_guid: DatasetGuid::parse("1").expect("the guid"),
        index: CapturedIndex {
            size: 0,
            mtime: (0, 0),
            digest: [0; 32],
        },
        head: String::new(),
        source_head: String::new(),
        entries: Vec::new(),
        digests: Vec::new(),
    };
    let context = git_context();
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = FillInput {
        source: &source,
        plan: &plan,
        slot: "slot",
        clone_root: clone.as_path(),
        inherited_from: &[],
        common_dir: common_dir.as_path(),
        capture: &capture,
        hash_length: 20,
        pointer: b"",
        nonce: &nonce,
        home: root.as_path(),
        admin_path: root.as_path(),
        context: &context,
        real_git: context.real_git.as_path(),
        overlay: context.overlay.as_slice(),
        quiet: true,
        stops: &stops,
    };
    let finished: Option<TrashManifest> =
        leave_out_the_clone(&input, Arc::new(PackageLeaveOuts::none()))
            .expect("the ZFS leave-out runs");
    assert!(
        !clone.join(TRASH_PARENT).join(&earlier).exists(),
        "the earlier trash is not carried in the clone as itself"
    );
    let of_this_add: TrashManifest = finished.expect("the leave-out made a trash");
    assert!(
        of_this_add.inherited > 0,
        "what the earlier trash held was moved into this clone's trash, counted as inherited"
    );
    remove(root.as_path());
}

/// The variable marking the child that runs a repeated add for its parent control.
const REPEATED_SCENARIO_VARIABLE: &str = "CLI_GIT_ADD_FILL_REPEATED_SCENARIO";
/// The scenario without a person's write between the cuts.
const SCENARIO_CLEAN: &str = "clean";
/// The scenario with a person's write between the cuts.
const SCENARIO_PERSON: &str = "person";
/// The scenario whose capture came from the origin snapshot and whose clone is written before the fill.
const SCENARIO_BEFORE_PROOF: &str = "before-proof";

/// The path libtest answers to for one test of this module.
/// Why:
///  The parent starts this module's child test by the path libtest matches with `--exact`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = childPathOf('child_repeats_an_add_cut_after_leave_outs_and_after_restore');
/// ```
fn child_path_of(name: &str) -> String {
    let module: &str = module_path!();
    return format!(
        "{}::{name}",
        module
            .split_once("::")
            .map_or(module, |(_, rest)| return rest)
    );
}

/// What:
///  A child runs an add cut after its leave-outs,
///  repeats it and cuts it after its restore,
///  then repeats it to its end and prints the trash,
///  pointer and worktree state.
/// Why:
///  The fill writes its set-aside lines on the process's standard error,
///  which a threaded test does not own;
///  the child gives the parent those lines to read.
///  With `SCENARIO_PERSON` a person writes the tracked file between the cuts.
///  With `SCENARIO_BEFORE_PROOF` the capture names the origin snapshot mount and the clone is written before the fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!env.CLI_GIT_ADD_FILL_REPEATED_SCENARIO) return;
/// // cut after leave-outs, repeat, cut after restore, repeat
/// println('REPEATED_TRASH dirs=... manifests=... entries=...');
/// ```
#[test]
fn child_repeats_an_add_cut_after_leave_outs_and_after_restore() {
    let Some(scenario) = std::env::var_os(REPEATED_SCENARIO_VARIABLE) else {
        return;
    };
    let person: bool = scenario.to_string_lossy() == SCENARIO_PERSON;
    let before_proof: bool = scenario.to_string_lossy() == SCENARIO_BEFORE_PROOF;
    let root: PathBuf = fixture("add-fill-repeated-add");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".git/info/exclude"), b".claude/\n")
        .expect("the trash place is ignored");
    let plain: &[u8] = b"plain\n";
    std::fs::write(repo.join("plain.txt"), plain).expect("the tracked file");
    git(repo.as_path(), &["add", "--", "plain.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=plain"]);
    let head: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let edited: &[u8] = b"edited in the source checkout\n";
    std::fs::write(repo.join("plain.txt"), edited).expect("the uncommitted edit");
    let slot: PathBuf = root.join("topic");
    let slot_text: &str = slot.to_str().expect("a text slot path");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            slot_text,
        ],
    );
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the saved pointer");
    std::fs::remove_file(slot.join(".git")).expect("the pointer file goes from the copied slot");
    std::fs::create_dir_all(slot.join(".git")).expect("the copied administration directory");
    std::fs::create_dir_all(slot.join("pkg/.cache")).expect("the cache folder");
    std::fs::write(slot.join("pkg/.cache/cached.txt"), b"cached\n").expect("the cached file");
    std::fs::write(slot.join("plain.txt"), edited).expect("the clone's edited file");
    let common_dir: PathBuf = repo.join(".git");
    let admin_path: PathBuf = common_dir.join("worktrees").join("topic");
    let index_bytes: Vec<u8> = std::fs::read(common_dir.join("index")).expect("the index");
    std::fs::write(slot.join(".git/index"), index_bytes.as_slice()).expect("the copied index");
    let index_meta: std::fs::Metadata =
        std::fs::metadata(common_dir.join("index")).expect("the index metadata");
    let nonce: RequestNonce =
        RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("the nonce");
    let capture_input: CaptureInput<'_> = CaptureInput {
        source_root: slot.as_path(),
        repository: common_dir.as_path(),
        index_bytes: index_bytes.as_slice(),
        index_mtime: (index_meta.mtime(), index_meta.mtime_nsec() as u32),
        hash_length: 20,
        nonce: &nonce,
        head: head.clone(),
        source_head: head.clone(),
        checkout_guid: DatasetGuid::parse("1").expect("the guid"),
    };
    let mut capture: Capture = capture_the_source(&capture_input).expect("the capture");
    if before_proof {
        capture.source = origin_snapshot_mount_path(nonce.as_str())
            .as_os_str()
            .as_bytes()
            .to_vec();
    }
    let repo_config =
        read_config_snapshot(&git_context(), repo.as_path()).expect("the configuration");
    let source: SnapshotSource = SnapshotSource {
        root: repo.clone(),
        git_dir: common_dir.clone(),
        common_dir: common_dir.clone(),
        clean: CleanSource {
            head_commit: head.clone(),
            head_tree: Vec::new(),
            tracked: 1,
            index_seconds: 0,
            hash_length: 20,
            attribute_blobs: Vec::new(),
            index_bytes: index_bytes.clone(),
        },
        nested: Vec::new(),
        config: repo_config,
        trash_ignored: true,
        left_out_candidates: None,
        dirty: None,
    };
    let plan = plan_to(slot.clone());
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    if !before_proof {
        let home_file: std::fs::File = open_root(home.as_path()).expect("the home opens");
        publish_marker(&home_file, "topic", &nonce).expect("the marker");
    }
    publish_origin_proof(home.as_path(), "topic", &nonce, "pool/clone@origin")
        .expect("the origin proof");
    let context = git_context();
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = FillInput {
        source: &source,
        plan: &plan,
        slot: "topic",
        clone_root: slot.as_path(),
        inherited_from: &[],
        common_dir: common_dir.as_path(),
        capture: &capture,
        hash_length: 20,
        pointer: pointer.as_slice(),
        nonce: &nonce,
        home: home.as_path(),
        admin_path: admin_path.as_path(),
        context: &context,
        real_git: context.real_git.as_path(),
        overlay: context.overlay.as_slice(),
        quiet: true,
        stops: &stops,
    };
    if before_proof {
        std::fs::write(slot.join("plain.txt"), b"written before the proof\n")
            .expect("the writer's file");
        let finished = super::fill_the_clone(&input);
        let success: bool = finished.is_ok();
        let error: String = match finished {
            Ok(_) => String::new(),
            Err(reason) => reason,
        };
        println!("REPEATED_ADD success={success}");
        if !success {
            println!("REPEATED_ADD_ERROR {error}");
        }
        let plain_is_commit: bool =
            std::fs::read(slot.join("plain.txt")).ok().as_deref() == Some(plain);
        println!("REPEATED_PLAIN {plain_is_commit}");
        remove(root.as_path());
        return;
    }
    // Cut after the leave-outs: the first run leaves its trash and its record.
    let first = leave_out_the_clone(&input, Arc::new(PackageLeaveOuts::none()))
        .expect("the first leave-out");
    publish_left_out_changes(
        home.as_path(),
        "topic",
        &nonce,
        slot.as_path(),
        first.as_ref(),
    )
    .expect("the left-out record");
    // Repeat, and cut before the last record: the second run leaves the restore done.
    let second = leave_out_the_clone(&input, Arc::new(PackageLeaveOuts::none()))
        .expect("the repeated leave-out");
    publish_left_out_changes(
        home.as_path(),
        "topic",
        &nonce,
        slot.as_path(),
        second.as_ref(),
    )
    .expect("the repeated left-out record");
    if !published_stands(admin_path.as_path()) && !pending_stands(admin_path.as_path()) {
        let seed: Vec<u8> = std::fs::read(common_dir.join("index")).expect("the copied index");
        let bytes: Vec<u8> =
            index_for_the_fill(seed.as_slice(), 20).expect("the private index bytes");
        let admin: std::fs::File = open_root(admin_path.as_path()).expect("the registration opens");
        write_the_private_index(&admin, bytes.as_slice()).expect("the private index is written");
    }
    let _restored = restore_the_clone(&input, true, second).expect("the restore runs");
    if person {
        std::fs::write(slot.join("plain.txt"), b"a person wrote this\n")
            .expect("the person's file");
    }
    // Repeat to the end of the add.
    let finished = super::fill_the_clone(&input);
    let success: bool = finished.is_ok();
    let error: String = match finished {
        Ok(_) => String::new(),
        Err(reason) => reason,
    };
    let trash_parent: PathBuf = slot.join(TRASH_PARENT);
    let mut dirs: Vec<String> = std::fs::read_dir(trash_parent.as_path())
        .map(|listing| {
            return listing
                .flatten()
                .filter(|entry| return entry.path().is_dir())
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .collect();
        })
        .unwrap_or_default();
    dirs.sort();
    let mut manifests: usize = 0;
    let mut entries: usize = 0;
    for name in &dirs {
        if let Some(manifest) = worktree_trash_own_manifest::read(slot.as_path(), name.as_str()) {
            manifests += 1;
            entries += manifest.entries.len();
        }
    }
    let pointer_is_file: bool = std::fs::symlink_metadata(slot.join(".git"))
        .map(|meta| return meta.is_file())
        .unwrap_or(false);
    let plain_is_commit: bool =
        std::fs::read(slot.join("plain.txt")).ok().as_deref() == Some(plain);
    println!("REPEATED_ADD success={success}");
    if !success {
        println!("REPEATED_ADD_ERROR {error}");
    }
    println!(
        "REPEATED_TRASH dirs={} manifests={manifests} entries={entries}",
        dirs.len()
    );
    println!("REPEATED_POINTER {pointer_is_file}");
    println!("REPEATED_PLAIN {plain_is_commit}");
    remove(root.as_path());
}

/// The output of the repeated-add child for one scenario.
/// Why:
///  Both controls start the same child and read its lines and standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = repeatedChildOutput('clean');
/// ```
fn repeated_child_output(scenario: &str) -> std::process::Output {
    let path: String = child_path_of("child_repeats_an_add_cut_after_leave_outs_and_after_restore");
    return passed(ChildTest {
        exact_test: path.as_str(),
        environment: &[(REPEATED_SCENARIO_VARIABLE, OsStr::new(scenario))],
        ..ChildTest::default()
    });
}

/// A repeated add cut after its leave-outs and after its restore ends with one trash and no line about restored files.
/// Why:
///  The repeat must take up the manifest's entries and go on,
///  and the restore's own tracked files are nobody's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = repeatedChildOutput('clean'); expect(output.stdout).toContain('REPEATED_TRASH dirs=1 manifests=1 entries=1');
/// ```
#[test]
fn a_repeated_add_cut_after_leave_outs_and_after_restore_ends_with_one_trash() {
    let output: std::process::Output = repeated_child_output(SCENARIO_CLEAN);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let has = |line: &str| {
        return stdout
            .lines()
            .any(|said| return said == line || said.ends_with(line));
    };
    assert!(
        has("REPEATED_ADD success=true"),
        "the add ended well: {stdout}\n{stderr}"
    );
    assert!(
        has("REPEATED_TRASH dirs=1 manifests=1 entries=1"),
        "one trash holds only the leave-out's entry: {stdout}\n{stderr}"
    );
    assert!(
        has("REPEATED_POINTER true"),
        "the slot holds the pointer file: {stdout}"
    );
    assert!(
        has("REPEATED_PLAIN true"),
        "the worktree holds the commit's file: {stdout}"
    );
    assert!(
        !stderr.contains("was written while the worktree was still being made"),
        "no line about files nobody wrote: {stderr}"
    );
    assert!(
        !stderr.contains("yours is at"),
        "no set-aside notice for a restored file: {stderr}"
    );
}

/// A clone whose capture came from the origin snapshot is filled without the frozen proof comparing it.
/// Why:
///  The clone holds the snapshot's blocks,
/// so a writer's file is kept by the fill's own steps
///  and the proof walk would only refuse it and make the add wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = repeatedChildOutput('before-proof'); expect(output.stdout).toContain('REPEATED_ADD success=true');
/// ```
#[test]
fn a_clone_whose_capture_was_read_from_its_snapshot_is_not_compared_with_it() {
    let output: std::process::Output = repeated_child_output(SCENARIO_BEFORE_PROOF);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let has = |line: &str| {
        return stdout
            .lines()
            .any(|said| return said == line || said.ends_with(line));
    };
    assert!(
        has("REPEATED_ADD success=true"),
        "the add ended well: {stdout}\n{stderr}"
    );
    assert!(
        has("REPEATED_PLAIN true"),
        "the commit's file stands in the worktree: {stdout}\n{stderr}"
    );
    assert!(
        !stderr.contains("the frozen proof refused"),
        "the proof did not refuse the snapshot's clone: {stderr}"
    );
}

/// A resumed add still sets aside and names a file a person wrote between the cuts.
/// Why:
///  Telling the restore's own files apart must keep a person's write kept and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = repeatedChildOutput('person'); expect(output.stderr).toContain('plain.txt was written while the worktree was still being made');
/// ```
#[test]
fn a_resumed_add_sets_aside_and_names_a_file_written_between_cuts() {
    let output: std::process::Output = repeated_child_output(SCENARIO_PERSON);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let has = |line: &str| {
        return stdout
            .lines()
            .any(|said| return said == line || said.ends_with(line));
    };
    assert!(
        has("REPEATED_ADD success=true"),
        "the add ended well: {stdout}\n{stderr}"
    );
    assert!(
        has("REPEATED_TRASH dirs=1 manifests=1 entries=2"),
        "one trash holds the leave-out's entry and the person's file: {stdout}\n{stderr}"
    );
    assert!(
        has("REPEATED_PLAIN true"),
        "the commit's file stands in the worktree: {stdout}"
    );
    assert!(
        stderr.contains("plain.txt was written while the worktree was still being made"),
        "the person's file is named: {stderr}"
    );
    assert!(
        stderr.contains("yours is at"),
        "the notice gives where it is: {stderr}"
    );
}

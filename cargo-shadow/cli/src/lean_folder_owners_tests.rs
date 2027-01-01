//! What:
//! The controls of which workspace a build folder belongs to,
//! and of the folders of gone workspaces going before their day is over.
//! Why:
//! Each removal here is of a folder built moments ago,
//! so every control shows one folder that goes beside one that has to stay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the folders of gone workspaces', () => { /* ... */ })
//! ```

/// The learning of which workspace each folder belongs to.
use super::{
    FolderOwners,
    LearnRequest,
    learn_folder_owners,
};
/// The step under test,
/// its request and what it answers.
use crate::lean_build_folders::{
    BackgroundRemovals,
    FolderCollection,
    FolderCollectionRequest,
    FolderVerdict,
    collect_build_folders,
};
/// The listing of the base.
use crate::lean_build_trees::list_trees;
/// The names Cargo gives a folder and the record of the workspace behind one.
use crate::lean_cargo_folder::{
    RECORDS_FOLDER,
    cargo_folder,
    cargo_folder_key,
    note_cargo_folder,
};
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The wall clock of the pass.
use crate::lean_identity::now_seconds;
/// The folder of a workspace under a toolchain.
use crate::lean_keyed_folder::keyed_build_dir;
/// The age bar and the free room bound.
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
};
/// The options of a run.
use crate::lean_run::{
    Mechanism,
    RunOptions,
};
/// The production entry of the step.
use crate::lean_run_folders::folder_report;
/// Fixtures of the lean tests.
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_tree,
    named,
    real_environment,
};
/// Scratch folders.
use crate::test_scratch::scratch;
/// A state directory of the test's own.
use crate::test_scratch::stated_state_directory;
/// Files,
/// paths,
/// programs and time.
use std::{
    ffi::OsString,
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
    },
    time::Duration,
};

/// A repository with one package of its own,
/// a build base beside it and a state directory.
struct Fixture {
    /// Keeps the scratch folder until the test ends.
    _root: tempfile::TempDir,
    /// The main checkout.
    repository: PathBuf,
    /// The build base.
    base: PathBuf,
    /// The state directory.
    state: stated_state_directory::Own,
}

/// What:
/// `fn write_manifest(checkout, package)` makes a package folder with a manifest and answers the manifest.
/// Why:
/// A workspace exists for these controls when its manifest does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeManifest(checkout: string, pkg: string): string
/// ```
fn write_manifest(
    checkout: &Path,
    package: &str,
) -> PathBuf {
    let folder: PathBuf = checkout.join("package").join("group").join(package);
    fs::create_dir_all(&folder).expect("package folder");
    let manifest: PathBuf = folder.join("Cargo.toml");
    fs::write(&manifest, "[workspace]\n").expect("manifest");
    return manifest;
}

/// A fixture with the package `kept` in the main checkout.
fn fixture() -> Fixture {
    let root: tempfile::TempDir = scratch();
    let top: PathBuf = fs::canonicalize(root.path()).expect("canonical scratch");
    let repository: PathBuf = top.join("repository");
    fs::create_dir_all(repository.join(".git/worktrees")).expect("git directory");
    write_manifest(&repository, "kept");
    // A folder that holds nothing answers as a file system that is not mounted does, so the worktrees folder holds a
    // file that stays when the last worktree goes.
    fs::create_dir_all(repository.join(".claude/worktrees")).expect("worktrees");
    fs::write(repository.join(".claude/worktrees/stays"), "").expect("marker");
    let base: PathBuf = top.join("base");
    fs::create_dir_all(&base).expect("base");
    return Fixture {
        _root: root,
        repository,
        base,
        state: stated_state_directory::own(),
    };
}

/// Registers a worktree of the fixture's repository,
/// as `git worktree add` leaves it.
fn add_worktree(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let worktree: PathBuf = fixture.repository.join(".claude/worktrees").join(name);
    let registration: PathBuf = fixture.repository.join(".git/worktrees").join(name);
    fs::create_dir_all(&registration).expect("registration");
    fs::create_dir_all(&worktree).expect("worktree");
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", registration.display()),
    )
    .expect("dot git");
    fs::write(registration.join("commondir"), "../..\n").expect("commondir");
    fs::write(
        registration.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()),
    )
    .expect("gitdir");
    return worktree;
}

/// Removes a worktree and its registration,
/// as `git worktree remove` does.
fn remove_worktree(
    fixture: &Fixture,
    name: &str,
) {
    fs::remove_dir_all(fixture.repository.join(".claude/worktrees").join(name)).expect("worktree");
    fs::remove_dir_all(fixture.repository.join(".git/worktrees").join(name)).expect("registration");
}

/// Makes the folder Cargo would name for a manifest.
fn cargo_tree(
    fixture: &Fixture,
    manifest: &Path,
) -> PathBuf {
    let folder: PathBuf = cargo_folder(&fixture.base, manifest);
    let relative: PathBuf = folder
        .strip_prefix(&fixture.base)
        .expect("below the base")
        .to_path_buf();
    return make_tree(&fixture.base, relative.to_str().expect("text"), None);
}

/// One real pass of the folder step,
/// waited for to its end.
fn pass(
    fixture: &Fixture,
    dry_run: bool,
) {
    let background: BackgroundRemovals = BackgroundRemovals::new();
    let options: RunOptions = RunOptions {
        dry_run,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(60),
        start: fixture.repository.clone(),
    };
    folder_report(
        &fixture.base,
        &options,
        &a_deadline_that_does_not_pass(),
        &real_environment(),
        &background,
        now_seconds(),
        None,
    );
    background.finish();
}

/// The step over the whole base with what was learned,
/// keeping its verdicts.
fn judge(
    fixture: &Fixture,
    owners: &FolderOwners,
    dry_run: bool,
) -> FolderCollection {
    let trees = list_trees(&fixture.base, &a_deadline_that_does_not_pass()).expect("listing");
    return collect_build_folders(
        FolderCollectionRequest {
            owners,
            base: &fixture.base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now: now_seconds(),
            drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
            free_room: Box::new(|| return Some(u64::MAX)),
            dry_run,
            deadline: &a_deadline_that_does_not_pass(),
            deleter: None,
        },
        &mut Vec::new(),
    );
}

/// Learns which workspace each folder of the base belongs to.
fn learn(fixture: &Fixture) -> FolderOwners {
    let trees = list_trees(&fixture.base, &a_deadline_that_does_not_pass()).expect("listing");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    return learn_folder_owners(LearnRequest {
        base: &fixture.base,
        trees: &trees,
        state: Some(fixture.state.directory()),
        start: &fixture.repository,
        dry_run: false,
        deadline: &deadline,
        now: now_seconds(),
    })
    .0;
}

#[test]
fn a_young_folder_of_a_removed_worktree_goes_in_the_next_pass_and_a_standing_ones_stays() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "gone-soon");
    let removed: PathBuf = cargo_tree(&fixture, &write_manifest(&worktree, "kept"));
    let standing: PathBuf = cargo_tree(
        &fixture,
        &fixture.repository.join("package/group/kept/Cargo.toml"),
    );
    pass(&fixture, false);
    assert!(
        removed.exists() && standing.exists(),
        "both workspaces stand and both folders are young"
    );
    remove_worktree(&fixture, "gone-soon");
    pass(&fixture, false);
    assert!(
        !removed.exists(),
        "the folder of the removed worktree goes although it is young"
    );
    assert!(
        standing.exists(),
        "the folder of a standing workspace stays"
    );
}

#[test]
fn a_package_only_a_worktree_has_is_learned_too() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "new-package");
    let folder: PathBuf = cargo_tree(&fixture, &write_manifest(&worktree, "brand-new"));
    pass(&fixture, false);
    remove_worktree(&fixture, "new-package");
    pass(&fixture, false);
    assert!(
        !folder.exists(),
        "a package that is on a branch only is named while its worktree stands"
    );
}

/// The folder of a workspace under a toolchain,
/// with what the shadow leaves in it.
fn toolchain_tree(
    fixture: &Fixture,
    workspace: &Path,
) -> PathBuf {
    let folder: PathBuf = keyed_build_dir(&fixture.base, "nightly-x", workspace);
    let relative: PathBuf = folder
        .strip_prefix(&fixture.base)
        .expect("below")
        .to_path_buf();
    make_tree(&fixture.base, relative.to_str().expect("text"), None);
    crate::lean_keyed_folder::leave_ledger(&folder, workspace);
    return folder;
}

#[test]
fn a_package_missing_while_its_worktree_stands_keeps_its_folders() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "switching");
    let manifest: PathBuf = write_manifest(&worktree, "kept");
    let package: PathBuf = manifest.parent().expect("package").to_path_buf();
    // A second package stays beside it: a folder that holds nothing answers as a mount point does.
    write_manifest(&worktree, "beside");
    let by_cargo: PathBuf = cargo_tree(&fixture, &manifest);
    let under_toolchain: PathBuf = toolchain_tree(&fixture, &package);
    pass(&fixture, false);
    // A branch switch, a merge in progress or a rename.
    fs::remove_dir_all(&package).expect("remove the package");
    pass(&fixture, false);
    assert!(
        by_cargo.exists(),
        "the worktree stands, so the folder Cargo named waits its day"
    );
    assert!(
        under_toolchain.exists(),
        "the worktree stands, so the toolchain folder waits its day"
    );
    remove_worktree(&fixture, "switching");
    pass(&fixture, false);
    assert!(!by_cargo.exists(), "the worktree is gone");
    assert!(!under_toolchain.exists(), "the worktree is gone");
}

#[test]
fn a_package_missing_from_a_checkout_of_another_repository_keeps_its_folders() {
    let fixture: Fixture = fixture();
    let other: PathBuf = fixture.repository.parent().expect("top").join("other");
    fs::create_dir_all(other.join(".git")).expect("another repository");
    let manifest: PathBuf = write_manifest(&other, "kept");
    // A second package stays beside it: a folder that holds nothing answers as a mount point does.
    write_manifest(&other, "beside");
    let package: PathBuf = manifest.parent().expect("package").to_path_buf();
    let by_cargo: PathBuf = cargo_tree(&fixture, &manifest);
    let under_toolchain: PathBuf = toolchain_tree(&fixture, &package);
    note_cargo_folder(&fixture.base, &[OsString::from("build")], &package);
    pass(&fixture, false);
    fs::remove_dir_all(&package).expect("remove the package");
    pass(&fixture, false);
    assert!(by_cargo.exists(), "the checkout the shadow recorded stands");
    assert!(
        under_toolchain.exists(),
        "the checkout the ledger names stands"
    );
    fs::remove_dir_all(&other).expect("remove the checkout");
    pass(&fixture, false);
    assert!(!by_cargo.exists(), "the checkout is gone");
    assert!(!under_toolchain.exists(), "the checkout is gone");
}

#[test]
fn a_workspace_in_no_checkout_is_judged_by_its_root_folder() {
    let fixture: Fixture = fixture();
    let workspace: PathBuf = fixture.repository.parent().expect("top").join("loose");
    fs::create_dir_all(&workspace).expect("workspace");
    fs::write(workspace.join("Cargo.toml"), "[workspace]\n").expect("manifest");
    // Something else stays in the folder: one that holds nothing answers as a mount point does.
    fs::write(workspace.join("notes"), "").expect("another file");
    let by_cargo: PathBuf = cargo_tree(&fixture, &workspace.join("Cargo.toml"));
    note_cargo_folder(&fixture.base, &[OsString::from("build")], &workspace);
    fs::remove_file(workspace.join("Cargo.toml")).expect("remove the manifest alone");
    pass(&fixture, false);
    assert!(by_cargo.exists(), "its root folder stands");
    fs::remove_dir_all(&workspace).expect("remove the root folder");
    pass(&fixture, false);
    assert!(!by_cargo.exists(), "its root folder is gone");
}

#[test]
fn a_removed_worktree_no_pass_saw_standing_is_not_taken_for_the_main_checkout() {
    let fixture: Fixture = fixture();
    let never: PathBuf = fixture.repository.join(".claude/worktrees/never-seen");
    let manifest: PathBuf = never.join("package/group/kept/Cargo.toml");
    // A ledger with no line about a checkout, as one written before the shadow wrote that line.
    let root: PathBuf = manifest.parent().expect("package").to_path_buf();
    let under_toolchain: PathBuf = keyed_build_dir(&fixture.base, "nightly-x", &root);
    let relative: PathBuf = under_toolchain
        .strip_prefix(&fixture.base)
        .expect("below")
        .to_path_buf();
    make_tree(&fixture.base, relative.to_str().expect("text"), Some(&root));
    pass(&fixture, false);
    assert!(
        !under_toolchain.exists(),
        "a folder of `.claude/worktrees` is a checkout of its own, and it is gone"
    );
}

#[test]
fn a_young_folder_under_a_toolchain_goes_when_its_workspace_is_gone() {
    let fixture: Fixture = fixture();
    let workspace: PathBuf = fixture.repository.parent().expect("top").join("elsewhere");
    fs::create_dir_all(&workspace).expect("workspace");
    fs::write(workspace.join("Cargo.toml"), "[workspace]\n").expect("manifest");
    let folder: PathBuf = keyed_build_dir(&fixture.base, "nightly-x", &workspace);
    let relative: PathBuf = folder
        .strip_prefix(&fixture.base)
        .expect("below")
        .to_path_buf();
    make_tree(
        &fixture.base,
        relative.to_str().expect("text"),
        Some(&workspace),
    );
    pass(&fixture, false);
    assert!(folder.exists(), "the workspace stands");
    fs::remove_dir_all(&workspace).expect("remove the workspace");
    pass(&fixture, false);
    assert!(!folder.exists(), "the workspace is gone");
}

#[test]
fn a_ledger_or_record_naming_another_workspace_is_not_trusted() {
    let fixture: Fixture = fixture();
    let never: PathBuf = fixture.repository.join("package/group/never-made");
    // A folder named for another workspace, holding a ledger that names a gone one.
    let reused: PathBuf = make_tree(
        &fixture.base,
        "toolchain/nightly-x/ab/0123456789abcd",
        Some(&never),
    );
    let cargo_named: PathBuf = make_tree(&fixture.base, "cd/0123456789abcd", None);
    let records: PathBuf = fixture.state.directory().join(RECORDS_FOLDER);
    fs::create_dir_all(&records).expect("records");
    fs::write(
        records.join("cd0123456789abcd"),
        format!("{}\n", never.join("Cargo.toml").display()),
    )
    .expect("record");
    pass(&fixture, false);
    assert!(
        reused.exists(),
        "the ledger does not name the workspace this folder is named for"
    );
    assert!(
        cargo_named.exists(),
        "the record does not name the workspace this folder is named for"
    );
}

/// A sleeping program working inside a folder,
/// stopped when the test ends.
struct Sleeper(Child);

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_folder_of_a_gone_workspace_that_a_process_or_a_build_lock_holds_stays() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "busy");
    let used: PathBuf = cargo_tree(&fixture, &write_manifest(&worktree, "used"));
    let locked: PathBuf = cargo_tree(&fixture, &write_manifest(&worktree, "locked"));
    pass(&fixture, false);
    remove_worktree(&fixture, "busy");
    let _sleeper: Sleeper = Sleeper(
        Command::new("sleep")
            .arg("60")
            .current_dir(&used)
            .spawn()
            .expect("sleep"),
    );
    let lock: fs::File = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(
            locked
                .join("debug")
                .join(crate::lean_test_support::BUILD_LOCK),
        )
        .expect("lock file");
    lock.lock().expect("flock");
    pass(&fixture, false);
    assert!(used.exists(), "a readable process uses it");
    assert!(locked.exists(), "a build lock is held");
}

#[test]
fn a_workspace_on_a_file_system_that_is_not_mounted_is_not_gone() {
    let fixture: Fixture = fixture();
    let drive: PathBuf = fixture.repository.parent().expect("top").join("drive");
    fs::create_dir_all(drive.join("stray")).expect("the bare mount point");
    // The record says a file system was mounted at `drive`, and none is.
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        named(&[]),
        named(&[]),
        named(&[&drive]),
    ));
    let manifest: PathBuf = drive.join("workspace/Cargo.toml");
    let folder: PathBuf = cargo_tree(&fixture, &manifest);
    let records: PathBuf = fixture.state.directory().join(RECORDS_FOLDER);
    fs::create_dir_all(&records).expect("records");
    fs::write(
        records.join(cargo_folder_key(&manifest)),
        format!("{}\n", manifest.display()),
    )
    .expect("record");
    pass(&fixture, false);
    assert!(
        folder.exists(),
        "its workspace may be on the drive that is away"
    );
}

#[test]
fn a_workspace_the_account_may_not_look_into_is_not_gone() {
    let fixture: Fixture = fixture();
    let shut: PathBuf = fixture.repository.parent().expect("top").join("shut");
    let manifest: PathBuf = write_manifest(&shut, "kept");
    let folder: PathBuf = cargo_tree(&fixture, &manifest);
    let records: PathBuf = fixture.state.directory().join(RECORDS_FOLDER);
    fs::create_dir_all(&records).expect("records");
    fs::write(
        records.join(cargo_folder_key(&manifest)),
        format!("{}\n", manifest.display()),
    )
    .expect("record");
    fs::set_permissions(&shut, std::os::unix::fs::PermissionsExt::from_mode(0o000)).expect("shut");
    pass(&fixture, false);
    fs::set_permissions(&shut, std::os::unix::fs::PermissionsExt::from_mode(0o700)).expect("open");
    assert!(
        folder.exists(),
        "a manifest that cannot be looked at is not an absent one"
    );
}

#[test]
fn folders_of_gone_workspaces_are_taken_before_older_ones() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "first");
    let gone: PathBuf = cargo_tree(&fixture, &write_manifest(&worktree, "kept"));
    let old: PathBuf = make_tree(&fixture.base, "00/00000000000000", None);
    crate::lean_test_support::state_the_times(
        &old,
        crate::lean_test_support::the_same_three_times(1),
    );
    learn(&fixture);
    remove_worktree(&fixture, "first");
    let collection: FolderCollection = judge(&fixture, &learn(&fixture), true);
    assert_eq!(collection.outcomes[0].folder, gone, "{collection:?}");
    assert!(
        matches!(
            collection.outcomes[0].verdict,
            FolderVerdict::Removed { .. }
        ),
        "{collection:?}"
    );
}

#[test]
fn a_dry_run_writes_no_record_and_a_folder_that_went_is_forgotten() {
    let fixture: Fixture = fixture();
    let worktree: PathBuf = add_worktree(&fixture, "brief");
    let manifest: PathBuf = write_manifest(&worktree, "kept");
    cargo_tree(&fixture, &manifest);
    let record: PathBuf = fixture
        .state
        .directory()
        .join(RECORDS_FOLDER)
        .join(cargo_folder_key(&manifest));
    pass(&fixture, true);
    assert!(!record.exists(), "a dry run writes nothing");
    pass(&fixture, false);
    assert!(
        record.exists(),
        "the pass wrote down the workspace of the folder"
    );
    remove_worktree(&fixture, "brief");
    // The first pass removes the folder; the second finds neither folder nor workspace.
    pass(&fixture, false);
    pass(&fixture, false);
    assert!(!record.exists(), "nothing is left to name");
}

#[test]
fn what_the_shadow_notes_makes_no_folder_and_is_written_once() {
    let fixture: Fixture = fixture();
    let package: PathBuf = fixture.repository.join("package/group/kept");
    let manifest: PathBuf = package.join("Cargo.toml");
    let record: PathBuf = fixture
        .state
        .directory()
        .join(RECORDS_FOLDER)
        .join(cargo_folder_key(&manifest));
    let words: [OsString; 1] = [OsString::from("build")];
    note_cargo_folder(&fixture.base, &[OsString::from("metadata")], &package);
    assert!(
        !record.exists(),
        "a command that compiles nothing records nothing"
    );
    note_cargo_folder(&fixture.base, &words, &package);
    assert_eq!(
        fs::read_to_string(&record).expect("record").lines().next(),
        manifest.to_str()
    );
    assert!(
        !cargo_folder(&fixture.base, &manifest).exists(),
        "only Cargo makes its folders"
    );
    let first: u64 = std::os::unix::fs::MetadataExt::ino(&fs::metadata(&record).expect("record"));
    note_cargo_folder(&fixture.base, &words, &package);
    let second: u64 = std::os::unix::fs::MetadataExt::ino(&fs::metadata(&record).expect("record"));
    assert_eq!(
        first, second,
        "a record that already names the workspace is left as it is"
    );
}

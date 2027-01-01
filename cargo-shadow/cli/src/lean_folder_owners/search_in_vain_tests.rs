//! What:
//! The fixture and the read cost control of a search remembered in vain:
//! a quiet second pass opens no folder of the checkout,
//! while the first pass opens them so the counter is shown able to see them.
//! Why:
//! Skipping the checkout walk is the whole saving,
//! and a counter that cannot see an open proves nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a search remembered in vain opens no checkout', () => { /* ... */ })
//! ```

/// The learning of which workspace each folder belongs to.
use super::{
    FolderOwners,
    LearnRequest,
    learn_folder_owners,
};
/// The listing of the base.
use crate::lean_build_trees::list_trees;
/// The names Cargo gives folders.
use crate::lean_cargo_folder::cargo_folder;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// Fixtures of the lean tests.
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_tree,
};
/// Scratch folders.
use crate::test_scratch::scratch;
/// A state directory of the test's own.
use crate::test_scratch::stated_state_directory;
/// Environment,
/// files,
/// paths.
use std::{
    env,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// The environment variable naming the base of a read cost helper run.
const BASE_ENV: &str = "CARGO_SHADOW_OWNER_SEARCH_BASE";
/// The environment variable naming the state directory of a read cost helper run.
const STATE_ENV: &str = "CARGO_SHADOW_OWNER_SEARCH_STATE";
/// The environment variable naming the checkout of a read cost helper run.
const START_ENV: &str = "CARGO_SHADOW_OWNER_SEARCH_START";
/// The environment variable naming the pass second of a read cost helper run.
const NOW_ENV: &str = "CARGO_SHADOW_OWNER_SEARCH_NOW";

/// A repository with one package,
/// a build base beside it and a state directory of the test's own.
pub(super) struct Fixture {
    /// Keeps the scratch folder until the test ends.
    _root: tempfile::TempDir,
    /// The main checkout.
    pub(super) repository: PathBuf,
    /// The build base.
    pub(super) base: PathBuf,
    /// The state directory.
    pub(super) state: stated_state_directory::Own,
}

/// Makes a package folder with a manifest and answers the manifest.
pub(super) fn write_manifest(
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
pub(super) fn fixture() -> Fixture {
    let root: tempfile::TempDir = scratch();
    let top: PathBuf = fs::canonicalize(root.path()).expect("canonical scratch");
    let repository: PathBuf = top.join("repository");
    fs::create_dir_all(repository.join(".git/worktrees")).expect("git directory");
    write_manifest(&repository, "kept");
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

/// Adds a worktree of the fixture's repository,
/// as `git worktree add` leaves it.
pub(super) fn add_worktree(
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

/// Makes the folder Cargo would name for a manifest.
pub(super) fn cargo_tree(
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

/// Learns the owners of the fixture at the given wall-clock second.
pub(super) fn learn_at(
    fixture: &Fixture,
    now: i64,
) -> (FolderOwners, Vec<String>) {
    let trees = list_trees(&fixture.base, &a_deadline_that_does_not_pass()).expect("listing");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    return learn_folder_owners(LearnRequest {
        base: &fixture.base,
        trees: &trees,
        state: Some(fixture.state.directory()),
        start: &fixture.repository,
        dry_run: false,
        deadline: &deadline,
        now,
    });
}

/// Makes a workspace outside every checkout,
/// whose build folder no search of the checkouts can name.
pub(super) fn loose_tree(fixture: &Fixture) -> PathBuf {
    let workspace: PathBuf = fixture
        .repository
        .parent()
        .expect("top")
        .join("loose-workspace");
    fs::create_dir_all(&workspace).expect("workspace");
    let manifest: PathBuf = workspace.join("Cargo.toml");
    fs::write(&manifest, "[workspace]\n").expect("manifest");
    return cargo_tree(fixture, &manifest);
}

/// The entry a read cost control's child process runs.
#[test]
#[ignore]
fn owner_search_read_cost_fixture_entry() {
    let Ok(base_text) = env::var(BASE_ENV) else {
        return;
    };
    let _own_state = stated_state_directory::own();
    let base: PathBuf = PathBuf::from(base_text);
    let state: PathBuf = PathBuf::from(env::var(STATE_ENV).expect("state"));
    let start: PathBuf = PathBuf::from(env::var(START_ENV).expect("start"));
    let now: i64 = env::var(NOW_ENV).expect("now").parse().expect("a second");
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listing");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    let _ = learn_folder_owners(LearnRequest {
        base: &base,
        trees: &trees,
        state: Some(&state),
        start: &start,
        dry_run: false,
        deadline: &deadline,
        now,
    });
}

/// Counts the opens below one checkout a helper pass of the learning makes.
fn opens_in_checkout(
    fixture: &Fixture,
    now: i64,
    scenario: &str,
) -> usize {
    let log_directory = scratch();
    let log: PathBuf = log_directory.path().join(format!("strace-{scenario}.log"));
    let status = std::process::Command::new("strace")
        .args([
            "-f",
            "-e",
            "trace=openat,open,newfstatat,statx,getdents64",
            "-o",
        ])
        .arg(&log)
        .arg(env::current_exe().expect("this test executable"))
        .args([
            "--ignored",
            "--exact",
            "lean_folder_owners::search_in_vain_tests::owner_search_read_cost_fixture_entry",
            "--nocapture",
        ])
        .env(BASE_ENV, &fixture.base)
        .env(STATE_ENV, fixture.state.directory())
        .env(START_ENV, &fixture.repository)
        .env(NOW_ENV, now.to_string())
        .status()
        .expect("strace runs the helper");
    assert!(status.success(), "{status:?}");
    let text: String = fs::read_to_string(&log).expect("the strace log");
    let shown: String = fixture.repository.display().to_string();
    return text
        .lines()
        .filter(|line| {
            return (line.contains("openat(") || line.contains("open(")) && line.contains(&shown);
        })
        .count();
}

#[test]
fn a_quiet_second_pass_opens_no_folder_of_the_checkout() {
    let fixture: Fixture = fixture();
    let _unnamed: PathBuf = loose_tree(&fixture);
    let now: i64 = 1_800_000_000;
    let first: usize = opens_in_checkout(&fixture, now, "first");
    assert!(
        first > 0,
        "the first pass did not open any checkout folder, so the counter sees no open"
    );
    let second: usize = opens_in_checkout(&fixture, now, "second");
    assert_eq!(
        second, 0,
        "the quiet second pass opened a folder of the checkout"
    );
}

#[test]
fn a_quiet_pass_of_known_owners_opens_no_folder_of_the_checkout() {
    let fixture: Fixture = fixture();
    let manifest: PathBuf = fixture.repository.join("package/group/kept/Cargo.toml");
    let _known: PathBuf = cargo_tree(&fixture, &manifest);
    let now: i64 = 1_800_000_000;
    let first: usize = opens_in_checkout(&fixture, now, "known-first");
    assert!(
        first > 0,
        "the first pass did not open any checkout folder, so the counter sees no open"
    );
    let second: usize = opens_in_checkout(&fixture, now, "known-second");
    assert_eq!(
        second, 0,
        "a pass whose build folders all have known owners opened a folder of the checkout"
    );
}

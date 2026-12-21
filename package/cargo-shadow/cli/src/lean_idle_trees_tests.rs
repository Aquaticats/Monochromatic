//! The tests of mechanism C:
//! a tree whose workspace is gone and that has been idle is removed,
//! and a tree in use,
//! one whose workspace exists,
//! one within its idle period,
//! one whose lock is held,
//! and one whose toolchain is still current are all kept.

use std::{
    collections::HashSet,
    fs,
    fs::File,
    os::unix::fs::PermissionsExt,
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

use rustix::fs::{
    FlockOperation,
    flock,
};

use crate::lean_build_trees::{
    SourceScopes,
    Tree,
    TreeKind,
    Workspace,
    list_trees,
    profile_dirs_of,
    workspace_of,
};
use crate::lean_identity::Deadline;
use crate::lean_idle_trees::{
    IdlePolicy,
    KEEP_CAUSES,
    KeepCause,
    TreeCollection,
    TreeOutcome,
    TreeVerdict,
    collect_idle_trees,
};
use crate::lean_keyed_folder::{
    LEDGER_FILE,
    workspace_key,
};
use crate::lean_mounts::{
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
};
use crate::lean_run::{
    Mechanism,
    MechanismReport,
    RunOptions,
};
use crate::lean_run_trees::tree_report;
use crate::lean_rustup_toolchains::Pins;
use crate::lean_test_support::{
    BUILD_LOCK,
    DAY,
    HOUR,
    NOW,
    a_deadline_that_does_not_pass,
    age_everything,
    make_pipe,
    make_profile,
    make_tree,
    real_environment,
    set_time,
    within,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// The idle period of these tests for a tree whose workspace is gone.
const IDLE: i64 = 3 * DAY;

/// The idle period for a tree nothing identifies.
const UNIDENTIFIED_IDLE: i64 = 10 * DAY;

/// What:
/// `fn fixture_scopes(base: &Path) -> SourceScopes` is where a fixture base's sources can lie:
/// the base,
/// and the cargo home under the fixture root.
/// Why:
/// A prerequisite under the base is a build output and never a lead,
/// so the scopes have to name the base the collection is walking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureScopes = (base: string): SourceScopes => sourceScopes(base, join(dirname(base), '.cargo'));
/// ```
fn fixture_scopes(base: &Path) -> SourceScopes {
    return SourceScopes::new(
        base,
        &base.parent().expect("the fixture root").join(".cargo"),
    );
}

/// What:
/// `fn trees_of(base: &Path) -> Vec<Tree>` is every tree of a fixture base.
/// Why:
/// The listing carries the run's deadline now,
/// and a fixture base is far smaller than any pass could be cut in,
/// so a control that expects a whole base says so instead of reading the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treesOf = (base: string): Tree[] => listTrees(base, aDeadlineThatDoesNotPass()) ?? panic('a fixture base is listed whole');
/// ```
fn trees_of(base: &Path) -> Vec<Tree> {
    let listing: Vec<Tree> =
        list_trees(base, &a_deadline_that_does_not_pass()).expect("a fixture base is listed whole");
    return listing;
}

/// The policy of these tests.
const POLICY: IdlePolicy = IdlePolicy {
    idle_seconds: IDLE,
    unidentified_idle_seconds: UNIDENTIFIED_IDLE,
};

/// A child that is stopped when the guard drops.
struct Sleeper {
    /// The child.
    child: Child,
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Runs the collection over the base's trees.
fn collect(
    base: &Path,
    retired: &[&str],
    dry_run: bool,
) -> Vec<TreeOutcome> {
    return collect_reporting(base, retired, dry_run).0.outcomes;
}

/// Runs the collection and keeps the log lines it wrote.
fn collect_reporting(
    base: &Path,
    retired: &[&str],
    dry_run: bool,
) -> (TreeCollection, Vec<String>) {
    let trees: Vec<Tree> = trees_of(base);
    let retired_set: HashSet<String> = retired
        .iter()
        .map(|name| {
            return (*name).to_string();
        })
        .collect();
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees,
        &[],
        &fixture_scopes(base),
        &retired_set,
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        dry_run,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    return (collection, log);
}

/// The verdict for one tree.
fn verdict_of(
    outcomes: &[TreeOutcome],
    tree: &Path,
) -> TreeVerdict {
    for outcome in outcomes {
        if outcome.tree == tree {
            return outcome.verdict.clone();
        }
    }
    panic!("no outcome for {}", tree.display());
}

/// What:
/// `fn aged_tree(base, relative, workspace, idle) -> PathBuf` is a tree whose workspace is the given path,
/// aged by the given seconds.
/// Why:
/// A keyed folder's name is the key of the workspace it was made for (`workspace_key`),
/// so a fixture that names a toolchain is placed where the shadow would place it:
/// a folder named otherwise is no keyed folder of that workspace,
/// and its record is checked against its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const agedTree = (base: string, relative: string, workspace: string, idle: number): string => { const [shard, key] = workspaceKey(workspace); const placed = relative.startsWith('toolchain/') ? `toolchain/${relative.split('/')[1]}/${shard}/${key}` : relative; const tree = makeTree(base, placed, workspace); ageEverything(tree, NOW - idle); return tree; };
/// ```
fn aged_tree(
    base: &Path,
    relative: &str,
    workspace: &Path,
    idle: i64,
) -> PathBuf {
    // What: `relative.strip_prefix("toolchain/")` says whether this fixture names a toolchain, which makes it a keyed folder.
    // Why: Only a keyed folder carries a ledger, and its name is the key of the workspace the ledger names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolchain = relative.startsWith('toolchain/') ? relative.split('/')[1] : undefined;
    // ```
    let toolchain: Option<&str> = match relative.strip_prefix("toolchain/") {
        Some(rest) => rest.split('/').next(),
        None => None,
    };
    let placed: String = match toolchain {
        Some(name) => {
            let (shard, key) = workspace_key(workspace);
            format!("toolchain/{name}/{shard}/{key}")
        }
        None => String::from(relative),
    };
    let tree: PathBuf = make_tree(base, &placed, Some(workspace));
    age_everything(&tree, NOW - idle);
    return tree;
}

#[test]
fn the_causes_a_pass_counts_are_one_chain_and_the_list_holds_every_one() {
    // What: the chain is walked from the cause a pass counts first, and the list has to be that chain.
    // Why: a cause the list is missing is a cause a pass counts nowhere, and a reader of `kept by reason` never sees it; the chain's
    // match has one arm per variant, so a new cause does not compile until it is given a place, and this control fails until the
    // list is the same chain (Low 6 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const walked: KeepCause[] = [];
    // for (let cause: KeepCause | undefined = firstCounted(); cause !== undefined; cause = countedAfter(cause)) walked.push(cause);
    // assert.deepEqual(walked, [...KEEP_CAUSES]);
    // ```
    let mut walked: Vec<KeepCause> = Vec::new();
    let mut next: Option<KeepCause> = Some(KeepCause::first_counted());
    while let Some(cause) = next {
        walked.push(cause);
        next = cause.counted_after();
    }
    assert_eq!(walked, Vec::from(KEEP_CAUSES));
}

#[test]
fn a_tree_whose_workspace_is_gone_and_that_is_idle_is_removed() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000001", &gone, 5 * DAY);
    let outcomes = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Removed { bytes, .. } if bytes > 0),
        "{outcomes:?}"
    );
    assert!(!tree.exists());
    assert!(!base.join(".cargo-shadow-trash").exists());
}

#[test]
fn a_tree_whose_workspace_exists_is_kept_however_idle() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("alive");
    fs::create_dir_all(&alive).expect("workspace");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000002", &alive, 90 * DAY);
    let outcomes = collect(&base, &[], false);
    assert!(matches!(verdict_of(&outcomes, &tree), TreeVerdict::Keep(_)));
    assert!(tree.exists());
}

#[test]
fn a_tree_within_its_idle_period_is_kept() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000003", &root.path().join("gone"), DAY);
    assert!(matches!(
        verdict_of(&collect(&base, &[], false), &tree),
        TreeVerdict::Keep(_)
    ));
    assert!(tree.exists());
}

#[test]
fn a_tree_whose_build_lock_is_held_is_skipped() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(
        &base,
        "ab/00000000000004",
        &root.path().join("gone"),
        5 * DAY,
    );
    let lock: File = File::open(tree.join("debug").join(".cargo-build-lock")).expect("lock");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let outcomes = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Skip(ref why) if why.contains("busy")),
        "{outcomes:?}"
    );
    assert!(tree.exists());
}

#[test]
fn a_tree_a_process_uses_is_kept() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(
        &base,
        "ab/00000000000005",
        &root.path().join("gone"),
        5 * DAY,
    );
    let child: Child = Command::new("sleep")
        .arg("120")
        .current_dir(tree.join("debug").join("build"))
        .spawn()
        .expect("start sleep");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let outcomes = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Skip(ref why) if why.contains("uses")),
        "{outcomes:?}"
    );
    assert!(tree.exists());
}

/// A tree a process is running a program from stays,
/// even when the base is named through a symbolic link.
/// Why:
/// `/proc` names the program a process runs with every link resolved,
/// so a root reached through a link matched none of those names
/// (measured 2026-11-11 in a throwaway build folder,
/// `lean_proc_scan_tests`).
#[test]
fn a_tree_a_process_runs_a_program_from_is_kept_even_through_a_link() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let real: PathBuf = root.path().join("real");
    fs::create_dir_all(&real).expect("the real directory");
    let linked: PathBuf = root.path().join("link");
    std::os::unix::fs::symlink(&real, &linked).expect("a link to the real directory");
    let tree: PathBuf = aged_tree(
        &real.join("base"),
        "ab/0000000000000a",
        &root.path().join("gone"),
        5 * DAY,
    );
    let program: PathBuf =
        crate::lean_test_support::compile_a_sleeping_program(&tree.join("debug").join("build"));
    let child: Child = Command::new(&program)
        .arg("120")
        .spawn()
        .expect("start the program the tree holds");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let outcomes = collect(&linked.join("base"), &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &linked.join("base").join("ab/0000000000000a")), TreeVerdict::Skip(ref why) if why.contains("uses")),
        "{outcomes:?}"
    );
    assert!(
        tree.exists(),
        "{} holds a running program and must stay",
        tree.display()
    );
    assert!(
        program.exists(),
        "{} is running and must stay",
        program.display()
    );
}

#[test]
fn a_tree_nothing_identifies_waits_for_the_longer_idle_period() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let young: PathBuf = make_tree(&base, "ab/00000000000006", None);
    age_everything(&young, NOW - 5 * DAY);
    let old: PathBuf = make_tree(&base, "ab/00000000000007", None);
    age_everything(&old, NOW - 20 * DAY);
    let outcomes = collect(&base, &[], false);
    assert!(matches!(
        verdict_of(&outcomes, &young),
        TreeVerdict::Keep(_)
    ));
    assert!(matches!(
        verdict_of(&outcomes, &old),
        TreeVerdict::Removed { .. }
    ));
    assert!(young.exists() && !old.exists());
}

#[test]
fn a_retired_toolchains_tree_goes_even_when_its_workspace_exists_and_a_current_ones_stays() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("alive");
    fs::create_dir_all(&alive).expect("workspace");
    let retired_tree: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000008",
        &alive,
        5 * DAY,
    );
    let current_tree: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-new/ab/00000000000008",
        &alive,
        5 * DAY,
    );
    let outcomes = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(
            verdict_of(&outcomes, &retired_tree),
            TreeVerdict::Removed { .. }
        ),
        "{outcomes:?}"
    );
    assert!(matches!(
        verdict_of(&outcomes, &current_tree),
        TreeVerdict::Keep(_)
    ));
}

#[test]
fn a_tree_that_holds_another_trees_workspace_is_kept_until_that_one_goes() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let outer: PathBuf = aged_tree(
        &base,
        "ab/00000000000009",
        &root.path().join("gone"),
        5 * DAY,
    );
    let inner_workspace: PathBuf = outer.join("package").join("crate-0.1.0");
    let inner: PathBuf = aged_tree(&base, "ab/0000000000000a", &inner_workspace, 5 * DAY);
    let first = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&first, &outer), TreeVerdict::Keep(ref why) if why.why.contains("lies inside")),
        "{first:?}"
    );
    assert!(matches!(
        verdict_of(&first, &inner),
        TreeVerdict::Removed { .. }
    ));
    let second = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&second, &outer), TreeVerdict::Removed { .. }),
        "{second:?}"
    );
}

#[test]
fn a_dry_run_removes_nothing_and_reports_the_bytes() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(
        &base,
        "ab/0000000000000b",
        &root.path().join("gone"),
        5 * DAY,
    );
    let outcomes = collect(&base, &[], true);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Removed { bytes, .. } if bytes > 0)
    );
    assert!(tree.exists());
}

#[test]
fn a_lead_from_dependency_information_is_judged_by_whether_its_source_exists() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let existing_source: PathBuf = root.path().join("src").join("lib.rs");
    fs::create_dir_all(existing_source.parent().expect("parent")).expect("source directory");
    fs::write(&existing_source, b"").expect("source");
    let kept: PathBuf = make_tree(&base, "ab/0000000000000c", None);
    let removed: PathBuf = make_tree(&base, "ab/0000000000000d", None);
    for (tree, source) in [
        (&kept, existing_source.clone()),
        (&removed, root.path().join("deleted").join("lib.rs")),
    ] {
        let out: PathBuf = tree
            .join("debug")
            .join("build")
            .join("alpha")
            .join("00000000000000aa")
            .join("out");
        fs::create_dir_all(&out).expect("out directory");
        fs::write(
            out.join("alpha.d"),
            format!("{}/alpha.d: {}\n", tree.display(), source.display()),
        )
        .expect("dependency information");
        age_everything(tree, NOW - 60 * DAY);
    }
    assert!(matches!(
        workspace_of(
            &Tree {
                path: kept.clone(),
                kind: TreeKind::Legacy
            },
            &fixture_scopes(&base),
            &Deadline::after(Duration::from_secs(120))
        ),
        Workspace::Lead { .. }
    ));
    let outcomes = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &kept), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    assert!(matches!(
        verdict_of(&outcomes, &removed),
        TreeVerdict::Removed { .. }
    ));
}

#[test]
fn trees_are_listed_in_both_layouts_and_the_trash_is_not_a_tree() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let legacy: PathBuf = make_tree(&base, "ab/00000000000001", None);
    let keyed: PathBuf = make_tree(&base, "toolchain/nightly-x/cd/00000000000002", None);
    fs::create_dir_all(base.join(".cargo-shadow-trash").join("x")).expect("trash");
    let trees: Vec<Tree> = trees_of(&base);
    assert_eq!(trees.len(), 2);
    assert!(trees.contains(&Tree {
        path: legacy.clone(),
        kind: TreeKind::Legacy
    }));
    assert!(trees.contains(&Tree {
        path: keyed,
        kind: TreeKind::Keyed(String::from("nightly-x"))
    }));
    assert_eq!(
        profile_dirs_of(&legacy, &a_deadline_that_does_not_pass())
            .expect("the fixture's profile directories are all found"),
        vec![legacy.join("debug")]
    );
}

#[test]
fn a_prerequisite_longer_than_the_read_is_read_whole_and_names_the_gone_source_it_holds() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0000000000000e", None);
    let out: PathBuf = tree
        .join("debug")
        .join("build")
        .join("alpha")
        .join("00000000000000aa")
        .join("out");
    fs::create_dir_all(&out).expect("out directory");
    // One path longer than the 4096 bytes the reader used to stop at, so a reader that stops there names a prefix of it.
    let named: PathBuf = PathBuf::from(format!("/gone/{}", "z".repeat(6_000)));
    fs::write(
        out.join("alpha.d"),
        format!("{}/alpha.d: {}\n", tree.display(), named.display()),
    )
    .expect("dependency information");
    // What: the whole path comes back, so it is one gone lead and the tree waits the period a gone lead waits.
    // Why: a reader that stopped at a byte count answered a fragment of this path, which is a name no file system holds, and
    // the two trees the alpha.21 read replayed were removed by exactly that shape (Medium 1 of that read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(workspaceOf(tree), { lead: { source: named, file: out + '/alpha.d' } });
    // ```
    assert_eq!(
        workspace_of(
            &Tree {
                path: tree.clone(),
                kind: TreeKind::Legacy
            },
            &fixture_scopes(&base),
            &Deadline::after(Duration::from_secs(120))
        ),
        Workspace::Lead {
            source: named,
            file: out.join("alpha.d"),
            lists_relative_prerequisites: false
        }
    );
    age_everything(&tree, NOW - 2 * DAY);
    let outcomes = collect(&base, &[], false);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    assert!(tree.exists());
}

/// What:
/// `fn close(path: &Path, mode: u32)` makes a directory closed to its owner,
/// after everything in it is written.
/// Why:
/// A directory this user may not write is what stopped the removal in issue 6282,
/// and it has to be the last step because the files go in first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const close = (path: string, mode: number): void => chmodSync(path, mode);
/// ```
fn close(
    path: &Path,
    mode: u32,
) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("mode");
}

#[test]
fn a_profile_directory_without_a_lock_file_keeps_the_tree_and_its_writes_are_read() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(
        &base,
        "ab/00000000000015",
        &root.path().join("gone"),
        30 * DAY,
    );
    // What: the `debug` directory keeps the four directories Cargo writes there and no lock file at all, which is what a profile
    // directory looks like after a rule or a person deleted its locks.
    // Why: a profile directory was found by its lock file alone, so this one was invisible to the lock, to the idle figure and to the
    // process scan, and a build writing into its `deps` folder was removed under it
    // (Low 4 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(join(tree, 'debug', '.cargo-build-lock')); assert.deepEqual(profileDirsOf(tree), [join(tree, 'debug')]);
    // ```
    fs::remove_file(tree.join("debug").join(BUILD_LOCK)).expect("no lock file");
    assert_eq!(
        profile_dirs_of(&tree, &a_deadline_that_does_not_pass())
            .expect("the fixture's profile directories are all found"),
        vec![tree.join("debug")]
    );
    // What: a file written into that profile directory's `deps` folder now is the tree's last activity.
    // Why: the idle figure read the profile directories it found, and this one was not found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(tree, 'debug', 'deps', 'fresh.rmeta'), ''); assert.ok(lastActivity(tree) > NOW - HOUR);
    // ```
    let fresh: PathBuf = tree.join("debug").join("deps").join("fresh.rmeta");
    fs::write(&fresh, b"").expect("a file a build just wrote");
    // What: the file's time is set to a moment inside the hour before `NOW`, because this fixture's clock is a fixed moment and a file
    // written now carries the machine's own time, which is earlier than it.
    // Why: the control is that this file is the newest write in the tree, and it has to be able to be one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // utimesSync(fresh, NOW - 60, NOW - 60);
    // ```
    set_time(&fresh, NOW - 60);
    let activity: i64 =
        crate::lean_build_trees::last_activity(&tree, &Deadline::after(Duration::from_secs(60)))
            .expect("the activity is read");
    assert!(
        activity > NOW - HOUR,
        "the write in the deps folder is the tree's last activity: {activity}"
    );
    // The guard: with no lock file, nothing shows the directory quiescent, so a real pass keeps the tree and says why.
    age_everything(&tree, NOW - 30 * DAY);
    let (collection, log) = collect_reporting(&base, &[], false);
    let why: String = match verdict_of(&collection.outcomes, &tree) {
        TreeVerdict::Skip(why) => why.clone(),
        other => panic!("{other:?} {log:?}"),
    };
    assert!(why.contains("no Cargo lock file"), "{why}");
    assert!(
        tree.exists(),
        "a profile directory nothing proves quiescent keeps its tree"
    );
}

#[test]
fn a_tree_that_holds_directories_this_user_may_not_write_is_removed_and_the_line_says_their_mode_changed()
 {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000002", &gone, 5 * DAY);
    let closed: PathBuf = tree.join("debug").join("build").join("closed");
    fs::create_dir_all(closed.join("inner")).expect("closed directories");
    fs::write(closed.join("inner").join("file"), b"x").expect("file");
    fs::write(closed.join("file"), b"x").expect("file");
    close(&closed.join("inner"), 0o500);
    close(&closed, 0o555);
    let (collection, log): (TreeCollection, Vec<String>) = collect_reporting(&base, &[], false);
    assert!(
        matches!(
            verdict_of(&collection.outcomes, &tree),
            TreeVerdict::Removed { .. }
        ),
        "{:?}",
        collection.outcomes
    );
    assert!(!tree.exists(), "the whole tree is gone");
    assert_eq!(collection.judged, 1);
    let line: &String = log
        .iter()
        .find(|line| {
            return line.starts_with("removed tree ");
        })
        .expect("the removal line");
    assert!(
        line.contains("mode changed on 2 directories this user could not write"),
        "{line}"
    );
}

/// A tree whose record is the only thing keeping another tree from being removed is not removed itself,
/// even when its own toolchain is retired:
/// the record it holds is where the live workspace inside that other tree is known from,
/// and a later pass has nothing else to guard with.
#[test]
fn a_retired_tree_is_kept_while_its_record_guards_a_live_workspace_inside_another_tree() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let outer: PathBuf = aged_tree(
        &base,
        "ab/00000000000010",
        &root.path().join("gone"),
        5 * DAY,
    );
    let live: PathBuf = outer.join("live-workspace");
    fs::create_dir_all(&live).expect("the live workspace");
    let important: PathBuf = live.join("important.txt");
    fs::write(&important, b"live user source\n").expect("the live workspace's file");
    let retired: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000011",
        &live,
        5 * DAY,
    );
    let first: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(verdict_of(&first, &outer), TreeVerdict::Keep(ref why) if why.why.contains("lies inside")),
        "{first:?}"
    );
    assert!(
        matches!(verdict_of(&first, &retired), TreeVerdict::Keep(_)),
        "the record that guards {} is not thrown away with its tree: {first:?}",
        outer.display()
    );
    assert!(retired.exists() && important.exists(), "{first:?}");
    // The second pass has the same records to work from, so it makes the same decision.
    let second: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(verdict_of(&second, &outer), TreeVerdict::Keep(_)),
        "a later pass keeps the tree the live workspace lies inside: {second:?}"
    );
    assert!(
        important.exists(),
        "the live workspace's file is user data and must never be removed by a pass over idle trees: {second:?}"
    );
}

/// A workspace behind a directory this user may not search has not stopped existing,
/// so the ledger that names it keeps the tree holding that workspace until the workspace is confirmed absent.
#[test]
fn a_workspace_behind_a_directory_this_user_may_not_search_is_not_a_gone_one() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let outer: PathBuf = make_tree(&base, "aa/00000000000001", Some(&root.path().join("gone")));
    let closed: PathBuf = outer.join("closed");
    let live: PathBuf = closed.join("live-workspace");
    fs::create_dir_all(&live).expect("the live workspace");
    let important: PathBuf = live.join("important.txt");
    fs::write(&important, b"live user source\n").expect("the live workspace's file");
    age_everything(&outer, NOW - 5 * DAY);
    let retired: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000002",
        &live,
        5 * DAY,
    );
    close(&closed, 0o000);

    let first: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(verdict_of(&first, &outer), TreeVerdict::Keep(_)),
        "{first:?}"
    );
    assert!(
        matches!(verdict_of(&first, &retired), TreeVerdict::Keep(_)),
        "the ledger that names a workspace this user may not look for is not thrown away with its tree: {first:?}"
    );

    close(&closed, 0o700);
    assert_eq!(
        fs::read_to_string(&important).expect("the live workspace's file survived the first pass"),
        "live user source\n"
    );
    close(&closed, 0o000);

    let second: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(verdict_of(&second, &outer), TreeVerdict::Keep(_)),
        "{second:?}"
    );
    close(&closed, 0o700);
    assert!(
        important.exists(),
        "a pass over idle trees never removes a live workspace: {second:?}"
    );
}

/// A tree is kept whenever its workspace cannot be shown to be gone,
/// which is every answer other than a confirmed absence.
#[test]
fn a_tree_whose_workspace_cannot_be_shown_to_be_gone_is_kept() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let closed: PathBuf = root.path().join("closed");
    let workspace: PathBuf = closed.join("workspace");
    fs::create_dir_all(&workspace).expect("the workspace behind a closed directory");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000013", &workspace, 5 * DAY);
    close(&closed, 0o000);
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    close(&closed, 0o700);
    assert!(
        matches!(verdict_of(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    assert!(tree.exists());
}

/// A ledger that is a pipe with no writer must not hold the pass:
/// the guards of the trees before a recorded position are read before any tree is judged,
/// so a read that waits for the other end waits past the deadline the run was given.
#[test]
fn a_pipe_ledger_in_an_earlier_tree_does_not_hold_the_pass_past_its_deadline() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let earlier: PathBuf = make_tree(&base, "aa/00000000000001", None);
    make_pipe(&earlier.join(LEDGER_FILE));
    let later: PathBuf = aged_tree(
        &base,
        "ab/00000000000002",
        &root.path().join("gone"),
        5 * DAY,
    );
    let earlier_tree: Tree = Tree {
        path: earlier,
        kind: TreeKind::Legacy,
    };
    let later_tree: Tree = Tree {
        path: later.clone(),
        kind: TreeKind::Legacy,
    };
    let collection_base: PathBuf = base.clone();
    let collection: TreeCollection = within(move || {
        let mut log: Vec<String> = Vec::new();
        return collect_idle_trees(
            &[later_tree],
            &[earlier_tree],
            &fixture_scopes(&collection_base),
            &HashSet::new(),
            &HashSet::new(),
            &POLICY,
            &real_environment(),
            NOW,
            false,
            &Deadline::after(Duration::ZERO),
            &mut log,
        );
    });
    assert_eq!(
        collection.judged, 0,
        "no tree is judged after the deadline: {collection:?}"
    );
    assert!(collection.outcomes.is_empty(), "{collection:?}");
    assert!(
        later.exists(),
        "a tree the pass never judged is not removed"
    );
}

/// A dependency-information file that is a pipe with no writer is no lead and holds nothing:
/// the walk for a lead opens files Cargo and build scripts wrote inside a build tree,
/// so one of those names must never wait for a writer.
#[test]
fn a_pipe_dependency_file_is_no_lead_and_does_not_hold_the_pass() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000014", None);
    let out: PathBuf = tree
        .join("debug")
        .join("build")
        .join("alpha")
        .join("00000000000000aa")
        .join("out");
    fs::create_dir_all(&out).expect("the unit's output directory");
    age_everything(&tree, NOW - 5 * DAY);
    make_pipe(&out.join("alpha.d"));
    let tree_outcome_path: PathBuf = tree.clone();
    let collection_base: PathBuf = base.clone();
    let collection: TreeCollection = within(move || {
        let mut log: Vec<String> = Vec::new();
        return collect_idle_trees(
            &trees_of(&collection_base),
            &[],
            &fixture_scopes(&collection_base),
            &HashSet::new(),
            &HashSet::new(),
            &POLICY,
            &real_environment(),
            NOW,
            false,
            &Deadline::after(Duration::from_secs(60)),
            &mut log,
        );
    });
    assert!(
        matches!(
            verdict_of(&collection.outcomes, &tree_outcome_path),
            TreeVerdict::Keep(_)
        ),
        "{collection:?}"
    );
    assert!(tree.exists());
}

/// A retired tree whose record names a workspace outside the base still goes,
/// so keeping the record of a nested workspace does not keep every retired tree.
#[test]
fn a_retired_tree_whose_workspace_is_outside_the_base_still_goes() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let retired: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000012",
        &alive,
        5 * DAY,
    );
    let outcomes: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    assert!(
        matches!(verdict_of(&outcomes, &retired), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
    assert!(
        alive.exists(),
        "the workspace is outside the base and is not removed with the tree"
    );
}

/// Medium 1 of the alpha.22 read,
/// the state the read staged and the real pass removed:
/// a tree with no ledger whose `deps` folder holds the one prerequisite that exists,
/// and whose other file names one that is gone,
/// was removed on the gone lead while the existing source sat behind a folder the reader could not list.
/// The tree is ten days idle,
/// past the seven-day period a gone lead sets,
/// so the only thing that keeps it is the folder nobody could read.
/// Two controls show the assertions are about the folder:
/// with the folder open the reader finds the existing source and keeps the tree for it,
/// and a tree whose only file names a gone source is removed at the same age.
#[test]
fn a_real_pass_keeps_a_tree_whose_deps_folder_cannot_be_listed() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let alive: PathBuf = root.path().join("alive/src/lib.rs");
    fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
    fs::write(&alive, b"").expect("source");
    let gone: PathBuf = root.path().join("gone/src/lib.rs");
    for (index, (closed, with_alive)) in [(true, true), (false, true), (false, false)]
        .iter()
        .enumerate()
    {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = make_tree(&base, "ab/00000000000021", None);
        let profile: PathBuf = tree.join("debug");
        let gone_file: PathBuf = profile.join("deps").join("alpha.d");
        fs::write(
            &gone_file,
            format!("{}/alpha.d: {}\n\n", tree.display(), gone.display()),
        )
        .expect("dependency information");
        if *with_alive {
            let alive_file: PathBuf = profile.join("deps").join("beta.d");
            fs::write(
                &alive_file,
                format!("{}/beta.d: {}\n\n", tree.display(), alive.display()),
            )
            .expect("dependency information");
        }
        age_everything(&tree, NOW - 10 * DAY);
        let deps: PathBuf = profile.join("deps");
        if *closed {
            close(&deps, 0o000);
            // What: whether this account lists the mode-000 folder anyway occupies this control.
            // Why: a run as root does, and the folder's contents are then seen instead of hidden (issue 7132).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (readdirSync(deps)) skipOrFail('this account may list a folder of mode 0o000...')
            // ```
            if fs::read_dir(&deps).is_ok() {
                close(&deps, 0o700);
                skip_or_fail(
                    "this account may list a folder of mode 0o000, as a test run as root does, so the folder cannot be shown unlistable",
                );
            }
        }
        let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
        if *closed {
            close(&deps, 0o700);
        }
        let kept: TreeVerdict = verdict_of(&outcomes, &tree);
        match (&kept, closed, with_alive) {
            (TreeVerdict::Keep(reason), true, _) => {
                assert_eq!(
                    reason.cause,
                    KeepCause::UnreadInformation,
                    "a folder that cannot be listed keeps the tree as one it did not read: {outcomes:?}"
                );
                assert!(
                    reason.why.contains(&format!("{deps:?}")),
                    "the reason names the folder nobody could list: {outcomes:?}"
                );
            }
            (TreeVerdict::Keep(reason), false, true) => {
                assert_eq!(
                    reason.cause,
                    KeepCause::PrerequisitePresent,
                    "a listing that works finds the source that exists: {outcomes:?}"
                );
            }
            (
                TreeVerdict::Removed {
                    ..
                },
                false,
                false,
            ) => {}
            (other, was_closed, had_alive) => {
                panic!("closed={was_closed} with_alive={had_alive}: {other:?}")
            }
        }
        assert_eq!(
            tree.exists(),
            *closed || *with_alive,
            "the tree is on disk exactly when it was kept"
        );
    }
}

/// Medium 1 of the alpha.22 read:
/// a profile directory four levels down is never entered by the walk,
/// so a tree whose only existing lead is there is read as a tree whose leads are gone.
/// The control moves the same file to a profile directory three levels down,
/// where the walk enters and finds the source.
#[test]
fn a_real_pass_keeps_a_tree_whose_only_live_lead_is_below_the_depth_the_walk_enters() {
    let root = scratch();
    let alive: PathBuf = root.path().join("alive/src/lib.rs");
    fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
    fs::write(&alive, b"").expect("source");
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000022", None);
    let gone: PathBuf = root.path().join("gone/src/lib.rs");
    fs::write(
        tree.join("debug").join("deps").join("alpha.d"),
        format!("{}/alpha.d: {}\n\n", tree.display(), gone.display()),
    )
    .expect("dependency information");
    let deep: PathBuf = tree.join("x").join("y").join("z").join("release");
    fs::create_dir_all(
        deep.join("build")
            .join("deep")
            .join("00000000000000aa")
            .join("out"),
    )
    .expect("the deep unit");
    fs::write(
        deep.join("build")
            .join("deep")
            .join("00000000000000aa")
            .join("out")
            .join("deep.d"),
        format!("{}/deep.d: {}\n\n", tree.display(), alive.display()),
    )
    .expect("dependency information");
    age_everything(&tree, NOW - 10 * DAY);
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(kept) => assert!(
            kept.why.contains(&format!("{deep:?}")),
            "the reason names the profile directory the walk does not enter: {outcomes:?}"
        ),
        other => panic!("a profile directory four levels down was never read: {other:?}"),
    }
    assert!(tree.exists());
}

/// Medium 2 of the alpha.22 read:
/// every tree was read before any tree was judged,
/// so a pass that spent its deadline reading judged nothing,
/// recorded no position,
/// and the next pass started at the same tree again.
/// The clock is this control's own (`arm_lean_clock_after_trees`),
/// because no test can make an `Instant` pass between two reads:
/// it reads as past its deadline once one tree has been read.
/// The first tree is read and judged before the clock moves,
/// and the second is not read at all.
/// Neither tree holds a unit,
/// so the idleness read asks the clock nothing and the count is one tree's own.
#[test]
fn a_pass_whose_deadline_lands_between_two_trees_judges_the_first_and_keeps_no_other() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let mut made: Vec<PathBuf> = Vec::new();
    for relative in ["ab/00000000000031", "ab/00000000000032"] {
        let tree: PathBuf = base.join(relative);
        make_profile(&tree, "debug");
        fs::write(tree.join(LEDGER_FILE), format!("{}\n", alive.display())).expect("ledger");
        age_everything(&tree, NOW - 5 * DAY);
        made.push(tree);
    }
    let first: PathBuf = made[0].clone();
    let second: PathBuf = made[1].clone();
    crate::failpoints::idle_tree_reads::arm_lean_clock_after_trees(1);
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(600)),
        &mut log,
    );
    assert_eq!(
        collection.judged, 1,
        "the deadline landed after the first tree, which is judged: {:?}",
        collection.outcomes
    );
    assert_eq!(
        collection.outcomes.len(),
        1,
        "no tree after the one the clock stopped the pass at is judged: {:?}",
        collection.outcomes
    );
    assert_eq!(
        collection.outcomes[0].tree, first,
        "{:?}",
        collection.outcomes
    );
    assert!(
        matches!(collection.outcomes[0].verdict, TreeVerdict::Keep(_)),
        "{:?}",
        collection.outcomes
    );
    assert!(
        second.exists() && first.exists(),
        "a dry run removes nothing"
    );
}

/// Medium 2 of the alpha.22 read,
/// the other arm:
/// a deadline already spent when the pass starts reads no tree and judges none,
/// so the position it started at stands.
/// The control that this is the clock and not the fixture is the arm above,
/// which judges one tree with the same fixtures.
#[test]
fn a_pass_whose_deadline_is_already_spent_judges_nothing() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000033", &alive, 5 * DAY);
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::ZERO),
        &mut log,
    );
    assert_eq!(collection.judged, 0, "{collection:?}");
    assert!(collection.outcomes.is_empty(), "{collection:?}");
    assert!(tree.exists(), "a tree the pass never judged is not removed");
}

/// Medium 2 of the alpha.22 read,
/// the third arm:
/// a tree whose read the deadline stopped is kept under its own reason,
/// which names what the read stopped at,
/// rather than judged on the leads of the files that were read.
/// The deadline here is one that has already passed,
/// so `workspace_of` answers at the first read it would make,
/// which is the walk that finds the tree's profile directories:
/// a walk the deadline stopped is no walk,
/// and the reason names the tree it did not finish.
#[test]
fn a_tree_whose_read_the_deadline_stopped_is_kept_and_what_stopped_it_is_named() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000034", None);
    let gone: PathBuf = root.path().join("gone/src/lib.rs");
    let file: PathBuf = tree.join("debug").join("deps").join("alpha.d");
    fs::write(
        &file,
        format!("{}/alpha.d: {}\n\n", tree.display(), gone.display()),
    )
    .expect("dependency information");
    let answer: Workspace = workspace_of(
        &Tree {
            path: tree.clone(),
            kind: TreeKind::Legacy,
        },
        &fixture_scopes(&base),
        &Deadline::after(Duration::ZERO),
    );
    match answer {
        Workspace::UnreadFolder {
            folder: named,
            why,
        } => {
            assert_eq!(
                named, tree,
                "the answer names the tree whose profile directories were not all found"
            );
            assert!(
                why.contains("deadline"),
                "the answer says the deadline stopped the read: {why}"
            );
        }
        other => panic!("a read the deadline stopped is not a read of the whole tree: {other:?}"),
    }
    // The control: the same tree read with a deadline that has not passed answers the lead its file names.
    let read: Workspace = workspace_of(
        &Tree {
            path: tree,
            kind: TreeKind::Legacy,
        },
        &fixture_scopes(&base),
        &Deadline::after(Duration::from_secs(600)),
    );
    assert!(
        matches!(read, Workspace::Lead { .. }),
        "the same file read whole names its gone source as a lead: {read:?}"
    );
}

/// Low 1 of the alpha.22 read:
/// a profile directory with no Cargo lock file cannot be locked,
/// so every real pass skipped the tree it belongs to,
/// and a dry run listed it as one it would remove.
/// The two runs now say the same sentence about the same directory,
/// and the control is a tree whose profile directories all hold a lock file,
/// which both runs judge.
#[test]
fn a_dry_run_skips_a_tree_whose_profile_directory_has_no_lock_file_as_a_real_pass_does() {
    let root = scratch();
    for (index, lockless) in [true, false].iter().enumerate() {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = make_tree(&base, "ab/00000000000061", None);
        if *lockless {
            // A directory Cargo writes inside a profile directory, above a profile directory that has its lock:
            // the walk stops at the first one it finds, and this one cannot be locked.
            let marked: PathBuf = tree.join("pkg").join("foo-0.1.0");
            fs::create_dir_all(marked.join("deps")).expect("the marker");
            fs::remove_file(tree.join("debug").join(BUILD_LOCK)).expect("the lock file goes");
        }
        // Past the period a tree nothing identifies waits, so only the lock file stands between it and a removal.
        age_everything(&tree, NOW - (UNIDENTIFIED_IDLE + 2 * DAY));
        let (dry, dry_log) = collect_reporting(&base, &[], true);
        let (real, real_log) = collect_reporting(&base, &[], false);
        if *lockless {
            let dry_verdict: TreeVerdict = verdict_of(&dry.outcomes, &tree);
            let real_verdict: TreeVerdict = verdict_of(&real.outcomes, &tree);
            let TreeVerdict::Skip(dry_why) = dry_verdict else {
                panic!("a dry run does not list a tree it would not remove: {dry_verdict:?}");
            };
            let TreeVerdict::Skip(real_why) = real_verdict else {
                panic!("a real pass skips it: {real_verdict:?}");
            };
            assert_eq!(
                dry_why, real_why,
                "the two runs say the same sentence about the same directory"
            );
            assert!(
                dry_why.contains("no Cargo lock file"),
                "the sentence says why: {dry_why}"
            );
            assert!(tree.exists(), "nothing removed it");
        } else {
            assert!(
                matches!(
                    verdict_of(&dry.outcomes, &tree),
                    TreeVerdict::Removed { .. }
                ),
                "the control: with every lock file there a dry run judges the tree: {:?}",
                dry.outcomes
            );
            assert!(
                matches!(
                    verdict_of(&real.outcomes, &tree),
                    TreeVerdict::Removed { .. }
                ),
                "and a real pass removes it: {:?} {:?}",
                real.outcomes,
                real_log
            );
            assert!(!tree.exists());
        }
        assert!(
            dry_log.iter().all(|line| {
                return !line.starts_with("would remove tree ");
            }) || !*lockless,
            "{dry_log:?}"
        );
    }
}

/// Low 1 of the alpha.23 read:
/// the line says the trees were judged on a gone absolute lead while their files also listed relative prerequisites,
/// and it counted only the trees a dry run would remove or a real pass removed,
/// so a tree kept inside its period on that same evidence was missing from the number the owner weighs the bar from.
/// Both trees here are judged on that evidence,
/// one past the bar and one inside it,
/// and the count is two.
#[test]
fn the_count_of_trees_judged_on_a_gone_lead_with_relative_prerequisites_holds_the_kept_ones_too() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here/src/lib.rs");
    for (relative, idle) in [("ab/00000000000061", 10 * DAY), ("ab/00000000000062", DAY)] {
        let tree: PathBuf = make_tree(&base, relative, None);
        let file: PathBuf = tree.join("debug").join("deps").join("alpha.d");
        fs::create_dir_all(file.parent().expect("deps")).expect("deps");
        fs::write(
            &file,
            format!(
                "{}/alpha.d: {} src/lib.rs\n\n",
                tree.display(),
                gone.display()
            ),
        )
        .expect("dependency information");
        age_everything(&tree, NOW - idle);
    }
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut log,
    );
    assert_eq!(collection.judged, 2, "{collection:?}");
    assert_eq!(
        collection.outcomes.len(),
        2,
        "the control the count is read against: both trees are judged: {:?}",
        collection.outcomes
    );
    assert_eq!(
        collection.gone_lead_with_relative, 2,
        "both trees are judged on the same evidence, one removed and one kept inside its period: {:?}",
        collection.outcomes
    );
}

/// Low 2 of the alpha.23 read:
/// the line `read the recorded workspace of N trees in S s` printed how many trees the pass was given,
/// not how many it read,
/// and it is the line a live pass's cold cost is measured against.
/// The clock here lands after the second of three trees,
/// so two are read and the line says two.
#[test]
fn the_reading_line_counts_the_trees_whose_workspace_was_read() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    // What: three trees with a profile directory and a ledger and no unit, so the clock is read between two trees rather than inside a
    // unit walk.
    // Why: the reading line is the subject here, and a deadline that lands inside a tree's own idleness read would leave that tree
    // unjudged for a reason that is no part of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const relative of ['ab/00000000000063', 'ab/00000000000064', 'ab/00000000000065']) { const tree = join(base, relative); makeProfile(tree, 'debug'); writeFileSync(join(tree, LEDGER_FILE), `${alive}\n`); ageEverything(tree, NOW - 5 * DAY); }
    // ```
    for relative in [
        "ab/00000000000063",
        "ab/00000000000064",
        "ab/00000000000065",
    ] {
        let tree: PathBuf = base.join(relative);
        make_profile(&tree, "debug");
        fs::write(tree.join(LEDGER_FILE), format!("{}\n", alive.display())).expect("ledger");
        age_everything(&tree, NOW - 5 * DAY);
    }
    crate::failpoints::idle_tree_reads::arm_lean_clock_after_trees(2);
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(600)),
        &mut log,
    );
    crate::failpoints::idle_tree_reads::disarm_lean_clock();
    assert_eq!(collection.judged, 2, "{collection:?}");
    assert_eq!(trees_of(&base).len(), 3, "three trees were given");
    let line: &String = log
        .iter()
        .find(|line| {
            return line.contains("read the recorded workspace of");
        })
        .expect("the pass prints the line");
    assert!(
        line.contains("read the recorded workspace of 2 trees"),
        "the line counts the trees whose workspace was read, and three were given: {line}"
    );
}

/// Low 3 of the alpha.23 read:
/// a tree that was gone before the pass judged it left the pass saying its deadline had passed,
/// and recording a position the deadline never stopped it at.
/// The tree is listed and then removed before the pass judges it,
/// which is what a second pass or a person does between a listing and a judgement.
/// It counts as judged,
/// so the pass is finished,
/// and the control is the same fixture with the tree there,
/// which is judged too.
#[test]
fn a_tree_gone_before_it_was_judged_counts_as_judged_and_leaves_no_deadline_line() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000066", &alive, 5 * DAY);
    let trees: Vec<Tree> = trees_of(&base);
    fs::remove_dir_all(&tree).expect("the tree goes between the listing and the judgement");
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(600),
        start: root.path().to_path_buf(),
        why_trees: Vec::new(),
    };
    let report: MechanismReport = tree_report(
        &trees,
        0,
        &options,
        &Deadline::after(options.deadline),
        &real_environment(),
        &fixture_scopes(&base),
        &Pins::from_names(&HashSet::new()),
    );
    assert_eq!(report.resume_after, None, "{:?}", report.lines);
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("1 of 1 trees judged");
        }),
        "{:?}",
        report.lines
    );
    assert!(
        !report.lines.iter().any(|line| {
            return line.contains("the deadline passed");
        }),
        "no deadline passed: {:?}",
        report.lines
    );
}

/// Low 4 of the alpha.23 read:
/// a removal on a retired toolchain said its toolchain was retired and never whether the workspace exists,
/// so the dry run a person reads showed a live workspace's tree and a gone one's alike.
/// The control is the same tree under a toolchain nothing retired,
/// whose reason names the workspace it kept.
#[test]
fn a_removal_on_a_retired_toolchain_says_whether_the_workspace_exists() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("workspace-that-still-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let retired: String = String::from("nightly-2026-11-16");
    let tree: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-2026-11-16/ab/00000000000067",
        &alive,
        5 * DAY,
    );
    let mut retired_names: HashSet<String> = HashSet::new();
    retired_names.insert(retired.clone());
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &retired_names,
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut log,
    );
    let why: String = match &collection.outcomes[0].verdict {
        TreeVerdict::Removed {
            reason,
            ..
        } => reason.clone(),
        other => panic!("{other:?}"),
    };
    assert!(why.contains("its toolchain is retired"), "{why}");
    assert!(
        why.contains(&format!("{}", alive.display())),
        "the line says the workspace exists: {why}"
    );
    assert!(tree.exists(), "a dry run removes nothing");
    // The control: the same tree under no retired toolchain is kept, and its reason names the workspace.
    let mut second_log: Vec<String> = Vec::new();
    let second: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut second_log,
    );
    match &second.outcomes[0].verdict {
        TreeVerdict::Keep(kept) => assert!(
            kept.why.contains(&format!("{}", alive.display())),
            "{}",
            kept.why
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_keyed_folder_whose_ledger_cannot_be_read_is_kept_before_the_retired_toolchain_arm() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let workspace: PathBuf = root.path().join("live-workspace");
    fs::create_dir_all(&workspace).expect("the workspace");
    let tree: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-2026-11-16/ab/00000000000081",
        &workspace,
        10 * DAY,
    );
    // What: the ledger a keyed folder holds, at a mode that denies every read of it.
    // Why: the tree is judged under a retired toolchain, and the arm that keeps a tree whose record could not be read was asked
    // after the retired one, so a tree the pass could not judge was removed on a retirement although the record said otherwise
    // (Medium 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(join(tree, LEDGER_FILE), 0o000);
    // ```
    let ledger: PathBuf = tree.join(LEDGER_FILE);
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o000)).expect("mode");
    // What: whether this account reads the mode-000 ledger anyway occupies this control.
    // Why: a run as root does, and the ledger is then read instead of refused (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(ledger)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if fs::read(&ledger).is_ok() {
        fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).expect("mode");
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so the ledger cannot be shown unreadable",
        );
    }
    let outcomes: Vec<TreeOutcome> = collect(&base, &["nightly-2026-11-16"], true);
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).expect("mode");
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(kept) => {
            assert_eq!(kept.cause, KeepCause::UnreadInformation, "{kept:?}");
            assert!(
                kept.why.contains(&ledger.display().to_string()),
                "{}",
                kept.why
            );
            assert!(
                kept.why.contains("could not be read"),
                "the line says the record was not read: {}",
                kept.why
            );
        }
        other => panic!("a tree whose record nothing could read is kept: {other:?}"),
    }
    // The control: the same folder with a readable record and a gone workspace under a retired toolchain goes.
    let second: Vec<TreeOutcome> = collect(&base, &["nightly-2026-11-16"], true);
    assert!(
        matches!(verdict_of(&second, &tree), TreeVerdict::Removed { .. }),
        "{second:?}"
    );
}

#[test]
fn a_removal_on_a_retired_toolchain_says_which_state_the_workspace_it_knows_is_in() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("gone-workspace");
    let retired: &[&str] = &["nightly-2026-11-16"];
    let named_by_its_ledger: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-2026-11-16/ab/00000000000082",
        &gone,
        10 * DAY,
    );
    // What: a keyed folder from before the record whose dependency information names one source that is gone.
    // Why: the line a person reads said nothing when the workspace was gone and when nothing named it, and silence read as "the
    // workspace is gone" for both (Low 4 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const led = aged_tree(base, 'toolchain/nightly-x/ab/00000000000083', gone, 10 * DAY); rmSync(join(led, LEDGER_FILE)); writeDepFile(led, gone);
    // ```
    let named_by_its_leads: PathBuf = make_tree(
        &base,
        "toolchain/nightly-2026-11-16/ab/00000000000083",
        None,
    );
    let file: PathBuf = named_by_its_leads
        .join("debug")
        .join("build")
        .join("alpha")
        .join("00000000000000aa")
        .join("out")
        .join("alpha.d");
    fs::create_dir_all(file.parent().expect("the unit's out folder")).expect("out folder");
    fs::write(&file, format!("o: {}/src/lib.rs\n", gone.display()))
        .expect("dependency information");
    age_everything(&named_by_its_leads, NOW - 10 * DAY);
    let outcomes: Vec<TreeOutcome> = collect(&base, retired, true);
    let ledger_line: String = match verdict_of(&outcomes, &named_by_its_ledger) {
        TreeVerdict::Removed {
            reason,
            ..
        } => reason,
        other => panic!("{other:?}"),
    };
    assert!(
        ledger_line.contains(&format!("its workspace {} is gone", gone.display())),
        "the line says the workspace is gone: {ledger_line}"
    );
    let lead_line: String = match verdict_of(&outcomes, &named_by_its_leads) {
        TreeVerdict::Removed {
            reason,
            ..
        } => reason,
        other => panic!("{other:?}"),
    };
    // What: a tree whose files name only a prerequisite that is gone says which prerequisite it is.
    // Why: the line said `and its workspace is unknown` for it, which the README read as "nothing names it"
    // (Low 4 of the second-pass read of `0.1.5-alpha.25`).
    //
    // What: a tree whose files name only a prerequisite that is gone says which prerequisite it is.
    // Why: the line said `and its workspace is unknown` for it, which the README read as "nothing names it"
    // (Low 4 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(leadLine.includes(`the prerequisite "${gone}/src/lib.rs" its dependency information lists is gone`));
    // ```
    assert!(
        lead_line.contains(&format!(
            "the prerequisite {:?} its dependency information lists is gone",
            gone.join("src").join("lib.rs")
        )),
        "the line names the gone prerequisite its files list: {lead_line}"
    );
}

//region The four call sites that read an absence, each held by a control that reddens when the reading goes back to `missing`

/// What:
/// `fn an_empty_folder(root: &Path, name: &str) -> PathBuf` is a folder that exists and holds nothing,
/// which is the state a file system that is not mounted leaves behind.
/// Why:
/// Every control below puts the workspace or the source it hides under such a folder,
/// and each names it so a reader can see which state the control built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEmptyFolder = (root: string, name: string): string => { const folder = join(root, name); mkdirSync(folder, { recursive: true }); return folder; };
/// ```
fn an_empty_folder(
    root: &Path,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = root.join(name);
    fs::create_dir_all(&folder).expect("an empty folder");
    return folder;
}

/// The call site in `qualifies` that keeps a tree whose ledger names a workspace that is not confirmed gone.
/// A revert to `missing` reads the workspace as deleted and removes the tree at the idle bar.
#[test]
fn a_tree_whose_ledger_workspace_is_not_confirmed_gone_is_kept_for_the_workspace() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let hidden: PathBuf = an_empty_folder(root.path(), "a-file-system-that-is-away").join("ws");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000101", &hidden, 10 * DAY);
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(why) => {
            assert_eq!(
                why.cause,
                KeepCause::WorkspacePresent,
                "a workspace that cannot be shown to be gone keeps its tree: {outcomes:?}"
            );
            assert!(
                why.why.contains("cannot be shown to be gone"),
                "the line says the workspace was not confirmed gone: {outcomes:?}"
            );
        }
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        tree.exists(),
        "a tree whose workspace may be on a file system that is not mounted is not removed"
    );
}

/// The call site in `qualifies` that keeps a tree whose only lead is a source that is not confirmed gone.
/// A revert to `missing` reads the source as deleted and removes the tree at the seven-day bar.
#[test]
fn a_tree_whose_only_lead_is_not_confirmed_gone_is_kept_for_the_lead() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let hidden: PathBuf = an_empty_folder(root.path(), "a-file-system-that-is-away")
        .join("a-workspace")
        .join("src")
        .join("lib.rs");
    let tree: PathBuf = make_tree(&base, "ab/00000000000102", None);
    let file: PathBuf = tree.join("debug").join("deps").join("alpha.d");
    fs::create_dir_all(file.parent().expect("deps")).expect("deps");
    fs::write(
        &file,
        format!("{}/alpha.d: {}\n\n", tree.display(), hidden.display()),
    )
    .expect("dependency information");
    age_everything(&tree, NOW - 10 * DAY);
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(why) => {
            assert_eq!(
                why.cause,
                KeepCause::PrerequisitePresent,
                "a prerequisite that cannot be shown to be gone keeps its tree: {outcomes:?}"
            );
        }
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        tree.exists(),
        "the tree whose lead may be away is not removed"
    );
}

/// The call site that counts a tree judged on a gone absolute lead whose files also list relative prerequisites.
/// A revert to `missing` counts a lead on a file system that is not mounted as gone,
/// and the owner weighs the bar on that number.
#[test]
fn a_lead_that_is_not_confirmed_gone_is_not_counted_as_a_gone_one() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let hidden: PathBuf = an_empty_folder(root.path(), "a-file-system-that-is-away")
        .join("a-workspace")
        .join("src")
        .join("lib.rs");
    let tree: PathBuf = make_tree(&base, "ab/00000000000103", None);
    let file: PathBuf = tree.join("debug").join("deps").join("alpha.d");
    fs::create_dir_all(file.parent().expect("deps")).expect("deps");
    fs::write(
        &file,
        format!(
            "{}/alpha.d: {} src/lib.rs\n\n",
            tree.display(),
            hidden.display()
        ),
    )
    .expect("dependency information");
    age_everything(&tree, NOW - 10 * DAY);
    let mut log: Vec<String> = Vec::new();
    let collection: TreeCollection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &fixture_scopes(&base),
        &HashSet::new(),
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut log,
    );
    assert_eq!(collection.judged, 1, "{collection:?}");
    assert_eq!(
        collection.gone_lead_with_relative, 0,
        "a lead that cannot be shown to be gone is not evidence of a gone one: {:?}",
        collection.outcomes
    );
}

/// The call site in `records_a_workspace_inside`:
/// a record that names a workspace that is not confirmed gone stays a guard,
/// and a revert to `missing` throws that record away with the tree.
/// Both trees are under a retired toolchain,
/// because that is the one arm a tree whose record names an unconfirmed workspace reaches the guard from:
/// a tree the pass keeps for its own workspace never asks whether its record guards another.
#[test]
fn a_record_that_guards_a_workspace_that_is_not_confirmed_gone_stays_a_guard() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let outer: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000104",
        &root.path().join("gone"),
        5 * DAY,
    );
    let inside: PathBuf = an_empty_folder(&outer, "a-file-system-that-is-away").join("ws");
    let holder: PathBuf = aged_tree(
        &base,
        "toolchain/nightly-old/ab/00000000000105",
        &inside,
        5 * DAY,
    );
    let outcomes: Vec<TreeOutcome> = collect(&base, &["nightly-old"], false);
    match verdict_of(&outcomes, &holder) {
        TreeVerdict::Keep(why) => assert_eq!(
            why.cause,
            KeepCause::GuardsAnotherTree,
            "the record stays a guard while the workspace it names may be on a file system that is not mounted: {outcomes:?}"
        ),
        other => panic!("{} got {other:?}", holder.display()),
    }
    assert!(
        outcomes.iter().any(|outcome| return outcome.tree == outer),
        "the control the guard is read against: the other tree is judged too: {outcomes:?}"
    );
}

//endregion

//region A file system that left while the pass ran

#[test]
fn a_tree_whose_workspace_is_under_a_file_system_that_left_since_the_pass_started_is_kept() {
    // What: the pass read its mount table while a file system was mounted at the folder that holds the workspace, and that file
    // system was unmounted while the pass ran, so the workspace is missing and the folder that held it is no longer the root of a
    // mount.
    // Why: the answer `Gone` rested on the table the pass began with, and the tree went with it at its seven days while the
    // workspace was only away (H-1 of the second-pass read of `0.1.5-alpha.30`, issue 6842).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdirSyncUnder(root, 'a-file-system-that-left'); const tree = agedTree(base, 'ab/00000000000106', join(folder, 'ws'), 10 * DAY); install({ mounted: names([folder]), declared: names([]), remembered: names([folder]) }); installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: [] }); assert(verdictOf(collect(base, [], false), tree).keep.cause === 'workspace-present');
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folder: PathBuf = root.path().join("a-file-system-that-left");
    fs::create_dir_all(&folder).expect("the mount point");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000106", &folder.join("ws"), 10 * DAY);
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        crate::lean_test_support::named(&[&folder]),
        crate::lean_test_support::named(&[]),
        crate::lean_test_support::named(&[&folder]),
    ));
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(Vec::new()));
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(why) => {
            assert_eq!(
                why.cause,
                KeepCause::WorkspacePresent,
                "a workspace whose file system left during the pass keeps its tree: {outcomes:?}"
            );
            assert!(
                why.why.contains("left while the pass ran"),
                "the line says the file system left while the pass ran: {why:?}"
            );
        }
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        tree.exists(),
        "the tree whose workspace is only away is not removed"
    );
}

#[test]
fn a_tree_whose_workspace_is_gone_under_a_file_system_mounted_now_is_still_removed() {
    // What: the control of the state above: the same table, and a file system still mounted at the folder the workspace was deleted
    // from.
    // Why: a mend that kept every absence under a folder the table named would never remove a tree whose workspace was deleted from
    // inside a mounted file system, which is the removal the mounted arm of the rule exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdirSyncUnder(root, 'a-file-system-that-is-mounted'); const tree = agedTree(base, 'ab/00000000000107', join(folder, 'ws'), 10 * DAY); install({ mounted: names([folder]), declared: names([]), remembered: names([]) }); installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: [folder] }); assert('removed' in verdictOf(collect(base, [], false), tree));
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folder: PathBuf = root.path().join("a-file-system-that-is-mounted");
    fs::create_dir_all(&folder).expect("the mount point");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000107", &folder.join("ws"), 10 * DAY);
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        crate::lean_test_support::named(&[&folder]),
        crate::lean_test_support::named(&[]),
        crate::lean_test_support::named(&[]),
    ));
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(vec![folder.clone()]));
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Removed {
            reason,
            ..
        } => assert!(
            reason.contains(&format!(
                "its workspace {} is gone",
                folder.join("ws").display()
            )),
            "the line says the workspace is gone: {reason}"
        ),
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        !tree.exists(),
        "a workspace gone from inside a mounted file system still loses its tree"
    );
}

#[test]
fn a_tree_the_rule_qualified_while_the_file_system_was_mounted_is_kept_when_it_left_before_the_rename()
 {
    // What: the rule asked about the workspace while a file system was mounted at the folder that held it, and that file system went
    // between that question and the last look the removal takes before its rename.
    // Why: the removal is a protocol of several steps (the locks, the second activity read, the process scan, the identity and the
    // rename), and a file system unmounted inside it was still read as mounted, so the tree went although its workspace only went
    // away with its file system (issue 6856).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdirSyncUnder(root, 'a-file-system-that-left-before-the-rename'); const tree = agedTree(base, 'ab/00000000000110', join(folder, 'ws'), 10 * DAY); install({ mounted: names([folder]), declared: names([]), remembered: names([]) }); installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: [folder] }); armAFileSystemLeavingAtTheRemoval(); const outcomes = collect(base, [], false); assert('skip' in verdictOf(outcomes, tree)); assert(existsSync(tree));
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folder: PathBuf = root
        .path()
        .join("a-file-system-that-left-before-the-rename");
    fs::create_dir_all(&folder).expect("the mount point");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000110", &folder.join("ws"), 10 * DAY);
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        crate::lean_test_support::named(&[&folder]),
        crate::lean_test_support::named(&[]),
        crate::lean_test_support::named(&[]),
    ));
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(vec![folder.clone()]));
    crate::failpoints::idle_tree_reads::arm_a_file_system_leaving_at_the_removal();
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Skip(why) => {
            assert!(
                why.contains(&folder.display().to_string()),
                "the line names the folder a person mounts: {why:?}"
            );
        }
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        tree.exists(),
        "a tree whose reason was decided before its file system left is not removed"
    );
}

//endregion

//region A workspace reached through a bind mount of a path written another way

/// What:
/// `fn a_bind_table(folder: &str, bind_point: &Path) -> String` is a mount table's own text in which the root file system is
/// mounted at `/` and that file system's folder `folder` is bound onto `bind_point`.
/// Why:
/// The state issue 6843 names is a bind mount of a folder below a mount point whose file system is away,
/// and the table's own text is the only way a control can write one without mounting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBindTable = (folder: string, bindPoint: string): string => `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n106 46 8:1 ${folder} ${bindPoint} rw,relatime - ext4 /dev/sda1 rw\n`;
/// ```
fn a_bind_table(
    folder: &str,
    bind_point: &Path,
) -> String {
    return format!(
        "36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n106 46 8:1 {folder} {bind_point} rw,relatime - ext4 /dev/sda1 rw\n",
        bind_point = bind_point.display()
    );
}

#[test]
fn a_tree_whose_workspace_is_reached_through_a_bind_mount_of_an_away_dataset_is_kept() {
    // What: the workspace is named below a bind mount of a folder of the root file system, made while the dataset that holds the
    // workspace was away, and the record names that dataset.
    // Why: the bind mount point is the root of a mount now, so the rule answered `Gone` before it asked the record, and the tree went
    // at its seven days while the workspace was only away (H-2 of the second-pass read of `0.1.5-alpha.30`, issue 6843).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bind = mkdirSyncUnder(root, 'a-bind-mount'); const tree = agedTree(base, 'ab/00000000000108', join(bind, 'ws'), 10 * DAY); install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), names(['/data']))); installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: ['/', bind] }); assert(verdictOf(collect(base, [], false), tree).keep.cause === 'workspace-present');
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let bind_point: PathBuf = root.path().join("a-bind-mount");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000108", &bind_point.join("ws"), 10 * DAY);
    let table: String = a_bind_table("/data/x/y", &bind_point);
    crate::lean_mounts::install(
        crate::lean_mounts::MountTable::from_the_text_of_the_mount_table(
            &table,
            crate::lean_test_support::named(&[]),
            crate::lean_test_support::named(&[Path::new("/data")]),
        ),
    );
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(vec![
        PathBuf::from("/"),
        bind_point.clone(),
    ]));
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Keep(why) => {
            assert_eq!(
                why.cause,
                KeepCause::WorkspacePresent,
                "a workspace reached through a bind mount of the dataset that is away keeps its tree: {outcomes:?}"
            );
            assert!(
                why.why.contains("/data"),
                "the line names the folder a person mounts: {why:?}"
            );
        }
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        tree.exists(),
        "the tree whose workspace is only away is not removed"
    );
}

#[test]
fn a_tree_whose_workspace_is_reached_through_a_bind_mount_of_a_mounted_dataset_is_still_removed() {
    // What: the control of the state above: the dataset at `/data` is mounted, so the folder the bind shows is a folder of a live file
    // system, and the workspace below it was deleted.
    // Why: a mend that kept every absence under a bind mount would never remove a tree whose workspace was deleted from inside a
    // mounted file system, and a container's root mounted at a folder of its own would keep every tree below it for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bind = mkdirSyncUnder(root, 'a-bind-mount'); const tree = agedTree(base, 'ab/00000000000109', join(bind, 'ws'), 10 * DAY); const table = `36 35 8:1 / / rw - ext4 /dev/sda1 rw\n200 36 8:2 / /data rw - ext4 /dev/loop0 rw\n106 46 8:2 /x/y ${bind} rw - ext4 /dev/loop0 rw\n`; install(fromTheTextOfTheMountTable(table, names([]), names(['/data']))); installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: ['/', '/data', bind] }); assert('removed' in verdictOf(collect(base, [], false), tree));
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let bind_point: PathBuf = root.path().join("a-bind-mount");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let tree: PathBuf = aged_tree(&base, "ab/00000000000109", &bind_point.join("ws"), 10 * DAY);
    let table: String = format!(
        "36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n200 36 8:2 / /data rw,relatime - ext4 /dev/loop0 rw\n106 46 8:2 /x/y {bind_point} rw,relatime - ext4 /dev/loop0 rw\n",
        bind_point = bind_point.display()
    );
    crate::lean_mounts::install(
        crate::lean_mounts::MountTable::from_the_text_of_the_mount_table(
            &table,
            crate::lean_test_support::named(&[]),
            crate::lean_test_support::named(&[Path::new("/data")]),
        ),
    );
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(vec![
        PathBuf::from("/"),
        PathBuf::from("/data"),
        bind_point.clone(),
    ]));
    let outcomes: Vec<TreeOutcome> = collect(&base, &[], false);
    match verdict_of(&outcomes, &tree) {
        TreeVerdict::Removed {
            reason,
            ..
        } => assert!(
            reason.contains(&format!(
                "its workspace {} is gone",
                bind_point.join("ws").display()
            )),
            "the line says the workspace is gone: {reason}"
        ),
        other => panic!("{} got {other:?}", tree.display()),
    }
    assert!(
        !tree.exists(),
        "a workspace gone from inside the file system a bind mount leads into still loses its tree"
    );
}

//endregion

/// What:
/// the order a pass judges the trees of its window in decides when the space comes out of it.
/// Why:
/// Measured 2026-11-12 on this host,
/// a pass in the file system's own order judged 12,555 of 56,521 trees in 1,190 s,
/// freed 5.36 GiB in two trees,
/// and reached the first of them 610 s in,
/// because the front of that order is the newest worktrees.
/// The fixture's paths run the other way from its ages,
/// so a pass in path order judges the youngest tree first and this control reddens.
/// The youngest tree is also kept from its own directories rather than from the walk over its units.
#[test]
fn the_pass_judges_the_oldest_idle_trees_before_the_younger_ones() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    // The path order is the age order reversed: the youngest tree sorts first.
    let youngest: PathBuf = aged_tree(&base, "ab/00000000000071", &gone, DAY);
    let middle: PathBuf = aged_tree(&base, "ab/00000000000072", &gone, 10 * DAY);
    let oldest: PathBuf = aged_tree(&base, "ab/00000000000073", &gone, 30 * DAY);
    let (collection, _log) = collect_reporting(&base, &[], true);
    let judged: Vec<PathBuf> = collection
        .outcomes
        .iter()
        .map(|outcome| return outcome.tree.clone())
        .collect();
    assert_eq!(
        judged,
        vec![oldest.clone(), middle.clone(), youngest.clone()],
        "the oldest write is judged first, whatever the path order says: {:?}",
        collection.outcomes
    );
    // Both trees past their period would go, and the young one is kept for the time its own directories carry.
    assert!(
        matches!(
            verdict_of(&collection.outcomes, &oldest),
            TreeVerdict::Removed { .. }
        ),
        "{:?}",
        collection.outcomes
    );
    let kept: TreeVerdict = verdict_of(&collection.outcomes, &youngest);
    match &kept {
        TreeVerdict::Keep(reason) => assert!(
            reason
                .why
                .contains("the newest write among its own directories"),
            "the young tree is kept from its own directories: {}",
            reason.why
        ),
        other => panic!("a tree inside its period is kept: {other:?}"),
    }
}

/// What:
/// a tree whose own directories were last written within its idle period cannot be old enough to go,
/// so the walk over every unit it holds is not needed to know it.
/// Why:
/// That walk is the expensive half of a pass over fifty thousand trees.
/// The fixture gives both trees a unit folder nothing can list,
/// which is the state the walk answers with a reason of its own:
/// the young tree is kept from its directories and names them,
/// and the older one falls through to the walk,
/// which keeps it for the folder.
/// A hint read as proof,
/// or a walk skipped for every tree,
/// would answer the same sentence for both.
#[test]
fn a_unit_folder_nothing_can_list_keeps_a_young_tree_from_its_directories_and_an_older_one_from_the_walk()
 {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    let young: PathBuf = aged_tree(&base, "ab/00000000000074", &gone, DAY);
    let older: PathBuf = aged_tree(&base, "ab/00000000000075", &gone, 10 * DAY);
    let mut closed: Vec<PathBuf> = Vec::new();
    for (tree, idle) in [(&young, DAY), (&older, 10 * DAY)] {
        // What: the folder is made and the tree aged before it is closed, because a folder nothing may list cannot be written into.
        // Why: a walk over a unit that cannot be listed is the one answer the walk gives that the hint does not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = join(tree, 'debug', '.fingerprint', 'a-unit-that-cannot-be-listed'); mkdirSync(unit, { recursive: true }); ageEverything(tree, NOW - idle); close(unit, 0o000);
        // ```
        let unit: PathBuf = tree
            .join("debug")
            .join(".fingerprint")
            .join("a-unit-that-cannot-be-listed");
        fs::create_dir_all(&unit).expect("the unit folder");
        age_everything(tree, NOW - idle);
        close(&unit, 0o000);
        // What: whether this account lists the mode-000 folder anyway occupies this control.
        // Why: a run as root does, and the folder cannot be shown unlistable (issue 7132).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readdirSync(unit)) skipOrFail('this account may list a folder of mode 0o000...')
        // ```
        if fs::read_dir(&unit).is_ok() {
            close(&unit, 0o700);
            skip_or_fail(
                "this account may list a folder of mode 0o000, as a test run as root does, so the folder cannot be shown unlistable",
            );
        }
        closed.push(unit);
    }
    let (collection, _log) = collect_reporting(&base, &[], true);
    // What: the folders are given back before anything else may read them, so the fixture is removed whole.
    // Why: a directory this user may not list is one only its owner can hand back, and the scratch root is this user's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const unit of closed) close(unit, 0o700);
    // ```
    for unit in &closed {
        close(unit, 0o700);
    }
    let young_verdict: TreeVerdict = verdict_of(&collection.outcomes, &young);
    match &young_verdict {
        TreeVerdict::Keep(reason) => {
            assert!(
                reason
                    .why
                    .contains("the newest write among its own directories"),
                "the young tree is kept without the walk over its units: {}",
                reason.why
            );
            assert!(
                !reason.why.contains("could not be listed"),
                "the walk was not made for a tree its own directories prove young: {}",
                reason.why
            );
        }
        other => panic!("a young tree is kept: {other:?}"),
    }
    let older_verdict: TreeVerdict = verdict_of(&collection.outcomes, &older);
    match &older_verdict {
        TreeVerdict::Keep(reason) => assert!(
            reason.why.contains("could not be listed"),
            "a tree past its period is walked, and the folder its walk could not list keeps it: {}",
            reason.why
        ),
        other => panic!("a tree whose walk was stopped by a folder is kept: {other:?}"),
    }
}

/// What:
/// a removal asks the walk for the tree's profile directories first,
/// because they are what its build locks are taken on.
/// Why:
/// A walk the deadline stopped found some of them and not the rest,
/// and a removal that locked the ones it found would rest on a proof it never finished making.
/// The answer names the walk,
/// and the tree is still there.
/// The control is the same call with a deadline that has not passed,
/// which reaches the locks.
#[test]
fn a_removal_whose_profile_walk_the_deadline_stopped_removes_nothing() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = aged_tree(
        &base,
        "ab/00000000000076",
        &root.path().join("gone"),
        5 * DAY,
    );
    let trash: PathBuf = base.join(crate::lean_removal::TRASH_DIRECTORY_NAME);
    let mut log: Vec<String> = Vec::new();
    let verdict: TreeVerdict = super::qualified_tree_removal::collect_one(
        &Tree {
            path: tree.clone(),
            kind: TreeKind::Legacy,
        },
        "its workspace is gone",
        &[],
        &trash,
        &real_environment(),
        NOW,
        IDLE,
        &Deadline::after(Duration::ZERO),
        &mut log,
    );
    match verdict {
        TreeVerdict::Skip(why) => assert!(
            why.contains("profile directories") && why.contains("nothing was removed"),
            "the answer names the walk the deadline stopped: {why}"
        ),
        other => panic!("a removal whose profile walk was stopped is a skip: {other:?}"),
    }
    assert!(tree.exists(), "nothing was removed");
}

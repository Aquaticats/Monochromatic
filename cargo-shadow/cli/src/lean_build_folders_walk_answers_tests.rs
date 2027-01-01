//! What:
//! The controls of what the build-folder step does when the walk over a folder does not finish,
//! when the run's deadline is already spent,
//! and when a folder went away after it was listed.
//! Why:
//! Each of these is a folder the step knows too little about to remove,
//! or one there is nothing left to remove of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a folder the walk did not finish is not removed', () => { ... })
//! ```

/// What:
///     `claim_candidate` is the question asked again right before a folder is moved into the trash,
///     `ClaimCandidateRequest` its inputs and `ClaimAttempt` its answer.
/// Why:
///     A removal whose walk was cut has to stop there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimCandidate } from './lean_build_folders/candidate.ts'
/// ```
use super::candidate::{
    ClaimAttempt,
    ClaimCandidateRequest,
    claim_candidate,
};
/// What:
///     `collect` runs the step over listed folders and `verdict_of` reads one verdict.
/// Why:
///     Several controls of the step share them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect, verdictOf } from './lean_build_folders_collect_fixture.ts'
/// ```
use super::lean_build_folders_collect_fixture::{
    collect,
    verdict_of,
};
/// What:
///     `FolderCollectionRequest` and `start_build_folders` are the step without waiting for its removals.
/// Why:
///     The spent deadline is asked of the step's own first half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startBuildFolders, FolderCollectionRequest } from './lean_build_folders.ts'
/// ```
use super::{
    FolderCollectionRequest,
    FolderKeepCause,
    FolderVerdict,
    start_build_folders,
};
/// What:
///     `list_trees` walks the build base,
///     and `PROFILE_DEPTH` is how many levels below a tree that walk enters.
/// Why:
///     A listing is what the step is given,
///     and the test that stands below the walk's depth takes that depth from its owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROFILE_DEPTH, listTrees } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::{
    PROFILE_DEPTH,
    list_trees,
};
/// What:
///     `Deadline` is the run's time limit.
/// Why:
///     Every walk asks it whether to go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
///     `now_seconds` is the moment now,
///     `DAY_SECONDS` a day,
///     and the free-room bound the room the step keeps.
/// Why:
///     The requests made here need them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nowSeconds, DAY_SECONDS } from './lean_identity.ts'
/// ```
use crate::lean_identity::now_seconds;
/// What:
///     `DAY_SECONDS` is the length of a day and `FREE_SPACE_BOUND_BYTES` the free room the step keeps.
/// Why:
///     The requests made here state both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DAY_SECONDS, FREE_SPACE_BOUND_BYTES } from './lean_policy.ts'
/// ```
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
};
/// What:
///     `ScanReport` is what a look through the process table found.
/// Why:
///     An empty one is a table with no user of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScanReport } from './lean_proc_scan.ts'
/// ```
use crate::lean_proc_scan::ScanReport;
/// What:
///     `UnreadTable` says the process table was not read whole.
/// Why:
///     The judgement takes the scan as a report or this refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable } from './lean_proc_scan.ts'
/// ```
use crate::lean_proc_scan::UnreadTable;
/// What:
///     `TRASH_DIRECTORY_NAME` is the folder a removal moves a tree into.
/// Why:
///     A removal that stopped leaves none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TRASH_DIRECTORY_NAME } from './lean_removal.ts'
/// ```
use crate::lean_removal::TRASH_DIRECTORY_NAME;
/// What:
///     `collection_lines` are the lines a run prints for a result.
/// Why:
///     The gone folder's control is about what a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectionLines } from './lean_run_folders.ts'
/// ```
use crate::lean_run_folders::collection_lines;
/// What:
///     The fixtures:
///     a deadline far in the future,
///     a build tree,
///     a profile directory and this machine's process and lock tables.
/// Why:
///     Trees as Cargo lays them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './lean_test_support.ts'
/// ```
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_profile,
    make_tree,
    real_environment,
};
/// What:
///     `scratch` makes one empty folder of this test's own,
///     removed when the test ends.
/// Why:
///     Every fixture stands in a folder nothing else uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts'
/// ```
use crate::test_scratch::scratch;
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The control makes folders and files of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `PathBuf` is an owned file system path (its sibling `&Path` only borrows one).
/// Why:
///     The control builds paths and keeps them across calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;
/// What:
///     `Duration` is a length of time.
/// Why:
///     A deadline of no time at all is a deadline already passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `#[test]` marks a function the test runner calls.
///     A folder whose only other profile directory stands below the depth the walk enters is kept by a real run,
///     and the reason names that directory.
/// Why:
///     The builds in it were never looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a real run keeps a folder with a profile directory the walk does not enter', () => { ... })
/// ```
#[test]
fn a_profile_directory_below_the_depth_the_walk_enters_keeps_its_folder_in_a_real_pass() {
    // What: `scratch()` makes a fresh folder, `make_tree(&base, .., None)` lends the base (`&`) and makes a tree with no
    // workspace record, and `join` extends a path.
    // The `for` loop with `0..PROFILE_DEPTH` runs once per level.
    // Why: the deep profile directory is one level below the last one the walk enters,
    // whatever that depth is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = makeTree(base, 'ab/00000000000022'); let holder = tree;
    // for (let level = 0; level < PROFILE_DEPTH; level++) holder = join(holder, `x${level}`);
    // const deep = makeProfile(holder, 'release')
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000022", None);
    let mut holder: PathBuf = tree.clone();
    for level in 0..PROFILE_DEPTH {
        holder = holder.join(format!("x{level}"));
    }
    let deep: PathBuf = make_profile(&holder, "release");
    // What: `list_trees(..).expect(..)` is the listing, or the test ends with that message.
    // Why: the step is given what the listing answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trees = listTrees(base, deadline)!
    // ```
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listed whole");

    let collection = collect(&base, &trees, false, &a_deadline_that_does_not_pass());

    // What: `match` picks the arm by the variant; `format!("{deep:?}")` is the path as a developer prints it, in quotes.
    // Why: kept as unreadable, naming the directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(verdictOf(collection, tree)).toMatchObject({ kept: 'unreadable' })
    // ```
    match verdict_of(&collection, &tree) {
        FolderVerdict::Keep(kept) => {
            assert_eq!(kept.cause, FolderKeepCause::Unreadable, "{kept:?}");
            assert!(kept.why.contains(&format!("{deep:?}")), "{}", kept.why);
        }
        other => panic!("a profile directory below the walk's depth was never read: {other:?}"),
    }
    assert!(tree.exists(), "{collection:?}");
}

/// What:
///     A run whose deadline has passed judges no folder,
///     says it was cut,
///     and removes nothing.
/// Why:
///     A folder the run had no time to look at is not one it decided about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a run whose deadline is already spent judges nothing', () => { ... })
/// ```
#[test]
fn a_pass_whose_deadline_is_already_spent_judges_nothing() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000033", None);
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listed whole");

    // What: `start_build_folders(FolderCollectionRequest { .. })` answers the result so far and the job left to run.
    // `Box::new(|| ..)` boxes an arrow function, `Some(..)` is "a value is there", `None` "no value", and
    // `&Deadline::after(Duration::ZERO)` lends a deadline that already passed.
    // Why: a job would delete after the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = startBuildFolders({ base, trees, deadline: spent, ... })
    // ```
    let started = start_build_folders(FolderCollectionRequest {
        owners: &Default::default(),
        base: &base,
        trees: &trees,
        age_bar_seconds: DAY_SECONDS,
        environment: &real_environment(),
        now: now_seconds() + 2 * DAY_SECONDS,
        drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
        free_room: Box::new(|| return Some(u64::MAX)),
        dry_run: false,
        deadline: &Deadline::after(Duration::ZERO),
        deleter: None,
    });

    assert!(started.early.cut, "{:?}", started.early);
    assert_eq!(started.early.judged, 0, "{:?}", started.early);
    assert!(started.early.outcomes.is_empty(), "{:?}", started.early);
    // `is_none()` asks whether no job was answered.
    assert!(started.job.is_none());
    assert!(tree.exists() && !base.join(TRASH_DIRECTORY_NAME).exists());
}

/// What:
///     A removal whose walk the deadline stopped answers that it was cut,
///     and moves nothing into the trash.
/// Why:
///     The locks a removal takes are those of the profile directories the walk found,
///     so a cut walk leaves builds it would not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a removal whose profile walk the deadline stopped removes nothing', () => { ... })
/// ```
#[test]
fn a_removal_whose_profile_walk_the_deadline_stopped_removes_nothing() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000076", None);
    let trash: PathBuf = base.join(TRASH_DIRECTORY_NAME);
    // What: `ScanReport::default()` is the report with every field empty.
    // Why: no process uses the folder, so only the deadline stands in the way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scan = emptyScanReport()
    // ```
    let scan: Result<ScanReport, UnreadTable> = Ok(ScanReport::default());

    let attempt = claim_candidate(ClaimCandidateRequest {
        folder: &tree,
        surveyed_newest: i64::MAX,
        age_bar_seconds: DAY_SECONDS,
        now: now_seconds() + 2 * DAY_SECONDS,
        environment: &real_environment(),
        scan: &scan,
        room_below: false,
        gone_folder: None,
        dry_run: false,
        trash: &trash,
        serial: 1,
        deadline: &Deadline::after(Duration::ZERO),
    });

    // What: `matches!(value, ClaimAttempt::Cut)` is true when the value is that variant.
    // Why: a cut is neither a removal nor a reason about the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(attempt).toBe('cut')
    // ```
    assert!(matches!(attempt, ClaimAttempt::Cut));
    assert!(tree.exists() && !trash.exists(), "nothing was moved");
}

/// What:
///     A folder that was listed and is gone when the step looks at it counts as judged,
///     is counted as gone,
///     and the run prints no line about its deadline.
/// Why:
///     Another run or Cargo may remove a folder at any moment,
///     and that is no cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder gone before it was judged counts as judged', () => { ... })
/// ```
#[test]
fn a_folder_gone_before_it_was_judged_counts_as_judged_and_leaves_no_deadline_line() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000066", None);
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listed whole");
    // `remove_dir_all` removes a folder and what is in it.
    fs::remove_dir_all(&tree).expect("the folder goes between the listing and the judgement");

    let collection = collect(&base, &trees, false, &a_deadline_that_does_not_pass());

    // What: `join("\n")` puts the lines together into one text.
    // Why: the words can stand in any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = collectionLines(collection).join('\n')
    // ```
    let lines: String = collection_lines(&collection, false).join("\n");
    assert!(lines.contains("1 of 1 judged"), "{lines}");
    assert!(
        lines.contains("1 it was gone before it was judged"),
        "{lines}"
    );
    assert!(
        !collection.cut && !lines.contains("deadline passed"),
        "{lines}"
    );
}

#[test]
fn a_workspace_made_again_after_the_survey_keeps_its_folder() {
    // The test of absence reads the record of mount points, so this process states that it has no state directory.
    crate::test_scratch::stated_state_directory::none();
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let base: std::path::PathBuf = root.path().join("base");
    let folder: std::path::PathBuf =
        crate::lean_test_support::make_tree(&base, "ab/0123456789abcd", None);
    let manifest: std::path::PathBuf = root.path().join("Cargo.toml");
    std::fs::write(&manifest, "[workspace]\n").expect("manifest");
    let trash: std::path::PathBuf = base.join(crate::lean_removal::TRASH_DIRECTORY_NAME);
    // The survey found this workspace gone, and it stands again when the folder is about to be claimed.
    let attempt = claim_candidate(ClaimCandidateRequest {
        folder: &folder,
        surveyed_newest: i64::MAX,
        age_bar_seconds: DAY_SECONDS,
        now: now_seconds(),
        environment: &real_environment(),
        scan: &Ok(ScanReport::default()),
        room_below: false,
        gone_folder: Some(&manifest),
        dry_run: false,
        trash: &trash,
        serial: 1,
        deadline: &crate::lean_test_support::a_deadline_that_does_not_pass(),
    });
    assert!(
        matches!(attempt, super::candidate::ClaimAttempt::Kept { .. }),
        "the workspace stands"
    );
    assert!(folder.exists());
}

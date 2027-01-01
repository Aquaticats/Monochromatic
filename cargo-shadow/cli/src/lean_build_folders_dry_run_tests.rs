//! What:
//! The control that a dry run judges a folder as a real run does.
//! Why:
//! A dry run is how a person asks what a run would do,
//! so it must not list a folder the run would keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a dry run judges as a real run does', () => { ... })
//! ```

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
///     `FolderKeepCause` is why a folder was kept,
///     `FolderVerdict` what the step decided and `RemovalReason` why it removes one.
/// Why:
///     The control names both answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderKeepCause, FolderVerdict, RemovalReason } from './lean_build_folders.ts'
/// ```
use super::{
    FolderKeepCause,
    FolderVerdict,
    RemovalReason,
};
/// What:
///     `list_trees` lists the build folders of a base.
/// Why:
///     The step judges what the listing answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTrees } from './lean_build_trees.ts'
/// ```
use crate::lean_build_trees::list_trees;
/// What:
///     The fixtures:
///     the build lock's file name,
///     a deadline far in the future and a build tree.
/// Why:
///     Trees as Cargo lays them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILD_LOCK, makeTree } from './lean_test_support.ts'
/// ```
use crate::lean_test_support::{
    BUILD_LOCK,
    a_deadline_that_does_not_pass,
    make_tree,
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
///     `flock` takes a file lock and `FlockOperation` says which kind.
/// Why:
///     Cargo holds such a lock while it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flockSync } from 'fs-ext'
/// ```
use rustix::fs::{
    FlockOperation,
    flock,
};
/// What:
///     `fs` removes a file.
/// Why:
///     One fixture has no lock file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync } from 'node:fs'
/// ```
use std::fs;
/// What:
///     `File` is an open file.
/// Why:
///     The control holds a build's lock through one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs'
/// ```
use std::fs::File;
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
///     A folder a build holds and a folder whose profile directory has no lock file get from a dry run the verdict a real
///     run gives them,
///     and the dry run removes neither.
///     A removal's counted bytes differ,
///     since a dry run walks no folder.
/// Why:
///     The two runs must not disagree about which folders go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a dry run judges a held and a lockless folder as a real run does', () => { ... })
/// ```
#[test]
fn a_dry_run_judges_a_held_and_a_lockless_folder_as_a_real_run_does() {
    // What: `scratch()` makes a fresh folder, `make_tree(&base, .., None)` lends the base (`&`) and makes a tree, and
    // `.expect(..)` ends the test with that message if a call fails.
    // Why: one folder to keep, one to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = makeTree(base, 'ab/00000000000061'); const lockless = makeTree(base, 'ab/00000000000062'); rmSync(join(lockless, 'debug', BUILD_LOCK))
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let held: PathBuf = make_tree(&base, "ab/00000000000061", None);
    let lockless: PathBuf = make_tree(&base, "ab/00000000000062", None);
    fs::remove_file(lockless.join("debug").join(BUILD_LOCK)).expect("the lock file goes");
    // What: `flock(&lock, FlockOperation::NonBlockingLockExclusive)` takes the lock or fails at once.
    // Why: the lock stays held until `lock` goes out of scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // flockSync(fd, 'exnb')
    // ```
    let lock: File = File::open(held.join("debug").join(BUILD_LOCK)).expect("lock file");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("listed whole");

    let dry = collect(&base, &trees, true, &a_deadline_that_does_not_pass());
    assert!(
        held.exists() && lockless.exists(),
        "a dry run removes nothing"
    );
    let real = collect(&base, &trees, false, &a_deadline_that_does_not_pass());

    assert_eq!(verdict_of(&dry, &held), verdict_of(&real, &held));
    // What: `matches!(value, pattern if condition)` is true when the value has that shape and the condition holds.
    // Why: the held folder is kept for its lock, not for anything else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(verdictOf(dry, held)).toMatchObject({ kept: 'build-lock-held' })
    // ```
    assert!(
        matches!(verdict_of(&dry, &held), FolderVerdict::Keep(kept) if kept.cause == FolderKeepCause::BuildLockHeld),
        "{dry:?}"
    );
    for (run, collection) in [("dry", &dry), ("real", &real)] {
        // `..` in the pattern leaves the counted bytes out.
        assert!(
            matches!(
                verdict_of(collection, &lockless),
                FolderVerdict::Removed {
                    reason: RemovalReason::OlderThanADay,
                    ..
                }
            ),
            "{run}: {collection:?}"
        );
    }
    assert!(held.exists() && !lockless.exists(), "{real:?}");
}

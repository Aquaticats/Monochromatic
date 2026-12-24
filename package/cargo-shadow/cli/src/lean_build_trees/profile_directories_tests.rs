//! What:
//! The controls of the walk that finds a tree's profile directories:
//! how deep it enters,
//! what marks a profile directory,
//! what a passed deadline and a folder it cannot list answer.
//! Why:
//! A folder's age is read from the profile directories the walk answers,
//! so a directory it silently missed would let a folder in use read as old.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a profile directory below the depth the walk enters is not silently skipped', () => { ... })
//! ```

/// What:
///     `super::{PROFILE_DEPTH, profile_dirs_of}` are the walk under test and how many levels it enters.
/// Why:
///     The fixtures stand on both sides of that bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROFILE_DEPTH, profileDirsOf } from './profile-directories.ts'
/// ```
use super::{
    PROFILE_DEPTH,
    profile_dirs_of,
};
/// What:
///     `WalkUnknown` is why a walk did not finish.
/// Why:
///     The controls tell a cut from a folder that could not be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WalkUnknown } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::WalkUnknown;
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
///     `a_deadline_that_does_not_pass` is a deadline far in the future and `make_profile` makes a profile directory with its build lock.
/// Why:
///     The fixtures are profile directories as Cargo lays them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aDeadlineThatDoesNotPass, makeProfile } from '../lean-test-support.ts'
/// ```
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_profile,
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
///     `skip_or_fail` ends a test whose situation this host cannot build,
///     naming why.
/// Why:
///     An account that may list a folder of mode `0o000`,
///     as root may,
///     cannot show it unlistable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { skipOrFail } from './test-scratch.ts'
/// ```
use crate::test_scratch::skip_or_fail;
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
///     `PermissionsExt` adds the Unix permission bits (`from_mode`) to the standard permissions type.
/// Why:
///     A folder of mode `0o000` is one this account cannot list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `chmodSync`.
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     The control builds paths of its own and compares the ones answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};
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
///     A profile directory one level below the bound stops the walk,
///     which names it,
///     and one exactly at the bound is found.
/// Why:
///     A profile directory the walk does not enter holds builds nobody looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a profile directory below the depth the walk enters is named', () => { ... })
/// ```
#[test]
fn a_profile_directory_below_the_depth_the_walk_enters_is_named() {
    // What: `scratch()` makes a fresh folder, `join` extends a path, and `make_profile(&tree, "debug")` lends the path (`&`)
    // and makes a profile directory in it.
    // Why: an ordinary profile directory, so the walk has something to find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = join(scratch(), 'tree'); const shallow = makeProfile(tree, 'debug')
    // ```
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    let shallow: PathBuf = make_profile(&tree, "debug");
    // What: `let mut` is a variable that may change; the `for` loop with `0..PROFILE_DEPTH` runs once per level.
    // Why: the profile directory in `holder` is one level below the last the walk enters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let holder = tree; for (let level = 0; level < PROFILE_DEPTH; level++) holder = join(holder, `x${level}`)
    // ```
    let mut holder: PathBuf = tree.clone();
    for level in 0..PROFILE_DEPTH {
        holder = holder.join(format!("x{level}"));
    }
    // What: `holder.parent()` is the folder above, or nothing, and `.expect(..)` says it must be there.
    // Why: one profile directory exactly at the bound, and one below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entered = makeProfile(dirname(holder), 'release'); const deep = makeProfile(holder, 'release')
    // ```
    let entered: PathBuf = make_profile(holder.parent().expect("a folder above"), "release");
    let deep: PathBuf = make_profile(&holder, "release");

    // What: `match` picks the arm by the variant of the answer; `panic!` fails the test with a message and `{other:?}` prints it.
    // Why: only "this folder was not read", naming the deep one, is right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => profileDirsOf(tree, deadline)).toThrow(deep)
    // ```
    match profile_dirs_of(&tree, &a_deadline_that_does_not_pass()) {
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            assert_eq!(
                not_read.folder, deep,
                "the answer names the directory the walk does not enter"
            );
            assert!(not_read.why.contains("deeper than"), "{}", not_read.why);
        }
        other => panic!("a profile directory below the bound was never read: {other:?}"),
    }

    // What: `remove_dir_all` removes a folder and what is in it.
    // Why: without the deep one, the one at the bound is found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(deep, { recursive: true })
    // ```
    fs::remove_dir_all(&deep).expect("the deep profile directory");
    // What: `Ok(vec![..])` is the success variant holding a list, in the sorted order the walk answers.
    // Why: both reachable profile directories, and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(profileDirsOf(tree, deadline)).toEqual([shallow, entered])
    // ```
    assert_eq!(
        profile_dirs_of(&tree, &a_deadline_that_does_not_pass()),
        Ok(vec![shallow, entered])
    );
}

/// What:
///     A directory with no lock file that holds `examples` is a profile directory,
///     and one that holds some other folder is not.
/// Why:
///     A build whose lock file is gone still wrote its folders,
///     and the folder's age is read from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a directory holding only examples is a profile directory', () => { ... })
/// ```
#[test]
fn a_directory_holding_only_examples_is_a_profile_directory() {
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    let marked: PathBuf = tree.join("package").join("foo-0.1.0");
    // `create_dir_all` is `mkdir -p`.
    fs::create_dir_all(marked.join("examples")).expect("the mark");
    fs::create_dir_all(tree.join("notes").join("something"))
        .expect("a directory that is no profile");

    assert_eq!(
        profile_dirs_of(&tree, &a_deadline_that_does_not_pass()),
        Ok(vec![marked])
    );
}

/// What:
///     A walk whose deadline has passed says so and names no directory,
///     where the same walk with time finds the profile directory.
/// Why:
///     A cut walk read as an empty one would let a folder read as holding no build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a profile walk the deadline stopped says so', () => { ... })
/// ```
#[test]
fn a_profile_walk_the_deadline_stopped_answers_that_and_finds_no_directory() {
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    let debug: PathBuf = make_profile(&tree, "debug");
    // What: `Deadline::after(Duration::ZERO)` is a deadline that has already passed, and `Err(..)` the failure variant.
    // Why: the answer is the cut itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => profileDirsOf(tree, spent)).toThrow('deadline')
    // ```
    assert_eq!(
        profile_dirs_of(&tree, &Deadline::after(Duration::ZERO)),
        Err(WalkUnknown::DeadlinePassed)
    );
    assert_eq!(
        profile_dirs_of(&tree, &a_deadline_that_does_not_pass()),
        Ok(vec![debug])
    );
}

/// What:
///     `fn close(path: &Path, mode: u32)` sets the permission bits of a folder.
///     `u32` is an unsigned 32-bit integer,
///     the type the permission call takes (not `i32`).
/// Why:
///     A folder is closed for the walk and opened again so the test can remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const close = (path: string, mode: number) => chmodSync(path, mode)
/// ```
fn close(
    path: &Path,
    mode: u32,
) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("mode");
}

/// What:
///     A folder between the tree and its profile directories that this account cannot list stops the walk,
///     which names it.
/// Why:
///     A folder that cannot be listed is not a folder that holds no profile directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder the walk cannot list is named', () => { ... })
/// ```
#[test]
fn a_folder_the_walk_cannot_list_is_named() {
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    make_profile(&tree, "debug");
    let closed: PathBuf = tree.join("x86_64-unknown-linux-gnu");
    make_profile(&closed, "debug");
    close(&closed, 0o000);
    // What: `read_dir(..).is_ok()` asks whether the listing works despite the mode.
    // Why: as root it does, and then the situation cannot be built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (listable(closed)) skipOrFail('...')
    // ```
    if fs::read_dir(&closed).is_ok() {
        close(&closed, 0o700);
        skip_or_fail(
            "this account may list a folder of mode 0o000, as a test run as root does, so the folder cannot be shown unlistable",
        );
    }
    let walked = profile_dirs_of(&tree, &a_deadline_that_does_not_pass());
    close(&closed, 0o700);
    // What: `matches!(value, pattern if condition)` is true when the value has that shape and the condition holds.
    // Why: the answer names the folder a person has to open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(walked.folder).toBe(closed)
    // ```
    assert!(
        matches!(&walked, Err(WalkUnknown::FolderNotRead(not_read)) if not_read.folder == closed),
        "{walked:?}"
    );
}

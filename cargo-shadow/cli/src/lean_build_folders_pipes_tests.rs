//! What:
//! The control of named pipes at names the listing and the step look at.
//! Why:
//! An open of a pipe waits for a writer that nothing promises,
//! and one such name in one folder would hold the whole run past its deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a named pipe does not hold the run', () => { ... })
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
use super::lean_build_folders_collect_fixture::collect;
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
///     `list_trees_with_the_folders_not_listed` also answers the directories it leaves alone.
/// Why:
///     The pipe at the tag's name must leave its directory alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTreesWithTheFoldersNotListed } from './lean_build_trees.ts'
/// ```
use crate::lean_build_trees::list_trees_with_the_folders_not_listed;
/// What:
///     The fixtures:
///     a deadline far in the future,
///     a named pipe,
///     a build tree,
///     and `within`,
///     which fails a call that does not answer in time.
/// Why:
///     A call that waits on a pipe never returns by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './lean_test_support.ts'
/// ```
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_pipe,
    make_tree,
    within,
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
///     `fs` makes folders.
/// Why:
///     One fixture is a folder holding only a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs'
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
///     Pipes at the ledger's name,
///     at the compiler cache's name and at the tag's name leave the listing and the step answering:
///     the tree goes and the directory with only the pipe tag is left alone.
/// Why:
///     No name inside the base may stop the cleaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a named pipe does not hold the listing or the step', async () => { ... })
/// ```
#[test]
fn a_named_pipe_at_a_name_the_step_looks_at_does_not_hold_it() {
    // What: `scratch()` makes a fresh folder and `make_pipe(&path)` a named pipe at a path (`&` lends it, `join` extends it).
    // Why: nobody ever writes to these pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // execFileSync('mkfifo', [join(tree, '.cargo-shadow-workspace')])
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000014", None);
    make_pipe(&tree.join(".cargo-shadow-workspace"));
    make_pipe(&tree.join(".rustc_info.json"));
    let notes: PathBuf = base.join("ab").join("notes-of-mine");
    fs::create_dir_all(&notes).expect("a directory that holds only the pipe");
    make_pipe(&notes.join("CACHEDIR.TAG"));

    // What: `base.clone()` is a second owned copy of the path, and `move ||` hands it to a closure that runs on a thread of its
    // own, which `within` waits for only so long.
    // Why: a wait on a pipe then fails the test instead of hanging it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [left, collection] = await within(() => ...)
    // ```
    let run_base: PathBuf = base.clone();
    let (left_alone, collection) = within(move || {
        let listing =
            list_trees_with_the_folders_not_listed(&run_base, &a_deadline_that_does_not_pass())
                .expect("listed whole");
        let trees = list_trees(&run_base, &a_deadline_that_does_not_pass()).expect("listed whole");
        let collection = collect(&run_base, &trees, false, &a_deadline_that_does_not_pass());
        return (listing.directories_left_alone, collection);
    });

    // What: `iter().map(|x| ..).collect()` turns the list of answers into a list of their folders.
    // Why: only the folders are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(left.map((entry) => entry.folder)).toEqual([notes])
    // ```
    let left_folders: Vec<PathBuf> = left_alone
        .iter()
        .map(|entry| return entry.folder.clone())
        .collect();
    assert_eq!(left_folders, vec![notes.clone()]);
    assert_eq!(collection.removed_for_age, 1, "{collection:?}");
    assert!(!tree.exists() && notes.exists(), "{collection:?}");
}

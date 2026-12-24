//! What:
//! The controls of the listing of a base in both layouts,
//! and of the deadline that stops it.
//! Why:
//! The build-folder step removes only what this listing answers,
//! so it must answer every build tree,
//! nothing that is not one,
//! and no part of a base as if it were the base.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the trees of both layouts are listed', () => { ... })
//! ```

/// What:
///     `super::{list_trees, list_trees_with_the_folders_not_listed}` are the two readings of a base under test.
/// Why:
///     Both answer nothing when the deadline cut them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTrees, listTreesWithTheFoldersNotListed } from './list-trees.ts'
/// ```
use super::{
    list_trees,
    list_trees_with_the_folders_not_listed,
};
/// What:
///     `Tree` is one build folder found and `TreeKind` its layout.
/// Why:
///     The control compares what was listed with what it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tree, TreeKind } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::{
    Tree,
    TreeKind,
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
///     `TRASH_DIRECTORY_NAME` is the name of the folder a removal moves a tree into.
/// Why:
///     What stands in the trash is a claim of a removal and no tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TRASH_DIRECTORY_NAME } from '../lean-removal.ts'
/// ```
use crate::lean_removal::TRASH_DIRECTORY_NAME;
/// What:
///     `a_deadline_that_does_not_pass` is a deadline far in the future and `make_tree` makes a build tree with one profile directory.
/// Why:
///     The fixtures are trees as Cargo lays them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aDeadlineThatDoesNotPass, makeTree } from '../lean-test-support.ts'
/// ```
use crate::lean_test_support::{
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
///     A base with one tree of each layout,
///     and a trash folder holding what looks like a tree,
///     is listed as those two trees.
/// Why:
///     A layout left out would never be cleaned,
///     and a trash claim listed as a tree would be claimed a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('trees are listed in both layouts and the trash is not a tree', () => { ... })
/// ```
#[test]
fn trees_are_listed_in_both_layouts_and_the_trash_is_not_a_tree() {
    // What: `scratch()` makes a fresh folder; `make_tree(&base, "ab/..", None)` lends the base (`&`) and makes a tree at that
    // relative place with no workspace record (`None` is "no value").
    // Why: one tree of each layout, the second under `toolchain/<name>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = makeTree(base, 'ab/00000000000001'); const keyed = makeTree(base, 'toolchain/nightly-x/cd/00000000000002')
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let own: PathBuf = make_tree(&base, "ab/00000000000001", None);
    let keyed: PathBuf = make_tree(&base, "toolchain/nightly-x/cd/00000000000002", None);
    // What: `create_dir_all` is `mkdir -p`, and `.expect(..)` ends the test with that message if it fails.
    // Why: a claim in the trash holds a whole tree, profile directory included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(base, TRASH_DIRECTORY_NAME, 'claim', 'debug', 'deps'), { recursive: true })
    // ```
    fs::create_dir_all(
        base.join(TRASH_DIRECTORY_NAME)
            .join("claim")
            .join("debug")
            .join("deps"),
    )
    .expect("a claim in the trash");

    // What: `let mut` is a variable that may change (Rust variables are constant otherwise), `Vec<Tree>` a growable list.
    // `sort_by` orders it in place by the closure's comparison, `|left, right|` being its two arguments.
    // Why: the listing's order is not what this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trees = listTrees(base, deadline); trees.sort((a, b) => a.path.localeCompare(b.path))
    // ```
    let mut trees: Vec<Tree> = list_trees(&base, &a_deadline_that_does_not_pass())
        .expect("a fixture base is listed whole");
    trees.sort_by(|left, right| return left.path.cmp(&right.path));
    // What: `vec![..]` writes a list, and `String::from` makes an owned string from a literal.
    // Why: the two trees and nothing else, each with its layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(trees).toEqual([{ path: own, kind: 'legacy' }, { path: keyed, kind: { keyed: 'nightly-x' } }])
    // ```
    assert_eq!(
        trees,
        vec![
            Tree {
                path: own,
                kind: TreeKind::Legacy,
            },
            Tree {
                path: keyed,
                kind: TreeKind::Keyed(String::from("nightly-x")),
            },
        ]
    );
}

/// What:
///     A listing whose deadline has passed answers nothing,
///     for a base with a tree and for an empty one,
///     where the same base with time answers its tree.
/// Why:
///     A part of a base reported as the base would tell a person that every folder was judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a base listing the deadline stopped answers no listing at all', () => { ... })
/// ```
#[test]
fn a_base_listing_the_deadline_stopped_answers_no_listing_at_all() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let empty: PathBuf = root.path().join("empty-base");
    fs::create_dir_all(&empty).expect("a base with no tree");
    let tree: PathBuf = make_tree(&base, "ab/00000000000064", None);

    for listed in [&base, &empty] {
        // What: `is_none()` asks whether an "optional value" holds nothing; `Deadline::after(Duration::ZERO)` has already passed.
        // Why: both readings say nothing rather than a part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(listTreesWithTheFoldersNotListed(listed, spent)).toBeUndefined()
        // ```
        assert!(
            list_trees_with_the_folders_not_listed(listed, &Deadline::after(Duration::ZERO))
                .is_none(),
            "{}",
            listed.display()
        );
        assert!(
            list_trees(listed, &Deadline::after(Duration::ZERO)).is_none(),
            "{}",
            listed.display()
        );
    }
    let whole = list_trees(&base, &a_deadline_that_does_not_pass());
    assert_eq!(
        whole,
        Some(vec![Tree {
            path: tree,
            kind: TreeKind::Legacy,
        }])
    );
}

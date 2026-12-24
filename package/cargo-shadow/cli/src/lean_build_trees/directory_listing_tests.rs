//! What:
//! The control of a folder listing that fails part of the way.
//! Why:
//! The entries read before the failure are not the folder's entries,
//! so an answer made of them would leave a folder unseen and let a removal be decided on it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a listing that fails part of the way is no listing', () => { ... })
//! ```

/// What:
///     `super::{entries_of, WalkUnknown}` are the listing under test and the answer of a walk that did not finish.
/// Why:
///     Both the listing and the walk built on it are asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entriesOf, WalkUnknown } from './directory-listing.ts'
/// ```
use super::{
    NotRead,
    WalkUnknown,
    entries_of,
};
/// What:
///     `arm_listing_that_fails_at` arms the switch that fails one entry of one folder.
/// Why:
///     No real folder fails part of the way on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armListingThatFailsAt } from '../failpoints-directory-listing.ts'
/// ```
use crate::failpoints::directory_listing::arm_listing_that_fails_at;
/// What:
///     `profile_dirs_of` is the walk that finds a tree's profile directories.
/// Why:
///     It reads through this listing,
///     so its answer shows what a removal would be decided on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { profileDirsOf } from './profile-directories.ts'
/// ```
use crate::lean_build_trees::profile_dirs_of;
/// What:
///     `a_deadline_that_does_not_pass` is a deadline far in the future.
/// Why:
///     The listing and not the clock is what this control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aDeadlineThatDoesNotPass } from '../lean-test-support.ts'
/// ```
use crate::lean_test_support::a_deadline_that_does_not_pass;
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
///     `#[test]` marks a function the test runner calls.
///     The listing of a folder that fails at its entry `zeta` answers no entries,
///     names the folder and the entry,
///     and the walk built on it answers the same.
/// Why:
///     A listing read as whole after a failure would let a removal be decided on a folder nobody saw all of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a listing that fails part of the way keeps the tree', () => { ... })
/// ```
#[test]
fn a_listing_that_fails_part_of_the_way_keeps_the_tree() {
    // What: `scratch()` makes a fresh folder, and `root.path().join("tree")` is the path of `tree` inside it.
    // `create_dir_all` is `mkdir -p`, and `.expect(..)` ends the test with that message if it fails.
    // Why: the fixture is a tree with a profile directory and one more folder the listing fails at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = join(scratch(), 'tree'); mkdirSync(join(tree, 'debug', 'deps'), { recursive: true })
    // ```
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    fs::create_dir_all(tree.join("debug").join("deps")).expect("the profile directory");
    fs::create_dir_all(tree.join("zeta")).expect("the folder the listing fails at");

    // What: `arm_listing_that_fails_at(&tree, "zeta")` lends the path (`&` borrows it) to the switch.
    // Why: the next listing of the tree fails at that entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // armListingThatFailsAt(tree, 'zeta')
    // ```
    arm_listing_that_fails_at(&tree, "zeta");
    // What: `match` picks the arm by which variant the answer is: `Err(found)` is a failure holding `found`, `Ok` a success.
    // `panic!` ends the test with a message, and `{other:?}` prints a value for a developer.
    // Why: only a refused listing is the right answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let notRead: NotRead; try { entriesOf(tree); throw new Error(); } catch (error) { notRead = error; }
    // ```
    let not_read: NotRead = match entries_of(&tree) {
        Err(found) => found,
        Ok(found) => panic!("a listing that failed answered {} entries", found.len()),
    };
    assert_eq!(
        not_read.folder, tree,
        "the answer names the folder whose listing failed"
    );
    // What: `contains` asks whether the text holds the piece; `assert!` fails the test with the message when it does not.
    // Why: the line a person reads names the entry that was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(notRead.why).toContain('zeta')
    // ```
    assert!(
        not_read.why.contains("listing it failed") && not_read.why.contains("zeta"),
        "{}",
        not_read.why
    );

    // The same failure met by the walk a removal is decided on.
    arm_listing_that_fails_at(&tree, "zeta");
    // What: `assert!(matches!(value, pattern if condition), ..)` fails unless the value has that shape and the condition holds.
    // Why: the walk must answer the folder it could not list, never the profile directories it happened to see first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => profileDirsOf(tree, deadline)).toThrow(/tree/)
    // ```
    let walked = profile_dirs_of(&tree, &a_deadline_that_does_not_pass());
    assert!(
        matches!(&walked, Err(WalkUnknown::FolderNotRead(refused)) if refused.folder == tree),
        "{walked:?}"
    );
    // The switch fired once, so the walk reads the whole folder now.
    let whole = profile_dirs_of(&tree, &a_deadline_that_does_not_pass());
    assert_eq!(whole, Ok(vec![tree.join("debug")]));
}

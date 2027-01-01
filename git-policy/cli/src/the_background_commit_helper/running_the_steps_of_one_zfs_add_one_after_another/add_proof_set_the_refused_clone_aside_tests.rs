//! What:
//!  Controls of the new names an add takes beside a clone it set aside.
//! Why:
//!  The set-aside clone keeps its dataset and its origin snapshot,
//!  so a next attempt that reused either name would find it taken.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, test } from 'module-test';
//! ```

/// Import what is under test.
/// What:
///     `super` is the module this test module is a child of.
/// Why:
///     The controls call its function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveTheAddNewNames } from './add_proof_set_the_refused_clone_aside';
/// ```
use super::give_the_add_new_names;
/// Import the record fixtures and the reading of a binding.
/// What:
///     A binding with fixed values,
///     its phase words and its parser.
/// Why:
///     The record after the change must still read back at its phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordNaming, parseBinding, Phase } from '../records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_parse::parse_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CHECKOUT_DATASET,
    record_naming,
};
use std::path::Path;

/// What:
///     A new attempt starts at the registration with a clone and an origin snapshot under names nothing has,
///     and twice in a row gives two different pairs.
/// Why:
///     The first clone and its snapshot stand until the commit service looked through them.
#[test]
fn an_add_beside_a_set_aside_clone_takes_new_names() {
    let before: BindingRecord = record_naming(
        Phase::Settling,
        Path::new("/fixture/worktrees/one"),
        Path::new("/fixture/.git/worktrees/one"),
        Some(b"gitdir: /fixture/.git/worktrees/one\n".to_vec()),
    );
    // `clone` copies the record so the first can be compared with.
    let mut after: BindingRecord = before.clone();
    give_the_add_new_names("one", &mut after).expect("new names");
    assert_eq!(after.phase, Phase::Registered);
    assert_eq!(after.settle_reason, None);
    assert_eq!(after.clone_guid, None);
    assert_eq!(after.origin_snapshot_guid, None);
    assert_ne!(after.clone_dataset, before.clone_dataset);
    assert!(
        after
            .clone_dataset
            .starts_with("tank/monochromatic-git-worktree-clone-datasets/one-"),
        "{}",
        after.clone_dataset
    );
    assert_ne!(after.origin_snapshot, before.origin_snapshot);
    assert!(
        after
            .origin_snapshot
            .starts_with(&format!("{CHECKOUT_DATASET}@git-worktree-clone-origin-")),
        "{}",
        after.origin_snapshot
    );
    // The record still reads back, so the next step can write and a resume can read it.
    assert_eq!(parse_binding(&after.encode()).as_ref(), Ok(&after));
    let mut again: BindingRecord = before.clone();
    give_the_add_new_names("one", &mut again).expect("new names again");
    assert_ne!(again.clone_dataset, after.clone_dataset);
    assert_ne!(again.origin_snapshot, after.origin_snapshot);
}

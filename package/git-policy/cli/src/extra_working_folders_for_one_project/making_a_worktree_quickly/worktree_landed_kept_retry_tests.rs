//! What:
//!  Controls of the durable record of a kept landed worktree,
//!  which a later landed sweep reads and revalidates.
//! Why:
//!   A record that cannot round-trip loses the identity a later sweep needs,
//!   and one taken by a foreign file must not be replaced or read as this program's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rememberKept(common, record); expect(rememberedKept(common)).toEqual([record]);
//! forgetKept(common, worktree); expect(rememberedKept(common)).toEqual([]);
//! ```

use super::{
    RememberedKept,
    forget_kept,
    kept_retry_directory,
    remember_kept,
    remembered_kept,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  One record a control writes for a worktree under `root`.
/// Why:
///  The round-trip controls need one record with every field the later sweep revalidates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = recordOf(root); // every field filled
/// ```
fn record_of(root: &std::path::Path) -> RememberedKept {
    return RememberedKept {
        worktree: root.join("worktree"),
        registration: root.join("registration"),
        identity: String::from("1:2 3:4"),
        branch: String::from("refs/heads/feature"),
        tip: String::from("1111111111111111111111111111111111111111"),
        source_root: Some(root.join("main")),
    };
}

/// What:
///  A kept worktree's record round-trips every fact a later sweep revalidates,
///  and forgetting it leaves nothing.
/// Why:
///  The record is the only bridge from the sweep that kept a worktree to a later sweep,
///  so every field it carries has to read back unchanged.
#[test]
fn a_kept_landed_worktree_round_trips_with_its_identity_branch_tip_and_source() {
    let root: PathBuf = fixture("kept-landed-retry-round-trip");
    let record: RememberedKept = record_of(root.as_path());
    remember_kept(root.as_path(), &record).expect("the kept-worktree retry record");
    assert_eq!(
        remembered_kept(root.as_path()),
        vec![record.clone()],
        "the later sweep reads every field it wrote"
    );
    forget_kept(root.as_path(), record.worktree.as_path());
    assert!(
        remembered_kept(root.as_path()).is_empty(),
        "a forgotten worktree is not examined again"
    );
    remove(root.as_path());
}

/// What:
///  Remembering the same worktree with changed facts replaces its own record whole,
///  while a foreign file at a record's name is left as it is.
/// Why:
///  A record of this program may be rewritten for the same worktree,
///  and a file another program put in the folder names no worktree this build may act on.
#[test]
fn a_record_is_replaced_only_when_it_is_this_programs_own() {
    let root: PathBuf = fixture("kept-landed-retry-replace");
    let record: RememberedKept = record_of(root.as_path());
    remember_kept(root.as_path(), &record).expect("the kept-worktree retry record");
    let changed: RememberedKept = RememberedKept {
        tip: String::from("2222222222222222222222222222222222222222"),
        ..record.clone()
    };
    remember_kept(root.as_path(), &changed).expect("the updated record replaces its own");
    assert_eq!(
        remembered_kept(root.as_path()),
        vec![changed],
        "the new facts stand"
    );
    let directory: PathBuf = kept_retry_directory(root.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the record folder");
    let foreign: PathBuf = directory.join(super::record_name(root.join("other").as_path()));
    std::fs::write(foreign.as_path(), b"another program's note\n").expect("a foreign file");
    let other: RememberedKept = RememberedKept {
        worktree: root.join("other"),
        ..record
    };
    assert!(
        remember_kept(root.as_path(), &other).is_err(),
        "a foreign file is not replaced"
    );
    assert_eq!(
        std::fs::read(foreign.as_path()).expect("the foreign file is still there"),
        b"another program's note\n",
        "and its bytes stay"
    );
    remove(root.as_path());
}

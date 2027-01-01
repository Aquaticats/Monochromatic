//! What:
//!  Controls of the look through the clones adds gave up,
//!  over a pool that answers what a control states.
//! Why:
//!  What is removed,
//!  what is kept and named,
//!  and what is left for later must hold without a pool;
//!  the guest controls of `binary_zfs_add_untouched_clone_guest_tests.rs` ask a real one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, test } from 'module-test';
//! ```

/// Import what is under test.
/// What:
///     `super` is the module this test module is a child of.
/// Why:
///     The controls call its pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleTheGivenUpClones } from './settling_given_up_clones';
/// ```
use super::settle_the_given_up_clones;
/// Import the pool's side of a settle.
/// What:
///     The trait a scripted pool answers,
///     and its values.
/// Why:
///     No control opens a device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SettlingClonePool } from './settling_clone_pool';
/// ```
use super::super::settling_clone_pool::{
    CloneAtName,
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
/// Import the records a control plants.
/// What:
///     The record fixtures,
///     the writes of a binding and the folders of given-up clones.
/// Why:
///     The pass reads real files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as records from '../records';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::kept_path_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    given_up_folder,
    given_up_key,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::set_aside_clone_report::{
    doctor_set_aside_clones_report,
    the_lines_of_kept_set_aside_clones_heard_of,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    write_attempt,
};
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// What the scripted proof does.
#[derive(Clone, Copy)]
enum Proof {
    /// The clone holds only what its snapshot held.
    Holds,
    /// A path differs,
    /// which the proof records.
    Differs,
    /// The clone could not be looked through.
    CouldNotLook,
}

/// One scripted pool.
struct Scripted {
    live: Option<CloneAtName>,
    proof: Proof,
    refuse_clone_destroy: bool,
    refuse_origin_snapshot_destroy: bool,
    calls: RefCell<Vec<String>>,
}

impl Scripted {
    /// A pool that proves as stated and destroys everything.
    fn new(
        live: Option<CloneAtName>,
        proof: Proof,
    ) -> Scripted {
        return Scripted {
            live,
            proof,
            refuse_clone_destroy: false,
            refuse_origin_snapshot_destroy: false,
            calls: RefCell::new(Vec::new()),
        };
    }

    /// Note one call.
    fn note(
        &self,
        call: &str,
    ) {
        // `borrow_mut` lends the list for one push.
        self.calls.borrow_mut().push(String::from(call));
    }

    /// The calls made so far,
    /// and forget them.
    fn taken(&self) -> Vec<String> {
        return std::mem::take(&mut *self.calls.borrow_mut());
    }
}

impl SettlingClonePool for Scripted {
    fn clone_at_name(
        &self,
        _name: &str,
    ) -> Result<Option<CloneAtName>, String> {
        return Ok(self.live.clone());
    }

    fn prove_the_clone_holds_only_the_adds_changes(
        &self,
        request: TheSettleProofRequest<'_>,
    ) -> Result<(), String> {
        self.note("prove");
        return match self.proof {
            Proof::Holds => Ok(()),
            Proof::Differs => {
                // The real proof records the path that differs.
                std::fs::write(request.home.join(kept_path_name(request.slot)), b"a path\n")
                    .expect("the kept path");
                Err(String::from("person-note.txt is not in the fresh copy"))
            }
            Proof::CouldNotLook => Err(String::from("the root handler did not mount the clone")),
        };
    }

    fn listed_snapshots(
        &self,
        _clone: &str,
    ) -> Result<Vec<ListedSnapshot>, String> {
        return Ok(Vec::new());
    }

    fn destroy_snapshots(
        &self,
        _pool: &str,
        _names: &[String],
    ) -> Result<(), String> {
        return Ok(());
    }

    fn destroy_clone(
        &self,
        _record: &BindingRecord,
    ) -> Result<(), String> {
        self.note("destroy-clone");
        if self.refuse_clone_destroy {
            return Err(String::from("the pool refused the clone destroy"));
        }
        return Ok(());
    }

    fn destroy_origin_snapshot(
        &self,
        _record: &BindingRecord,
    ) -> Result<(), String> {
        self.note("destroy-origin");
        if self.refuse_origin_snapshot_destroy {
            return Err(String::from(
                "a second clone still holds the origin snapshot",
            ));
        }
        return Ok(());
    }
}

/// One repository with one given-up clone of the slot `one`.
struct Planted {
    common: PathBuf,
    folder: PathBuf,
    record: BindingRecord,
}

/// Plant one given-up clone under a fixture's own folder.
fn plant(name: &str) -> Planted {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    let common: PathBuf = common_directory_in(&root);
    let record: BindingRecord = record_naming(
        Phase::Settling,
        &root.join("one"),
        &common.join("worktrees").join("one"),
        // A record at `settling` carries the slot's `.git` pointer, or its reader refuses it.
        Some(b"gitdir: fixture\n".to_vec()),
    );
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let folder: PathBuf = given_up_folder(&common).join(&key);
    std::fs::create_dir_all(&folder).expect("the clone's folder");
    let held: std::fs::File = std::fs::File::open(&folder).expect("the folder opens");
    write_binding(&held, &key, &record).expect("the binding writes");
    return Planted {
        common,
        folder,
        record,
    };
}

/// The pool's answer for the clone the record names.
fn standing(record: &BindingRecord) -> Option<CloneAtName> {
    return Some(CloneAtName {
        guid: record.clone_guid.expect("the clone"),
        createtxg: record.clone_createtxg.expect("the creation group"),
        origin: record.origin_snapshot.clone(),
    });
}

/// The short lines a `git worktree` command would print now.
fn shown(common: &Path) -> String {
    return the_lines_of_kept_set_aside_clones_heard_of(common, true, &[]).concat();
}

/// The key a planted clone's records are filed under.
fn key_of(planted: &Planted) -> String {
    return String::from(
        planted
            .folder
            .file_name()
            .expect("the folder is named for the clone")
            .to_str()
            .expect("the key is text"),
    );
}

/// The note of the look at a planted clone.
fn note_of(planted: &Planted) -> Option<Attempt> {
    return read_attempt(
        planted.folder.as_path(),
        key_of(planted).as_str(),
        Some(planted.record.nonce.as_str()),
    );
}

/// What:
///     A clone that holds only what its snapshot held is destroyed with its snapshot and records,
///     and one that is gone already loses its snapshot and records.
/// Why:
///     Each keeps room on the pool.
#[test]
fn a_clone_nobody_wrote_into_and_a_gone_clone_are_removed() {
    let planted: Planted = plant("given-up-removed");
    let pool: Scripted = Scripted::new(standing(&planted.record), Proof::Holds);
    let lines: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert_eq!(
        pool.taken(),
        ["prove", "destroy-clone", "destroy-origin"],
        "{lines:?}"
    );
    assert!(!planted.folder.exists(), "{lines:?}");
    assert_eq!(shown(&planted.common), "");

    let gone: Planted = plant("given-up-gone");
    let empty: Scripted = Scripted::new(None, Proof::Holds);
    let said: Vec<String> = settle_the_given_up_clones(&gone.common, &empty);
    assert_eq!(empty.taken(), ["destroy-origin"], "{said:?}");
    assert!(!gone.folder.exists(), "{said:?}");
}

/// What:
///     A clone that holds something else is kept,
///     named to the person,
///     and not read again while nothing about it changed;
///     a clone that could not be looked through is tried again and `doctor` says why.
/// Why:
///     What somebody wrote is theirs,
///     and a large clone read on every pass would find the same.
#[test]
fn a_clone_with_something_else_is_kept_named_and_not_read_again() {
    let planted: Planted = plant("given-up-kept");
    let pool: Scripted = Scripted::new(standing(&planted.record), Proof::Differs);
    let lines: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert_eq!(pool.taken(), ["prove"], "{lines:?}");
    assert!(planted.folder.exists());
    let said: String = shown(&planted.common);
    assert!(said.contains(&planted.record.clone_dataset), "{said}");
    let kept_note: Attempt = note_of(&planted).expect("the kept note");
    assert_eq!(kept_note.state, AttemptState::Stays, "{kept_note:?}");
    let told: String = doctor_set_aside_clones_report(&planted.common);
    assert!(told.contains("person-note.txt"), "{told}");
    assert!(told.contains("mount --types zfs"), "{told}");
    assert_eq!(
        settle_the_given_up_clones(&planted.common, &pool),
        Vec::<String>::new()
    );
    assert_eq!(pool.taken(), Vec::<String>::new());
    assert_eq!(shown(&planted.common), said, "named while it is kept");

    let blocked: Planted = plant("given-up-could-not-look");
    let unable: Scripted = Scripted::new(standing(&blocked.record), Proof::CouldNotLook);
    let _first: Vec<String> = settle_the_given_up_clones(&blocked.common, &unable);
    let _second: Vec<String> = settle_the_given_up_clones(&blocked.common, &unable);
    assert_eq!(unable.taken(), ["prove", "prove"]);
    assert!(blocked.folder.exists());
    assert_eq!(shown(&blocked.common), "", "nothing is kept yet");
    let waits: String = doctor_set_aside_clones_report(&blocked.common);
    assert!(waits.contains("the root handler did not mount"), "{waits}");
    // The few looks run out, so a large copy is not read again on every pass, and doctor names it.
    let third: Vec<String> = settle_the_given_up_clones(&blocked.common, &unable);
    assert_eq!(unable.taken(), ["prove"], "{third:?}");
    assert!(third[0].contains("left as it is"), "{third:?}");
    assert_eq!(
        settle_the_given_up_clones(&blocked.common, &unable),
        Vec::<String>::new(),
        "no fourth look"
    );
    assert_eq!(unable.taken(), Vec::<String>::new());
    let left: String = doctor_set_aside_clones_report(&blocked.common);
    assert!(left.contains("could not be compared in 3 looks"), "{left}");
    assert!(left.contains("the root handler did not mount"), "{left}");
}

/// What:
///     A clone the slot's own binding still names is left alone.
/// Why:
///     The add that set it aside has not let go of it.
#[test]
fn a_clone_its_slot_still_names_is_left_alone() {
    let planted: Planted = plant("given-up-still-named");
    publish_under(&planted.common, &planted.record, "one");
    let pool: Scripted = Scripted::new(standing(&planted.record), Proof::Holds);
    assert_eq!(
        settle_the_given_up_clones(&planted.common, &pool),
        Vec::<String>::new()
    );
    assert_eq!(pool.taken(), Vec::<String>::new());
    assert!(planted.folder.exists());
}

/// A clone that was destroyed but whose origin snapshot another record still owes ends its look as `done`,
/// never `running`,
/// and the next pass finishes it once the snapshot can go.
#[test]
fn a_look_whose_clone_is_gone_and_snapshot_is_owed_does_not_stay_running() {
    let planted: Planted = plant("given-up-snapshot-owed");
    let mut pool: Scripted = Scripted::new(standing(&planted.record), Proof::Holds);
    pool.refuse_origin_snapshot_destroy = true;
    let lines: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert_eq!(
        pool.taken(),
        ["prove", "destroy-clone", "destroy-origin"],
        "{lines:?}"
    );
    assert!(planted.folder.exists());
    let note: Attempt = note_of(&planted).expect("the ended look is noted");
    assert_eq!(note.state, AttemptState::Done, "{note:?}");
    assert!(note.said.contains("origin snapshot"), "{note:?}");
    let told: String = doctor_set_aside_clones_report(&planted.common);
    assert!(!told.contains("waits to be looked through"), "{told}");
    assert!(told.contains("origin snapshot"), "{told}");
    pool.live = None;
    pool.refuse_origin_snapshot_destroy = false;
    let after: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert!(!planted.folder.exists(), "{after:?}");
    assert_eq!(pool.taken(), ["destroy-origin"], "{after:?}");
}

/// A look whose clone destroy refuses ends as `done` with the reason,
/// and a later pass proves and removes the clone again.
#[test]
fn a_look_whose_destroy_refuses_does_not_stay_running() {
    let planted: Planted = plant("given-up-destroy-refused");
    let mut pool: Scripted = Scripted::new(standing(&planted.record), Proof::Holds);
    pool.refuse_clone_destroy = true;
    let lines: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert_eq!(pool.taken(), ["prove", "destroy-clone"], "{lines:?}");
    let note: Attempt = note_of(&planted).expect("the ended look is noted");
    assert_eq!(note.state, AttemptState::Done, "{note:?}");
    assert!(note.said.contains("could not be destroyed"), "{note:?}");
    let told: String = doctor_set_aside_clones_report(&planted.common);
    assert!(told.contains("could not be destroyed"), "{told}");
    pool.refuse_clone_destroy = false;
    let after: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert!(!planted.folder.exists(), "{after:?}");
    assert_eq!(
        pool.taken(),
        ["prove", "destroy-clone", "destroy-origin"],
        "{after:?}"
    );
}

/// A pass that meets an old `running` note whose process is gone settles the note,
/// even when it cannot look through the clone yet;
/// a note of a living process is left as it is.
#[test]
fn a_pass_settles_a_dead_running_note_and_leaves_a_live_one() {
    let planted: Planted = plant("given-up-dead-running");
    publish_under(&planted.common, &planted.record, "one");
    let dead: Attempt = Attempt {
        state: AttemptState::Running,
        pid: 4_294_967_295,
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(
        planted.folder.as_path(),
        key_of(&planted).as_str(),
        planted.record.nonce.as_str(),
        &dead,
    )
    .expect("the dead running note writes");
    let pool: Scripted = Scripted::new(standing(&planted.record), Proof::Holds);
    assert_eq!(
        settle_the_given_up_clones(&planted.common, &pool),
        Vec::<String>::new()
    );
    let settled: Attempt = note_of(&planted).expect("the note stays");
    assert_eq!(settled.state, AttemptState::Done, "{settled:?}");
    assert!(settled.said.contains("stopped"), "{settled:?}");
    let live: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(
        planted.folder.as_path(),
        key_of(&planted).as_str(),
        planted.record.nonce.as_str(),
        &live,
    )
    .expect("the live running note writes");
    let _still: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    let kept: Attempt = note_of(&planted).expect("the running note stays");
    assert_eq!(kept.state, AttemptState::Running, "{kept:?}");
    assert_eq!(pool.taken(), Vec::<String>::new());
}

/// A dead `running` note of a clone that is gone with its snapshot owed
/// ends as `done` when the next pass tries its cleanup.
#[test]
fn a_pass_settles_a_dead_running_note_of_a_gone_clone() {
    let planted: Planted = plant("given-up-dead-running-gone");
    let dead: Attempt = Attempt {
        state: AttemptState::Running,
        pid: 4_294_967_295,
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(
        planted.folder.as_path(),
        key_of(&planted).as_str(),
        planted.record.nonce.as_str(),
        &dead,
    )
    .expect("the dead running note writes");
    let mut pool: Scripted = Scripted::new(None, Proof::Holds);
    pool.refuse_origin_snapshot_destroy = true;
    let lines: Vec<String> = settle_the_given_up_clones(&planted.common, &pool);
    assert_eq!(pool.taken(), ["destroy-origin"], "{lines:?}");
    let note: Attempt = note_of(&planted).expect("the ended look is noted");
    assert_eq!(note.state, AttemptState::Done, "{note:?}");
    assert!(note.said.contains("origin snapshot"), "{note:?}");
}

//! Controls for proving an unmounted clone's tree without a pool:
//!  zero written space after the pool sync lets the clone go,
//!  written space mounts it and runs the mounted proof,
//!  and any failed step keeps the tree.

use super::{
    UnmountedCloneSteps,
    prove_an_unmounted_clone,
};

/// One scripted answer of an unmounted clone proof.
#[derive(Default)]
struct ScriptedSteps {
    calls: Vec<&'static str>,
    sync: Option<Result<(), String>>,
    written: Option<Result<u64, String>>,
    mount: Option<Result<(), String>>,
    prove: Option<Result<(), String>>,
}

impl UnmountedCloneSteps for ScriptedSteps {
    fn sync_the_pool(&mut self) -> Result<(), String> {
        self.calls.push("sync");
        return self.sync.take().unwrap_or(Ok(()));
    }

    fn written_since_the_origin(&mut self) -> Result<u64, String> {
        self.calls.push("written");
        return self.written.take().unwrap_or(Ok(0));
    }

    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        self.calls.push("mount");
        return self.mount.take().unwrap_or(Ok(()));
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        self.calls.push("prove");
        return self.prove.take().unwrap_or(Ok(()));
    }
}

/// Zero written space after the pool sync accepts the clone without mounting it.
#[test]
fn zero_written_space_accepts_without_a_mount_or_proof() {
    let mut steps = ScriptedSteps::default();
    prove_an_unmounted_clone(&mut steps).expect("zero written space is accepted");
    assert_eq!(steps.calls, vec!["sync", "written"]);
}

/// Written space mounts the clone and then runs the mounted proof.
#[test]
fn written_space_mounts_the_clone_before_the_mounted_proof() {
    let mut steps = ScriptedSteps {
        written: Some(Ok(4)),
        ..ScriptedSteps::default()
    };
    prove_an_unmounted_clone(&mut steps).expect("the mounted proof accepts");
    assert_eq!(steps.calls, vec!["sync", "written", "mount", "prove"]);
}

/// A failed pool sync stops before the written-space read.
#[test]
fn a_failed_pool_sync_stops_before_writing_is_read() {
    let mut steps = ScriptedSteps {
        sync: Some(Err(String::from("sync refused"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("a failed sync keeps the tree");
    assert!(refused.contains("sync refused"), "{refused}");
    assert_eq!(steps.calls, vec!["sync"]);
}

/// A failed written-space read stops before mounting.
#[test]
fn a_failed_written_read_stops_before_mounting() {
    let mut steps = ScriptedSteps {
        written: Some(Err(String::from("written refused"))),
        ..ScriptedSteps::default()
    };
    let refused =
        prove_an_unmounted_clone(&mut steps).expect_err("a failed space read keeps the tree");
    assert!(refused.contains("written refused"), "{refused}");
    assert_eq!(steps.calls, vec!["sync", "written"]);
}

/// A clone that cannot be mounted keeps the tree and runs no mounted proof.
#[test]
fn a_failed_mount_keeps_the_tree_without_a_proof() {
    let mut steps = ScriptedSteps {
        written: Some(Ok(4)),
        mount: Some(Err(String::from("mount refused"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("a failed mount keeps the tree");
    assert!(refused.contains("mount refused"), "{refused}");
    assert_eq!(steps.calls, vec!["sync", "written", "mount"]);
}

/// A mounted proof that refuses keeps the tree after the mount.
#[test]
fn a_refused_mounted_proof_keeps_the_tree() {
    let mut steps = ScriptedSteps {
        written: Some(Ok(4)),
        prove: Some(Err(String::from("a draft differs"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("the refused proof keeps the tree");
    assert!(refused.contains("draft differs"), "{refused}");
    assert_eq!(steps.calls, vec!["sync", "written", "mount", "prove"]);
}

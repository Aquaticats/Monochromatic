//! Controls for proving an unmounted clone's tree without a pool:
//!  an unmounted clone mounts first and then runs the mounted proof,
//!  and a failed mount or a refused proof keeps the tree.

use super::{
    UnmountedCloneSteps,
    prove_an_unmounted_clone,
};

/// One scripted answer of an unmounted clone proof.
#[derive(Default)]
struct ScriptedSteps {
    calls: Vec<&'static str>,
    mount: Option<Result<(), String>>,
    prove: Option<Result<(), String>>,
}

impl UnmountedCloneSteps for ScriptedSteps {
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        self.calls.push("mount");
        return self.mount.take().unwrap_or(Ok(()));
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        self.calls.push("prove");
        return self.prove.take().unwrap_or(Ok(()));
    }
}

/// An unmounted clone mounts first,
/// then runs the mounted proof.
#[test]
fn an_unmounted_clone_mounts_before_the_mounted_proof() {
    let mut steps = ScriptedSteps::default();
    prove_an_unmounted_clone(&mut steps).expect("the mounted proof accepts");
    assert_eq!(steps.calls, vec!["mount", "prove"]);
}

/// A clone that cannot be mounted keeps the tree and runs no mounted proof.
#[test]
fn a_failed_mount_keeps_the_tree_without_a_proof() {
    let mut steps = ScriptedSteps {
        mount: Some(Err(String::from("mount refused"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("a failed mount keeps the tree");
    assert!(refused.contains("mount refused"), "{refused}");
    assert_eq!(steps.calls, vec!["mount"]);
}

/// A mounted proof that refuses keeps the tree after the mount.
#[test]
fn a_refused_mounted_proof_keeps_the_tree() {
    let mut steps = ScriptedSteps {
        prove: Some(Err(String::from("a draft differs"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("the refused proof keeps the tree");
    assert!(refused.contains("draft differs"), "{refused}");
    assert_eq!(steps.calls, vec!["mount", "prove"]);
}

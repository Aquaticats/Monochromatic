//! What:
//!  Unit controls for current process identity from a fake process tree.
//! Why:
//!  One test module holds the current-process and namespace mismatch cases
//!  so each test sidecar stays within the line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await currentProcessIdentity()).toEqual({ pid, birth, namespace });
//! ```

/// Import helper builders from the sibling test sidecar.
use super::tests::{
    disposable_tree,
    plant_process,
    stat_text,
    write_fixture,
};
/// Import the current identity function and record under test.
use super::{
    ProcessIdentity,
    current_process_identity,
};
/// Import the shared failure type.
use crate::claim_identity_errors::ClaimIdentityError;
/// Import filesystem setup calls.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::TempDir;

/// Current identity reads self stat,
///  process birth and namespace from a fake tree.
#[test]
fn gathers_current_identity_and_refuses_namespace_mismatch() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let proc_root: &Path = &root.join("proc");
    fs::create_dir_all(proc_root).expect("fake proc root");
    write_fixture(root, "boot_id", "boot-fixture\n");
    write_fixture(
        proc_root,
        "self/stat",
        stat_text(9001, "case", "S", "1").as_str(),
    );
    write_fixture(
        proc_root,
        "9001/stat",
        stat_text(9001, "case", "S", "123").as_str(),
    );
    plant_process(proc_root, 9001, 9001, "123", "pid:[self]");
    let identity: ProcessIdentity =
        current_process_identity(9001, proc_root, root.join("boot_id").as_path())
            .expect("identity");
    assert_eq!(identity.pid, 9001);
    assert_eq!(identity.birth, "linux:123@boot-fixture");
    assert_eq!(identity.namespace, Some(String::from("pid:[self]")));
    let mismatch_root: PathBuf = root.join("mismatch");
    fs::create_dir_all(mismatch_root.join("proc")).expect("mismatch proc root");
    write_fixture(
        &mismatch_root,
        "proc/self/stat",
        stat_text(9001, "case", "S", "1").as_str(),
    );
    write_fixture(
        &mismatch_root,
        "proc/9001/stat",
        "not-a-number (case) S 1\n",
    );
    let mismatch: ClaimIdentityError = current_process_identity(
        9002,
        mismatch_root.join("proc").as_path(),
        root.join("boot_id").as_path(),
    )
    .expect_err("mismatch fails");
    assert_eq!(
        mismatch.to_string(),
        "The /proc this process sees describes another PID namespace: it reports id 9001 for the process that has id 9002."
    );
}

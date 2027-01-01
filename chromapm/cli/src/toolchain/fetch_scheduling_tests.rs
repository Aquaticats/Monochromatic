//! Unit tests of writing down a background download.
//! They run inside a disposable home and start no worker.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;

use super::fakes::Rig;
use super::fetch_scheduling::schedule_fetches;
use super::scope::{
    Scope,
    repo_scope,
};

/// A folder whose name is no valid text is refused before anything is written:
/// the record holds the folder as text,
/// so the worker would otherwise install for another folder than the one named.
/// The folder is only named and never made,
/// because some file systems refuse such a name themselves.
#[test]
fn a_folder_whose_name_is_no_valid_text_is_refused_and_nothing_is_recorded() {
    let rig = Rig::new();
    let mut scope: Scope =
        repo_scope(rig._directory.path(), &rig.env).expect("a scope in the disposable home");
    scope.root = PathBuf::from(OsStr::from_bytes(b"/nowhere/work-\xff"));
    let refused = schedule_fetches(
        &scope,
        "sha256:0",
        &[(String::from("trimly"), String::from("1.0.0"))],
        false,
    )
    .expect_err("the folder is refused");
    assert!(
        refused
            .text()
            .contains("Run the same command without --background"),
        "{}",
        refused.text()
    );
    assert!(
        !scope.state_dir.join("fetches").exists(),
        "nothing is written down"
    );
}

//! What:
//! `folder-variables --version` names the version of the package.
//! Why:
//! A person says which version they have when they report something,
//! and the release checks each built program with it.

use monochromatic_empty_home as _;

/// Import the process builder and its answer.
use std::process::{
    Command,
    Output,
};

/// What:
/// Both the name and the version stand in the answer,
/// and nothing else does.
/// Why:
/// The first release was stopped because the program did not know the option.
#[test]
fn version_is_the_one_of_the_package() {
    let answer: Output = Command::new(env!("CARGO_BIN_EXE_folder-variables"))
        .arg("--version")
        .output()
        .expect("run folder-variables --version");
    assert!(answer.status.success(), "{answer:?}");
    assert_eq!(
        String::from_utf8_lossy(&answer.stdout),
        concat!("folder-variables ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

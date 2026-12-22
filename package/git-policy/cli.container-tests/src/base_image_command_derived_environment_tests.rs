//! Direct controls for the derived base image's build environment helper.

/// Import the build environment helper under test.
use super::build_environment;
/// Import the captured temporary directory constants.
use crate::base_image_command_process::PODMAN_BUILD_TEMP_DIRECTORY;
use crate::base_image_command_process::TMPDIR_VARIABLE;
/// Import the ordered environment map type.
use std::collections::BTreeMap;

/// The build environment keeps given variables,
/// replaces TMPDIR and inherits this process's variables.
#[test]
fn build_environment_sets_tmpdir_and_keeps_given_and_inherited_variables() {
    let mut given: BTreeMap<String, String> = BTreeMap::new();
    given.insert(
        String::from("PATH"),
        String::from("/assert-process-bounds/inherited-path"),
    );
    given.insert(
        String::from("HOME"),
        String::from("/assert-process-bounds/inherited-home"),
    );
    given.insert(
        String::from("ASSERT_PROCESS_BOUNDS_KEPT"),
        String::from("preserved-value"),
    );
    given.insert(
        String::from(TMPDIR_VARIABLE),
        String::from("/assert-process-bounds/old-tmp"),
    );
    let explicit: BTreeMap<String, String> = build_environment(Some(&given));
    assert_eq!(
        explicit.get(TMPDIR_VARIABLE).map(String::as_str),
        Some(PODMAN_BUILD_TEMP_DIRECTORY),
        "given TMPDIR is replaced with shared memory"
    );
    assert_eq!(
        explicit.get("PATH").map(String::as_str),
        Some("/assert-process-bounds/inherited-path"),
        "given PATH survives"
    );
    assert_eq!(
        explicit.get("HOME").map(String::as_str),
        Some("/assert-process-bounds/inherited-home"),
        "given HOME survives"
    );
    assert_eq!(
        explicit
            .get("ASSERT_PROCESS_BOUNDS_KEPT")
            .map(String::as_str),
        Some("preserved-value"),
        "given custom variable survives"
    );
    assert_eq!(
        explicit.len(),
        given.len(),
        "no extra variable is added to a given map"
    );
    assert_eq!(
        given.get(TMPDIR_VARIABLE).map(String::as_str),
        Some("/assert-process-bounds/old-tmp"),
        "the given map is not mutated"
    );
    let inherited: BTreeMap<String, String> = build_environment(None);
    assert_eq!(
        inherited.get(TMPDIR_VARIABLE).map(String::as_str),
        Some(PODMAN_BUILD_TEMP_DIRECTORY),
        "inherited TMPDIR is replaced with shared memory"
    );
    for (name, value) in std::env::vars() {
        if name == TMPDIR_VARIABLE {
            continue;
        }
        assert!(
            inherited.get(name.as_str()) == Some(&value),
            "inherited variable {name} survives alongside TMPDIR"
        );
    }
}

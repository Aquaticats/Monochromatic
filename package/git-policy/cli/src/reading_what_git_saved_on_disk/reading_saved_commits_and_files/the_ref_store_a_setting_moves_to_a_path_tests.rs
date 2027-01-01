//! Controls of which settings move the ref store to a path,
//! and of the words that refuse a command there.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::PathBuf;

/// The setting found in a repository whose configuration is `config` under `environment`,
/// as `name=value`.
fn found(
    name: &str,
    config: &str,
    environment: &[(&str, &str)],
) -> Option<String> {
    let common: PathBuf = fixture(name);
    std::fs::write(common.join("config"), config).expect("config");
    let owned: Vec<(OsString, OsString)> = environment
        .iter()
        .map(|(key, value)| return (OsString::from(key), OsString::from(value)))
        .collect();
    return moved_ref_store(common.as_path(), owned.as_slice())
        .map(|moved| return format!("{}={}", moved.setting, moved.value));
}

/// A variable with a path moves the store,
/// under either name,
/// and a format alone or an empty path does not.
#[test]
fn a_variable_moves_the_store_only_with_a_path() {
    for name in ["GIT_REF_STORAGE_FORMAT", "GIT_REFERENCE_BACKEND"] {
        for value in [
            "files:///elsewhere",
            "files://beside",
            "reftable:///elsewhere",
        ] {
            assert_eq!(
                found("moved-store-variable", "", &[(name, value)]),
                Some(format!("{name}={value}"))
            );
        }
        for value in ["files", "reftable", "files://", "reftable://", ""] {
            assert_eq!(
                found("moved-store-plain", "", &[(name, value)]),
                None,
                "{value}"
            );
        }
    }
    // Another variable with a path says nothing about the ref store.
    assert_eq!(
        found(
            "moved-store-other",
            "",
            &[("GIT_OBJECT_STORAGE_FORMAT", "files:///elsewhere")]
        ),
        None
    );
}

/// The configuration moves the store by the last value it sets,
/// also beside a variable that says `files`.
#[test]
fn the_configuration_moves_the_store_only_with_a_path() {
    let moved: &str = "[extensions]\n\trefStorage = files:///elsewhere\n";
    let expected: Option<String> = Some(String::from("extensions.refStorage=files:///elsewhere"));
    assert_eq!(found("moved-store-configuration", moved, &[]), expected);
    assert_eq!(
        found(
            "moved-store-configuration-beside-files",
            moved,
            &[("GIT_REF_STORAGE_FORMAT", "files")]
        ),
        expected
    );
    for plain in [
        "[extensions]\n\trefStorage = reftable\n",
        "[extensions]\n\trefStorage = files\n",
        "[extensions]\n\trefStorage = files://\n",
        "[extensions]\n\trefStorage = files:///elsewhere\n\trefStorage = files\n",
        "[core]\n\tbare = false\n",
        "not a settings file [",
    ] {
        assert_eq!(
            found("moved-store-configuration-plain", plain, &[]),
            None,
            "{plain}"
        );
    }
}

/// The refusal names the setting,
/// its value,
/// that the command changed nothing and both ways on.
#[test]
fn the_refusal_names_the_setting_and_both_ways_on() {
    let words: String = moved_ref_store_refusal(
        &MovedRefStore {
            setting: "GIT_REFERENCE_BACKEND",
            value: String::from("files:///elsewhere"),
        },
        "commit",
        Path::new("/usr/bin/git"),
    );
    for part in [
        "GIT_REFERENCE_BACKEND is `files:///elsewhere`",
        "was not run and changed nothing",
        "unset GIT_REFERENCE_BACKEND",
        "this commit with the real Git, /usr/bin/git,",
    ] {
        assert!(words.contains(part), "{part}: {words}");
    }
    let configured: String = moved_ref_store_refusal(
        &MovedRefStore {
            setting: CONFIGURATION_KEY,
            value: String::from("files:///elsewhere"),
        },
        "merge",
        Path::new("/usr/bin/git"),
    );
    assert!(
        configured.contains("git config --unset extensions.refStorage"),
        "{configured}"
    );
}

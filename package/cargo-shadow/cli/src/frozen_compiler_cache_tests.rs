//! Environment policy and lifetime of the cache belonging to one frozen install.

use std::cell::OnceCell;
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    CompilerCache,
    ordinary_home,
};
use crate::lean_keyed_folder::BUILD_DIR_VARIABLE;
use crate::test_scratch::scratch;

/// A second project is what gives the first one's compiler answer a reader.
const PROJECTS: [&str; 2] = ["library", "client"];

/// Keep environment tests independent of the user's paths and other tests.
fn choose(settings: &[(&str, &str)]) -> Option<PathBuf> {
    return ordinary_home(true, PROJECTS.len(), |name| {
        return settings.iter().find_map(|(key, value)| {
            return (*key == name).then(|| return OsString::from(*value));
        });
    });
}

#[test]
fn a_single_project_or_a_repair_never_even_asks_for_the_environment() {
    let never = |_: &str| panic!("no need to inspect the environment");
    assert_eq!(ordinary_home(false, PROJECTS.len(), never), None);
    assert_eq!(ordinary_home(true, 1, never), None);
    assert_eq!(ordinary_home(true, 0, never), None);
}

#[test]
fn an_absolute_cargo_home_wins_and_the_user_home_supplies_only_the_default() {
    assert_eq!(
        choose(&[("CARGO_HOME", "/custom"), ("HOME", "/account")]),
        Some(PathBuf::from("/custom"))
    );
    assert_eq!(
        choose(&[("HOME", "/account")]),
        Some(PathBuf::from("/account/.cargo"))
    );
    assert_eq!(choose(&[]), None);
    for value in ["", "./local", "/cache/{workspace-path-hash}", "/cache/}"] {
        assert_eq!(choose(&[("CARGO_HOME", value), ("HOME", "/account")]), None);
    }

    let bad_byte: u8 = u8::MAX;
    let invalid: OsString = OsString::from_vec(vec![b'/', bad_byte]);
    let chosen = ordinary_home(true, PROJECTS.len(), |name| {
        return (name == "CARGO_HOME").then(|| return invalid.clone());
    });
    assert_eq!(chosen, None);
}

#[test]
fn an_explicit_directory_compiler_or_cache_choice_wins_even_if_empty() {
    for name in [
        BUILD_DIR_VARIABLE,
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_CACHE_RUSTC_INFO",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_RUSTC",
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
    ] {
        for value in ["", "override"] {
            let chosen = choose(&[("CARGO_HOME", "/custom"), (name, value)]);
            assert_eq!(chosen, None, "{name}={value}");
        }
    }
}

/// Use the same scratch parent for competing installs so an accidental shared name is visible.
fn with_home(parent: &Path) -> CompilerCache {
    return CompilerCache {
        home: parent.to_path_buf(),
        folder: OnceCell::new(),
    };
}

#[test]
fn a_warm_or_relative_root_never_opens_a_private_directory() {
    let sandbox = scratch();
    let cache = with_home(sandbox.path());
    assert_eq!(cache.directory_for(Path::new("relative")), None);
    fs::create_dir(sandbox.path().join("target")).expect("existing build folder");
    assert_eq!(cache.directory_for(sandbox.path()), None);
    assert!(cache.folder.get().is_none());
}

#[test]
fn a_failed_creation_keeps_the_default_for_the_whole_command() {
    let sandbox = scratch();
    let missing = sandbox.path().join("unavailable");
    let cache = with_home(&missing);
    assert_eq!(cache.private_directory(), None);
    fs::create_dir(&missing).expect("make the home available");
    assert_eq!(cache.private_directory(), None);
    assert!(with_home(&missing).private_directory().is_some());
}

#[test]
fn a_directory_is_private_reused_and_removed_independently_for_each_install() {
    let sandbox = scratch();
    let first = with_home(sandbox.path());
    let other = with_home(sandbox.path());
    let directory = first
        .private_directory()
        .expect("first install")
        .to_path_buf();
    let neighbor = other.private_directory().expect("concurrent install");
    assert_ne!(directory, neighbor);
    let permissions = fs::metadata(&directory)
        .expect("directory metadata")
        .permissions();
    let group_and_other = 0o077;
    assert_eq!(permissions.mode() & group_and_other, 0);
    let fingerprint = directory.join(".rustc_info.json");
    fs::write(&fingerprint, "answer").expect("record the compiler answer");
    assert_eq!(first.private_directory(), Some(directory.as_path()));
    drop(first);
    assert!(!directory.try_exists().expect("check the closed install"));
    assert!(neighbor.is_dir());
}
